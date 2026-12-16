use std::time::{Duration, Instant};

use super::event_sink::EventSink;
use super::{JobEvent, Transcript, TranscriptionRequest};
use crate::audio;
use crate::error::AppResult;
use crate::transcription::{ModelDownloader, Transcriber, WhisperModel, WhisperTranscriber};

/// Ejecuta peticiones de forma secuencial y mantiene el último modelo cargado
/// en memoria para que las siguientes transcripciones sean inmediatas.
pub(super) struct TranscriptionWorker {
    downloader: ModelDownloader,
    sink: EventSink,
    loaded: Option<(WhisperModel, WhisperTranscriber)>,
}

impl TranscriptionWorker {
    pub fn new(downloader: ModelDownloader, sink: EventSink) -> Self {
        Self {
            downloader,
            sink,
            loaded: None,
        }
    }

    pub fn run(&mut self, request: &TranscriptionRequest) {
        let event = match self.process(request) {
            Ok(transcript) => JobEvent::Completed(transcript),
            Err(error) => JobEvent::Failed(error.to_string()),
        };
        self.sink.emit(event);
    }

    fn process(&mut self, request: &TranscriptionRequest) -> AppResult<Transcript> {
        let started = Instant::now();

        self.sink.emit(JobEvent::Decoding);
        let pcm = audio::decode_file(&request.audio_path)?;

        let sink = self.sink.clone();
        let transcriber = self.transcriber_for(request.model)?;

        sink.emit(JobEvent::Transcribing { percent: 0 });
        let mut last_percent = 0;
        let text = transcriber.transcribe(
            &pcm,
            request.options,
            Box::new(move |percent| {
                if percent != last_percent {
                    last_percent = percent;
                    sink.emit(JobEvent::Transcribing { percent });
                }
            }),
        )?;

        Ok(Transcript {
            text,
            audio_duration: Duration::from_secs_f32(pcm.duration_secs()),
            elapsed: started.elapsed(),
        })
    }

    /// Devuelve el transcriptor del modelo pedido; sólo descarga y carga el
    /// modelo cuando cambia respecto al anterior.
    fn transcriber_for(&mut self, model: WhisperModel) -> AppResult<&mut WhisperTranscriber> {
        let is_cached = matches!(&self.loaded, Some((loaded, _)) if *loaded == model);
        if !is_cached {
            self.loaded = None; // libera la memoria del modelo anterior
            let sink = &self.sink;
            let mut last_percent = None;
            let path = self.downloader.ensure(model, |progress| {
                let percent = progress.fraction().map(|f| (f * 100.0) as u8);
                if percent.is_none() || percent != last_percent {
                    last_percent = percent;
                    sink.emit(JobEvent::DownloadingModel(progress));
                }
            })?;
            self.sink.emit(JobEvent::LoadingModel);
            self.loaded = Some((model, WhisperTranscriber::load(&path)?));
        }
        let (_, transcriber) = self.loaded.as_mut().expect("modelo recién cargado");
        Ok(transcriber)
    }
}
