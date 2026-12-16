//! Transcripción de voz a texto.

mod language;
mod model_catalog;
mod model_downloader;
mod whisper_transcriber;

pub use language::Language;
pub use model_catalog::WhisperModel;
pub use model_downloader::{DownloadProgress, ModelDownloader};
pub use whisper_transcriber::WhisperTranscriber;

use crate::audio::PcmAudio;
use crate::error::AppResult;

/// Opciones de una transcripción concreta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TranscriptionOptions {
    pub language: Language,
}

/// Contrato para cualquier motor de reconocimiento de voz.
pub trait Transcriber {
    /// Transcribe el audio. `on_progress` recibe el porcentaje (0-100).
    fn transcribe(
        &mut self,
        audio: &PcmAudio,
        options: TranscriptionOptions,
        on_progress: Box<dyn FnMut(u8) + Send>,
    ) -> AppResult<String>;
}
