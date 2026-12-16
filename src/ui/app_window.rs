use std::path::PathBuf;

use eframe::egui::{self, Color32, RichText};
use ogg_scribe::audio;
use ogg_scribe::service::{JobEvent, TranscriptionRequest, TranscriptionService};
use ogg_scribe::transcription::{Language, ModelDownloader, TranscriptionOptions, WhisperModel};

use super::attachment_field::{Attachment, AttachmentAction, AttachmentField};
use super::file_actions;
use super::icons;
use super::job_status::JobStatus;

const SUCCESS_COLOR: Color32 = Color32::from_rgb(46, 160, 67);

/// Ventana principal de la aplicación.
pub struct App {
    service: TranscriptionService,
    downloader: ModelDownloader,
    attachment: Option<Attachment>,
    language: Language,
    model: WhisperModel,
    status: JobStatus,
    transcript: String,
    notice: Option<String>,
}

impl App {
    pub fn new(
        creation_context: &eframe::CreationContext<'_>,
        initial_file: Option<PathBuf>,
    ) -> Self {
        let ctx = creation_context.egui_ctx.clone();
        icons::install(&ctx);
        let downloader = ModelDownloader::default();
        let service =
            TranscriptionService::spawn(downloader.clone(), move || ctx.request_repaint());

        let mut app = Self {
            service,
            downloader,
            attachment: None,
            language: Language::default(),
            model: WhisperModel::default(),
            status: JobStatus::default(),
            transcript: String::new(),
            notice: None,
        };
        if let Some(path) = initial_file {
            app.select_audio(path);
        }
        app
    }

    fn handle_events(&mut self) {
        for event in self.service.poll_events() {
            if let JobEvent::Completed(transcript) = &event {
                self.transcript = transcript.text.clone();
            }
            self.status = JobStatus::from_event(&event);
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        if self.status.is_running() {
            return;
        }
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if let Some(file) = dropped.first() {
            self.select_audio(file.path().to_path_buf());
        }
    }

    fn select_audio(&mut self, path: PathBuf) {
        if audio::is_supported(&path) {
            self.attachment = Some(Attachment::from_path(&path));
            self.notice = None;
            self.status = JobStatus::Idle;
        } else {
            self.notice = Some("Ese archivo no es una nota de voz .ogg / .opus".into());
        }
    }

    fn start_transcription(&mut self) {
        let Some(audio_path) = self.attachment.as_ref().map(|a| a.path.clone()) else {
            return;
        };
        self.transcript.clear();
        self.notice = None;
        self.status = JobStatus::starting();
        self.service.submit(TranscriptionRequest {
            audio_path,
            model: self.model,
            options: TranscriptionOptions {
                language: self.language,
            },
        });
    }

    fn file_section(&mut self, ui: &mut egui::Ui) {
        let action = AttachmentField::new(self.attachment.as_ref())
            .enabled(!self.status.is_running())
            .show(ui);
        match action {
            AttachmentAction::Browse => {
                if let Some(path) = file_actions::pick_audio_file() {
                    self.select_audio(path);
                }
            }
            AttachmentAction::Remove => {
                self.attachment = None;
                self.status = JobStatus::Idle;
            }
            AttachmentAction::None => {}
        }
    }

    fn settings_section(&mut self, ui: &mut egui::Ui) {
        let enabled = !self.status.is_running();
        egui::Grid::new("settings")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                let label = ui.label("Idioma");
                ui.add_enabled_ui(enabled, |ui| {
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(self.language.label())
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            for language in Language::ALL {
                                ui.selectable_value(&mut self.language, language, language.label());
                            }
                        })
                        .response
                        .labelled_by(label.id);
                });
                ui.end_row();

                let label = ui.label("Modelo");
                ui.add_enabled_ui(enabled, |ui| {
                    egui::ComboBox::from_id_salt("model")
                        .selected_text(self.model.label())
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            for model in WhisperModel::ALL {
                                let label = if self.downloader.is_downloaded(model) {
                                    format!("{}  {}", model.label(), icons::CHECK)
                                } else {
                                    model.label().to_string()
                                };
                                ui.selectable_value(&mut self.model, model, label);
                            }
                        })
                        .response
                        .labelled_by(label.id);
                });
                ui.end_row();
            });
    }

    fn action_section(&mut self, ui: &mut egui::Ui) {
        let can_start = self.attachment.is_some() && !self.status.is_running();
        let button =
            egui::Button::new(RichText::new(format!("{} Transcribir", icons::SPARKLE)).size(16.0))
                .min_size(egui::vec2(160.0, 34.0));
        if ui.add_enabled(can_start, button).clicked() {
            self.start_transcription();
        }

        ui.add_space(6.0);
        match &self.status {
            JobStatus::Idle => {}
            JobStatus::Running { message, progress } => {
                let bar = match progress {
                    Some(fraction) => egui::ProgressBar::new(*fraction),
                    None => egui::ProgressBar::new(0.0).animate(true),
                };
                ui.add(bar.text(message.as_str()));
            }
            JobStatus::Done(summary) => {
                ui.colored_label(SUCCESS_COLOR, format!("{} {summary}", icons::CHECK_CIRCLE));
            }
            JobStatus::Failed(error) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!("{} {error}", icons::WARNING_CIRCLE),
                );
            }
        }
        if let Some(notice) = &self.notice {
            ui.colored_label(ui.visuals().warn_fg_color, notice);
        }
    }

    fn transcript_section(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Transcripción").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let has_text = !self.transcript.trim().is_empty();
                if ui
                    .add_enabled(
                        has_text,
                        egui::Button::new(format!("{} Guardar .txt", icons::FLOPPY_DISK)),
                    )
                    .clicked()
                {
                    self.notice = match file_actions::save_transcript(
                        &self.transcript,
                        self.attachment.as_ref().map(|a| a.path.as_path()),
                    ) {
                        Ok(Some(path)) => Some(format!("Guardado en {}", path.display())),
                        Ok(None) => None,
                        Err(error) => Some(format!("No se pudo guardar: {error}")),
                    };
                }
                if ui
                    .add_enabled(
                        has_text,
                        egui::Button::new(format!("{} Copiar", icons::COPY)),
                    )
                    .clicked()
                {
                    ui.ctx().copy_text(self.transcript.clone());
                    self.notice = Some("Texto copiado al portapapeles".into());
                }
            });
        });

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_sized(
                ui.available_size(),
                egui::TextEdit::multiline(&mut self.transcript)
                    .hint_text("Aquí aparecerá el texto. Puedes editarlo antes de copiarlo.")
                    .desired_width(f32::INFINITY),
            );
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.handle_events();
        let ctx = ui.ctx().clone();
        self.handle_dropped_files(&ctx);

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("ogg-scribe");
            ui.label(
                RichText::new(
                    "Convierte notas de voz de WhatsApp en texto. Todo se procesa en tu equipo.",
                )
                .weak(),
            );
            ui.add_space(12.0);

            self.file_section(ui);
            ui.add_space(12.0);
            self.settings_section(ui);
            ui.add_space(12.0);
            self.action_section(ui);
            ui.separator();
            self.transcript_section(ui);
        });
    }
}

/// Genera las capturas del README renderizando la interfaz sin pantalla.
/// Se ejecuta a mano: `cargo test --release capturas -- --ignored`.
#[cfg(test)]
mod capturas {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use egui_kittest::Harness;

    use super::*;

    const OUTPUT_DIR: &str = "docs/capturas";
    const WINDOW_SIZE: [f32; 2] = [720.0, 640.0];

    fn harness(setup: impl FnOnce(&mut App)) -> Harness<'static, App> {
        let mut harness = Harness::builder()
            .with_size(WINDOW_SIZE)
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_eframe(|cc| {
                let mut app = App::new(cc, None);
                setup(&mut app);
                app
            });
        harness.run();
        harness
    }

    fn save(harness: &mut Harness<'_, App>, name: &str) {
        let image = harness.render().expect("no se pudo renderizar la ventana");
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(OUTPUT_DIR)
            .join(format!("{name}.png"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        image.save(&path).expect("no se pudo guardar la captura");
    }

    #[test]
    #[ignore = "genera imágenes para el README"]
    fn capturas_readme() {
        let mut inicio = harness(|_| {});
        save(&mut inicio, "inicio");

        let mut transcrito = harness(|app| {
            app.attachment = Some(Attachment {
                path: PathBuf::from("PTT-20261216-WA0007.ogg"),
                file_name: "PTT-20261216-WA0007.ogg".into(),
                size_bytes: 48_128,
                duration: Some(Duration::from_secs(14)),
            });
            app.status = JobStatus::Done("Listo: 0:14 de audio transcritos en 2.3 s".into());
            app.transcript = "Hola, ¿cómo estás? Te escribo para confirmar la reunión de \
                mañana a las diez. Lleva por favor los documentos que revisamos la semana \
                pasada y avísame si hay algún cambio. ¡Gracias!"
                .into();
        });
        save(&mut transcrito, "transcripcion");
    }
}
