//! Componente visual tipo «adjunto»: zona para soltar archivos cuando está
//! vacío y tarjeta con los datos del audio cuando ya hay uno seleccionado.

use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Shape, Stroke,
};
use ogg_scribe::audio;

use super::formatting::{format_duration, format_size};
use super::icons;

const EMPTY_HEIGHT: f32 = 150.0;
const ICON_SIZE: f32 = 46.0;
const RADIUS: u8 = 12;
const ACCENT: Color32 = Color32::from_rgb(37, 211, 102);

/// Archivo adjuntado con los metadatos que se muestran en la tarjeta.
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    pub path: PathBuf,
    pub file_name: String,
    pub size_bytes: u64,
    pub duration: Option<Duration>,
}

impl Attachment {
    pub fn from_path(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            file_name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            size_bytes: std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0),
            duration: audio::probe_duration(path).ok(),
        }
    }

    /// Línea secundaria de la tarjeta: «Audio Opus · 23 KB · 0:05».
    fn details(&self) -> String {
        let mut parts = vec!["Audio Opus".to_string(), format_size(self.size_bytes)];
        if let Some(duration) = self.duration {
            parts.push(format_duration(duration));
        }
        parts.join(" · ")
    }
}

/// Acción que el usuario pidió sobre el componente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentAction {
    None,
    Browse,
    Remove,
}

/// Widget reutilizable. El arrastre de archivos lo gestiona la ventana (es un
/// evento global); aquí sólo se refleja visualmente.
pub struct AttachmentField<'a> {
    attachment: Option<&'a Attachment>,
    enabled: bool,
}

impl<'a> AttachmentField<'a> {
    pub fn new(attachment: Option<&'a Attachment>) -> Self {
        Self {
            attachment,
            enabled: true,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> AttachmentAction {
        let is_dragging = self.enabled && ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        match self.attachment {
            Some(attachment) => self.show_card(ui, attachment, is_dragging),
            None => self.show_drop_zone(ui, is_dragging),
        }
    }

    fn show_drop_zone(&self, ui: &mut egui::Ui, is_dragging: bool) -> AttachmentAction {
        let size = egui::vec2(ui.available_width(), EMPTY_HEIGHT);
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(size, sense);
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

        let visuals = ui.visuals();
        let highlighted = is_dragging || (self.enabled && response.hovered());
        let (border, fill) = if highlighted {
            (ACCENT, ACCENT.gamma_multiply(0.08))
        } else {
            (visuals.weak_text_color(), visuals.faint_bg_color)
        };

        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(RADIUS), fill);
        painter.extend(dashed_border(rect.shrink(1.0), Stroke::new(1.5, border)));

        let center = rect.center();
        painter.text(
            center - egui::vec2(0.0, 32.0),
            Align2::CENTER_CENTER,
            icons::MICROPHONE,
            FontId::proportional(30.0),
            border,
        );
        let title = if is_dragging {
            "Suelta el archivo para adjuntarlo"
        } else {
            "Arrastra aquí tu nota de voz"
        };
        painter.text(
            center + egui::vec2(0.0, 6.0),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(16.0),
            visuals.strong_text_color(),
        );
        painter.text(
            center + egui::vec2(0.0, 30.0),
            Align2::CENTER_CENTER,
            "o haz clic para buscarla  ·  .ogg  .opus",
            FontId::proportional(13.0),
            visuals.weak_text_color(),
        );

        if response.clicked() {
            AttachmentAction::Browse
        } else {
            AttachmentAction::None
        }
    }

    fn show_card(
        &self,
        ui: &mut egui::Ui,
        attachment: &Attachment,
        is_dragging: bool,
    ) -> AttachmentAction {
        let visuals = ui.visuals().clone();
        let border = if is_dragging {
            ACCENT
        } else {
            visuals.widgets.noninteractive.bg_stroke.color
        };
        let mut action = AttachmentAction::None;

        egui::Frame::new()
            .fill(visuals.faint_bg_color)
            .stroke(Stroke::new(1.5, border))
            .corner_radius(RADIUS)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    file_icon(ui);
                    ui.add_space(6.0);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(self.enabled, |ui| {
                            let remove = ui
                                .add(
                                    egui::Button::new(RichText::new(icons::X).size(16.0))
                                        .frame(false),
                                )
                                .on_hover_text("Quitar archivo");
                            if remove.clicked() {
                                action = AttachmentAction::Remove;
                            }
                            if ui
                                .button(format!("{} Cambiar", icons::ARROWS_CLOCKWISE))
                                .clicked()
                            {
                                action = AttachmentAction::Browse;
                            }
                        });

                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.add_space(4.0);
                            ui.add(
                                egui::Label::new(RichText::new(&attachment.file_name).strong())
                                    .truncate(),
                            )
                            .on_hover_text(attachment.path.display().to_string());
                            ui.label(RichText::new(attachment.details()).weak().small());
                        });
                    });
                });
            });

        action
    }
}

/// Cuadro de color con el ícono del tipo de archivo.
fn file_icon(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ICON_SIZE, ICON_SIZE), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), ACCENT);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        icons::WAVEFORM,
        FontId::proportional(22.0),
        Color32::WHITE,
    );
}

fn dashed_border(rect: Rect, stroke: Stroke) -> Vec<Shape> {
    let path = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    Shape::dashed_line(&path, stroke, 8.0, 5.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_details_line() {
        let attachment = Attachment {
            path: PathBuf::from("nota.ogg"),
            file_name: "nota.ogg".into(),
            size_bytes: 23_552,
            duration: Some(Duration::from_secs(5)),
        };
        assert_eq!(attachment.details(), "Audio Opus · 23 KB · 0:05");
    }
}
