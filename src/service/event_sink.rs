use std::sync::Arc;
use std::sync::mpsc::Sender;

use super::JobEvent;

/// Canal de salida de eventos, clonable y `'static`, de modo que puede
/// moverse a callbacks (por ejemplo, el de progreso de whisper).
#[derive(Clone)]
pub(super) struct EventSink {
    sender: Sender<JobEvent>,
    notify: Arc<dyn Fn() + Send + Sync>,
}

impl EventSink {
    pub fn new(sender: Sender<JobEvent>, notify: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self { sender, notify }
    }

    pub fn emit(&self, event: JobEvent) {
        // Si la interfaz ya se cerró no hay nadie escuchando: se ignora.
        if self.sender.send(event).is_ok() {
            (self.notify)();
        }
    }
}
