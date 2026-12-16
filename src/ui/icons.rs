//! Íconos de la interfaz (Phosphor, estilo línea), cargados como fuente.

use eframe::egui;

pub use egui_phosphor::regular::{
    ARROWS_CLOCKWISE, CHECK, CHECK_CIRCLE, COPY, FLOPPY_DISK, MICROPHONE, SPARKLE, WARNING_CIRCLE,
    WAVEFORM, X,
};

/// Registra la fuente de íconos junto a las fuentes por defecto de egui.
pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    ctx.set_fonts(fonts);
}
