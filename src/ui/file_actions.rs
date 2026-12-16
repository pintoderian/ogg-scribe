//! Diálogos nativos del sistema para abrir y guardar archivos.

use std::path::{Path, PathBuf};

use ogg_scribe::audio::SUPPORTED_EXTENSIONS;

/// Abre el selector nativo filtrando por audios soportados.
pub fn pick_audio_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Elige una nota de voz")
        .add_filter("Notas de voz (Ogg/Opus)", SUPPORTED_EXTENSIONS)
        .pick_file()
}

/// Pide una ruta y guarda el texto. Devuelve la ruta si se guardó.
pub fn save_transcript(text: &str, audio_path: Option<&Path>) -> std::io::Result<Option<PathBuf>> {
    let suggested = audio_path
        .and_then(Path::file_stem)
        .and_then(|stem| stem.to_str())
        .map(|stem| format!("{stem}.txt"))
        .unwrap_or_else(|| "transcripcion.txt".into());

    let Some(path) = rfd::FileDialog::new()
        .set_title("Guardar transcripción")
        .set_file_name(suggested)
        .add_filter("Texto", &["txt"])
        .save_file()
    else {
        return Ok(None);
    };

    std::fs::write(&path, text)?;
    Ok(Some(path))
}
