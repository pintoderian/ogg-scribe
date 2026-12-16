use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;

use ogg::PacketReader;
use opus::{Channels, Decoder};

use super::{AudioDecoder, PcmAudio};
use crate::error::{AppError, AppResult};

/// Opus siempre trabaja internamente a 48 kHz (pre-skip y granulepos usan esta base).
const OPUS_INTERNAL_RATE: u32 = 48_000;
/// Duración máxima de un paquete Opus: 120 ms.
const MAX_PACKET_MS: u32 = 120;

/// Decodifica archivos Ogg/Opus (notas de voz de WhatsApp) a PCM mono.
///
/// libopus remuestrea y mezcla a mono por sí mismo, así que no hace falta un
/// remuestreador aparte cuando la frecuencia de salida es 8/12/16/24/48 kHz.
#[derive(Debug, Clone, Copy)]
pub struct OggOpusDecoder {
    output_rate: u32,
}

impl OggOpusDecoder {
    pub fn new(output_rate: u32) -> Self {
        Self { output_rate }
    }

    fn max_frame_samples(&self) -> usize {
        (self.output_rate * MAX_PACKET_MS / 1000) as usize
    }

    /// Calcula la duración leyendo sólo las cabeceras Ogg, sin decodificar el
    /// audio. Es casi instantáneo, ideal para mostrarlo en la interfaz.
    pub fn probe_duration(path: &Path) -> AppResult<Duration> {
        let mut reader = open_reader(path)?;
        let head_packet = next_packet(&mut reader)?
            .ok_or_else(|| AppError::InvalidAudio("archivo vacío".into()))?;
        let header = OpusHeader::parse(&head_packet.data)?;
        let stream_serial = head_packet.stream_serial();

        let mut last_granule = 0u64;
        while let Some(packet) = next_packet(&mut reader)? {
            if packet.stream_serial() == stream_serial {
                last_granule = last_granule.max(packet.absgp_page());
            }
        }
        let samples = last_granule.saturating_sub(u64::from(header.pre_skip));
        Ok(Duration::from_secs_f64(
            samples as f64 / f64::from(OPUS_INTERNAL_RATE),
        ))
    }
}

fn open_reader(path: &Path) -> AppResult<PacketReader<BufReader<File>>> {
    let file = File::open(path).map_err(|source| AppError::FileRead {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(PacketReader::new(BufReader::new(file)))
}

impl AudioDecoder for OggOpusDecoder {
    fn decode(&self, path: &Path) -> AppResult<PcmAudio> {
        let mut reader = open_reader(path)?;
        let head_packet = next_packet(&mut reader)?
            .ok_or_else(|| AppError::InvalidAudio("archivo vacío".into()))?;
        let header = OpusHeader::parse(&head_packet.data)?;
        let stream_serial = head_packet.stream_serial();

        // El segundo paquete son los metadatos (OpusTags); no se necesitan.
        next_packet(&mut reader)?;

        let mut decoder = Decoder::new(self.output_rate, Channels::Mono)?;
        let mut frame = vec![0.0f32; self.max_frame_samples()];
        let mut samples = Vec::new();

        while let Some(packet) = next_packet(&mut reader)? {
            if packet.stream_serial() != stream_serial || packet.data.is_empty() {
                continue;
            }
            let decoded = decoder.decode_float(&packet.data, &mut frame, false)?;
            samples.extend_from_slice(&frame[..decoded]);
        }

        let skip = header.pre_skip_at(self.output_rate).min(samples.len());
        samples.drain(..skip);
        apply_gain(&mut samples, header.output_gain_db());

        if samples.is_empty() {
            return Err(AppError::EmptyAudio);
        }

        Ok(PcmAudio {
            samples,
            sample_rate: self.output_rate,
        })
    }
}

fn next_packet<R: std::io::Read + std::io::Seek>(
    reader: &mut PacketReader<R>,
) -> AppResult<Option<ogg::Packet>> {
    reader
        .read_packet()
        .map_err(|error| AppError::InvalidAudio(error.to_string()))
}

fn apply_gain(samples: &mut [f32], gain_db: f32) {
    if gain_db.abs() < f32::EPSILON {
        return;
    }
    let factor = 10f32.powf(gain_db / 20.0);
    for sample in samples {
        *sample = (*sample * factor).clamp(-1.0, 1.0);
    }
}

/// Cabecera de identificación «OpusHead» (RFC 7845, sección 5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OpusHeader {
    channels: u8,
    pre_skip: u16,
    output_gain: i16,
    mapping_family: u8,
}

impl OpusHeader {
    const MAGIC: &'static [u8] = b"OpusHead";
    const MIN_LEN: usize = 19;

    fn parse(data: &[u8]) -> AppResult<Self> {
        if data.len() < Self::MIN_LEN || !data.starts_with(Self::MAGIC) {
            return Err(AppError::InvalidAudio(
                "no contiene una cabecera OpusHead".into(),
            ));
        }
        let header = Self {
            channels: data[9],
            pre_skip: u16::from_le_bytes([data[10], data[11]]),
            output_gain: i16::from_le_bytes([data[16], data[17]]),
            mapping_family: data[18],
        };
        if header.channels == 0 || (header.mapping_family != 0 && header.channels > 2) {
            return Err(AppError::InvalidAudio(format!(
                "configuración de canales no soportada ({} canales)",
                header.channels
            )));
        }
        Ok(header)
    }

    /// Muestras a descartar al inicio, convertidas a la frecuencia de salida.
    fn pre_skip_at(&self, output_rate: u32) -> usize {
        (u64::from(self.pre_skip) * u64::from(output_rate) / u64::from(OPUS_INTERNAL_RATE)) as usize
    }

    /// La ganancia viene en formato Q7.8 dB.
    fn output_gain_db(&self) -> f32 {
        f32::from(self.output_gain) / 256.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opus_head(channels: u8, pre_skip: u16, gain: i16, family: u8) -> Vec<u8> {
        let mut data = b"OpusHead".to_vec();
        data.push(1); // versión
        data.push(channels);
        data.extend_from_slice(&pre_skip.to_le_bytes());
        data.extend_from_slice(&48_000u32.to_le_bytes());
        data.extend_from_slice(&gain.to_le_bytes());
        data.push(family);
        data
    }

    #[test]
    fn parses_valid_header() {
        let header = OpusHeader::parse(&opus_head(1, 312, 256, 0)).unwrap();
        assert_eq!(header.channels, 1);
        assert_eq!(header.pre_skip, 312);
        assert_eq!(header.pre_skip_at(16_000), 104);
        assert!((header.output_gain_db() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn rejects_invalid_magic() {
        let mut data = opus_head(1, 0, 0, 0);
        data[0] = b'X';
        assert!(OpusHeader::parse(&data).is_err());
    }

    #[test]
    fn rejects_multichannel_streams() {
        assert!(OpusHeader::parse(&opus_head(6, 0, 0, 1)).is_err());
    }

    #[test]
    fn gain_is_clamped() {
        let mut samples = vec![0.9, -0.9];
        apply_gain(&mut samples, 6.0);
        assert_eq!(samples, vec![1.0, -1.0]);
    }
}
