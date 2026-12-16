use std::fmt;
use std::path::{Path, PathBuf};

const MODELS_BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

/// Modelos de Whisper (formato ggml) disponibles para descargar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WhisperModel {
    Tiny,
    #[default]
    Base,
    Small,
    LargeTurbo,
}

impl WhisperModel {
    pub const ALL: [WhisperModel; 4] = [
        WhisperModel::Tiny,
        WhisperModel::Base,
        WhisperModel::Small,
        WhisperModel::LargeTurbo,
    ];

    pub fn file_name(self) -> &'static str {
        match self {
            WhisperModel::Tiny => "ggml-tiny.bin",
            WhisperModel::Base => "ggml-base.bin",
            WhisperModel::Small => "ggml-small.bin",
            WhisperModel::LargeTurbo => "ggml-large-v3-turbo-q5_0.bin",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WhisperModel::Tiny => "Tiny · 75 MB · muy rápido",
            WhisperModel::Base => "Base · 142 MB · equilibrado",
            WhisperModel::Small => "Small · 466 MB · más preciso",
            WhisperModel::LargeTurbo => "Large v3 Turbo · 547 MB · máxima precisión",
        }
    }

    pub fn download_url(self) -> String {
        format!("{MODELS_BASE_URL}/{}", self.file_name())
    }

    /// Ruta donde se guarda el modelo dentro de `models_dir`.
    pub fn path_in(self, models_dir: &Path) -> PathBuf {
        models_dir.join(self.file_name())
    }

    /// Carpeta por defecto para los modelos, según el sistema operativo:
    /// - Linux: `~/.local/share/ogg-scribe/models`
    /// - macOS: `~/Library/Application Support/ogg-scribe/models`
    /// - Windows: `%APPDATA%\ogg-scribe\models`
    pub fn default_models_dir() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("ogg-scribe")
            .join("models")
    }
}

impl fmt::Display for WhisperModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_download_url() {
        assert_eq!(
            WhisperModel::Base.download_url(),
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin"
        );
    }

    #[test]
    fn every_model_has_a_unique_file() {
        let mut names: Vec<_> = WhisperModel::ALL.iter().map(|m| m.file_name()).collect();
        names.dedup();
        assert_eq!(names.len(), WhisperModel::ALL.len());
    }
}
