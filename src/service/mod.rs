//! Servicio en segundo plano que orquesta el flujo completo:
//! decodificar audio → asegurar modelo → transcribir.

mod event_sink;
mod job_event;
mod transcription_worker;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

pub use job_event::{JobEvent, Transcript};

use crate::transcription::{ModelDownloader, TranscriptionOptions, WhisperModel};
use event_sink::EventSink;
use transcription_worker::TranscriptionWorker;

/// Petición de transcripción de un archivo.
#[derive(Debug, Clone)]
pub struct TranscriptionRequest {
    pub audio_path: PathBuf,
    pub model: WhisperModel,
    pub options: TranscriptionOptions,
}

/// Fachada sobre un hilo de trabajo. La UI envía peticiones con [`submit`]
/// y consulta los eventos con [`poll_events`] sin bloquearse nunca.
///
/// [`submit`]: TranscriptionService::submit
/// [`poll_events`]: TranscriptionService::poll_events
pub struct TranscriptionService {
    requests: Sender<TranscriptionRequest>,
    events: Receiver<JobEvent>,
}

impl TranscriptionService {
    /// Arranca el hilo de trabajo. `notify` se invoca cada vez que hay un
    /// evento nuevo (útil para pedir un repintado de la interfaz).
    pub fn spawn(downloader: ModelDownloader, notify: impl Fn() + Send + Sync + 'static) -> Self {
        let (request_tx, request_rx) = mpsc::channel::<TranscriptionRequest>();
        let (event_tx, event_rx) = mpsc::channel::<JobEvent>();
        let sink = EventSink::new(event_tx, Arc::new(notify));

        thread::Builder::new()
            .name("transcription-worker".into())
            .spawn(move || {
                let mut worker = TranscriptionWorker::new(downloader, sink);
                for request in request_rx {
                    worker.run(&request);
                }
            })
            .expect("no se pudo crear el hilo de transcripción");

        Self {
            requests: request_tx,
            events: event_rx,
        }
    }

    pub fn submit(&self, request: TranscriptionRequest) {
        let _ = self.requests.send(request);
    }

    /// Devuelve los eventos pendientes sin bloquear.
    pub fn poll_events(&self) -> Vec<JobEvent> {
        self.events.try_iter().collect()
    }
}
