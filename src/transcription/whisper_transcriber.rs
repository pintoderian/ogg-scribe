use std::path::{Path, PathBuf};

use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

use super::{Transcriber, TranscriptionOptions};
use crate::audio::{PcmAudio, TARGET_SAMPLE_RATE};
use crate::error::{AppError, AppResult};

/// whisper.cpp rechaza audios de menos de 1 s; se rellenan con silencio.
const MIN_AUDIO_SECS: f32 = 1.1;
const MAX_THREADS: usize = 8;

/// Motor de transcripción basado en whisper.cpp (100 % local).
pub struct WhisperTranscriber {
    context: WhisperContext,
    model_path: PathBuf,
}

impl WhisperTranscriber {
    /// Carga el modelo ggml en memoria. Es una operación costosa: conviene
    /// reutilizar la instancia entre transcripciones.
    pub fn load(model_path: &Path) -> AppResult<Self> {
        whisper_rs::install_logging_hooks();
        let path = model_path
            .to_str()
            .ok_or_else(|| AppError::Transcription("ruta de modelo no válida".into()))?;
        let context = WhisperContext::new_with_params(path, WhisperContextParameters::default())?;
        Ok(Self {
            context,
            model_path: model_path.to_path_buf(),
        })
    }

    pub fn model_path(&self) -> &Path {
        &self.model_path
    }
}

impl Transcriber for WhisperTranscriber {
    fn transcribe(
        &mut self,
        audio: &PcmAudio,
        options: TranscriptionOptions,
        mut on_progress: Box<dyn FnMut(u8) + Send>,
    ) -> AppResult<String> {
        if audio.sample_rate != TARGET_SAMPLE_RATE {
            return Err(AppError::Transcription(format!(
                "se esperaba audio a {TARGET_SAMPLE_RATE} Hz y llegó a {} Hz",
                audio.sample_rate
            )));
        }
        let samples = pad_to_min_length(&audio.samples, audio.sample_rate);

        let mut params = FullParams::new(SamplingStrategy::BeamSearch {
            beam_size: 5,
            patience: -1.0,
        });
        params.set_language(Some(options.language.code()));
        params.set_n_threads(thread_count());
        params.set_translate(false);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_progress_callback_safe(move |percent: i32| {
            on_progress(percent.clamp(0, 100) as u8);
        });

        let mut state = self.context.create_state()?;
        state.full(params, &samples)?;

        let mut text = String::new();
        for segment in state.as_iter() {
            let piece = segment.to_str_lossy()?;
            let piece = piece.trim();
            if piece.is_empty() {
                continue;
            }
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(piece);
        }
        Ok(text)
    }
}

fn pad_to_min_length(samples: &[f32], sample_rate: u32) -> Vec<f32> {
    let min_len = (MIN_AUDIO_SECS * sample_rate as f32) as usize;
    let mut padded = samples.to_vec();
    if padded.len() < min_len {
        padded.resize(min_len, 0.0);
    }
    padded
}

fn thread_count() -> i32 {
    std::thread::available_parallelism()
        .map(|n| n.get().min(MAX_THREADS))
        .unwrap_or(4) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_short_audio() {
        let padded = pad_to_min_length(&[0.5; 100], 16_000);
        assert_eq!(padded.len(), 17_600);
        assert_eq!(padded[0], 0.5);
        assert_eq!(padded[17_599], 0.0);
    }

    #[test]
    fn keeps_long_audio() {
        assert_eq!(pad_to_min_length(&[0.1; 40_000], 16_000).len(), 40_000);
    }
}
