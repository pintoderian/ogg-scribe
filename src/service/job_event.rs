use std::time::Duration;

use crate::transcription::DownloadProgress;

/// Resultado final de una transcripción.
#[derive(Debug, Clone, PartialEq)]
pub struct Transcript {
    pub text: String,
    pub audio_duration: Duration,
    pub elapsed: Duration,
}

/// Eventos que emite el servicio mientras procesa una petición.
#[derive(Debug, Clone, PartialEq)]
pub enum JobEvent {
    Decoding,
    DownloadingModel(DownloadProgress),
    LoadingModel,
    Transcribing { percent: u8 },
    Completed(Transcript),
    Failed(String),
}

impl JobEvent {
    /// `true` si el evento cierra el trabajo (éxito o error).
    pub fn is_terminal(&self) -> bool {
        matches!(self, JobEvent::Completed(_) | JobEvent::Failed(_))
    }
}
