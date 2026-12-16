use ogg_scribe::service::{JobEvent, Transcript};

use super::formatting::format_duration;

/// Estado visible del trabajo en curso, derivado de los [`JobEvent`].
#[derive(Debug, Clone, PartialEq, Default)]
pub enum JobStatus {
    #[default]
    Idle,
    Running {
        message: String,
        progress: Option<f32>,
    },
    Done(String),
    Failed(String),
}

impl JobStatus {
    pub fn is_running(&self) -> bool {
        matches!(self, JobStatus::Running { .. })
    }

    pub fn starting() -> Self {
        Self::running("Preparando…", None)
    }

    /// Calcula el nuevo estado a partir de un evento del servicio.
    pub fn from_event(event: &JobEvent) -> Self {
        match event {
            JobEvent::Decoding => Self::running("Decodificando audio…", None),
            JobEvent::DownloadingModel(progress) => {
                let mb = progress.downloaded as f64 / 1_048_576.0;
                let message = match progress.total {
                    Some(total) => format!(
                        "Descargando modelo (sólo la primera vez)… {mb:.0} / {:.0} MB",
                        total as f64 / 1_048_576.0
                    ),
                    None => format!("Descargando modelo (sólo la primera vez)… {mb:.0} MB"),
                };
                Self::running(message, progress.fraction())
            }
            JobEvent::LoadingModel => Self::running("Cargando modelo…", None),
            JobEvent::Transcribing { percent } => Self::running(
                format!("Transcribiendo… {percent}%"),
                Some(f32::from(*percent) / 100.0),
            ),
            JobEvent::Completed(transcript) => Self::Done(summary(transcript)),
            JobEvent::Failed(error) => Self::Failed(error.clone()),
        }
    }

    fn running(message: impl Into<String>, progress: Option<f32>) -> Self {
        Self::Running {
            message: message.into(),
            progress,
        }
    }
}

fn summary(transcript: &Transcript) -> String {
    format!(
        "Listo: {} de audio transcritos en {:.1} s",
        format_duration(transcript.audio_duration),
        transcript.elapsed.as_secs_f32()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_progress_events() {
        let status = JobStatus::from_event(&JobEvent::Transcribing { percent: 50 });
        assert!(status.is_running());
        assert!(matches!(status, JobStatus::Running { progress: Some(p), .. } if p == 0.5));
    }
}
