use std::path::PathBuf;

/// Errores de dominio de la aplicación.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Formato no soportado: «{0}». Usa archivos .ogg u .opus")]
    UnsupportedFormat(String),

    #[error("No se pudo leer «{path}»: {source}")]
    FileRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("El archivo no es un Ogg/Opus válido: {0}")]
    InvalidAudio(String),

    #[error("Error al decodificar Opus: {0}")]
    Decode(#[from] opus::Error),

    #[error("El audio está vacío")]
    EmptyAudio,

    #[error("Error de E/S: {0}")]
    Io(#[from] std::io::Error),
}

pub type AppResult<T> = Result<T, AppError>;
