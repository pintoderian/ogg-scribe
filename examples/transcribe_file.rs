//! Transcribe un archivo desde la terminal usando el núcleo de ogg-scribe,
//! sin interfaz gráfica. Útil para depurar y como ejemplo de reutilización.
//!
//! ```sh
//! cargo run --example transcribe_file -- ruta/al/audio.ogg [es|en] [tiny|base|small|turbo]
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

use ogg_scribe::service::{JobEvent, TranscriptionRequest, TranscriptionService};
use ogg_scribe::transcription::{Language, ModelDownloader, TranscriptionOptions, WhisperModel};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(audio_path) = args.next().map(PathBuf::from) else {
        eprintln!("Uso: transcribe_file <audio.ogg> [idioma] [modelo]");
        return ExitCode::FAILURE;
    };
    let language = parse_language(args.next().as_deref());
    let model = parse_model(args.next().as_deref());

    let (notify_tx, notify_rx) = std::sync::mpsc::channel();
    let service = TranscriptionService::spawn(ModelDownloader::default(), move || {
        let _ = notify_tx.send(());
    });
    service.submit(TranscriptionRequest {
        audio_path,
        model,
        options: TranscriptionOptions { language },
    });

    while notify_rx.recv().is_ok() {
        for event in service.poll_events() {
            match event {
                JobEvent::Completed(transcript) => {
                    eprintln!(
                        "[ok] audio {:.1}s, procesado en {:.1}s",
                        transcript.audio_duration.as_secs_f32(),
                        transcript.elapsed.as_secs_f32()
                    );
                    println!("{}", transcript.text);
                    return ExitCode::SUCCESS;
                }
                JobEvent::Failed(error) => {
                    eprintln!("[error] {error}");
                    return ExitCode::FAILURE;
                }
                other => eprintln!("[evento] {other:?}"),
            }
        }
    }
    ExitCode::FAILURE
}

fn parse_language(code: Option<&str>) -> Language {
    code.and_then(Language::from_code).unwrap_or_default()
}

fn parse_model(name: Option<&str>) -> WhisperModel {
    match name {
        Some("tiny") => WhisperModel::Tiny,
        Some("small") => WhisperModel::Small,
        Some("turbo") => WhisperModel::LargeTurbo,
        _ => WhisperModel::Base,
    }
}
