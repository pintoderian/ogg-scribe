// Oculta la consola en Windows al ejecutar la versión release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;

use eframe::egui;

const APP_NAME: &str = "ogg-scribe";

fn main() -> eframe::Result {
    // Permite abrir un audio directamente: `ogg-scribe nota.ogg` o «Abrir con…».
    let initial_file = std::env::args_os().nth(1).map(std::path::PathBuf::from);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ogg-scribe · Notas de voz a texto")
            .with_inner_size([720.0, 640.0])
            .with_min_inner_size([480.0, 460.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|creation_context| Ok(Box::new(ui::App::new(creation_context, initial_file)))),
    )
}
