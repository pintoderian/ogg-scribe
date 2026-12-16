//! Decodificación de archivos de audio a PCM listo para el motor de transcripción.

mod ogg_opus_decoder;

use std::path::Path;
use std::time::Duration;

use crate::error::{AppError, AppResult};

pub use ogg_opus_decoder::OggOpusDecoder;

/// Frecuencia de muestreo que espera Whisper (16 kHz, mono).
pub const TARGET_SAMPLE_RATE: u32 = 16_000;

/// Extensiones aceptadas (WhatsApp usa .ogg en Android y .opus en algunos casos).
pub const SUPPORTED_EXTENSIONS: &[&str] = &["ogg", "opus", "oga"];

/// Audio PCM mono en `f32` (rango -1.0..=1.0).
#[derive(Debug, Clone, PartialEq)]
pub struct PcmAudio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl PcmAudio {
    pub fn duration_secs(&self) -> f32 {
        self.samples.len() as f32 / self.sample_rate as f32
    }
}

/// Contrato para cualquier decodificador de audio. Permite añadir formatos
/// nuevos (mp3, m4a…) sin tocar el resto de la aplicación.
pub trait AudioDecoder {
    fn decode(&self, path: &Path) -> AppResult<PcmAudio>;
}

/// Indica si la ruta tiene una extensión soportada.
pub fn is_supported(path: &Path) -> bool {
    extension_of(path).is_some_and(|ext| SUPPORTED_EXTENSIONS.contains(&ext.as_str()))
}

/// Decodifica el archivo eligiendo el decodificador según su extensión.
pub fn decode_file(path: &Path) -> AppResult<PcmAudio> {
    if !is_supported(path) {
        let ext = extension_of(path).unwrap_or_else(|| "sin extensión".into());
        return Err(AppError::UnsupportedFormat(ext));
    }
    OggOpusDecoder::new(TARGET_SAMPLE_RATE).decode(path)
}

/// Duración del audio sin decodificarlo (lectura rápida de cabeceras).
pub fn probe_duration(path: &Path) -> AppResult<Duration> {
    OggOpusDecoder::probe_duration(path)
}

fn extension_of(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_supported_extensions() {
        assert!(is_supported(Path::new("PTT-20240101-WA0001.ogg")));
        assert!(is_supported(Path::new("nota.OPUS")));
        assert!(!is_supported(Path::new("cancion.mp3")));
        assert!(!is_supported(Path::new("sin-extension")));
    }

    #[test]
    fn rejects_unsupported_files() {
        let error = decode_file(Path::new("audio.mp3")).unwrap_err();
        assert!(matches!(error, AppError::UnsupportedFormat(ext) if ext == "mp3"));
    }
}
