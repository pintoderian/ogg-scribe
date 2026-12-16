//! Núcleo reutilizable de ogg-scribe: decodificación de audio y transcripción.
//!
//! La interfaz gráfica vive en el binario (`src/main.rs` + `src/ui`), de modo que
//! este crate puede usarse también desde una CLI, tests u otras aplicaciones.

pub mod audio;
pub mod error;
pub mod service;
pub mod transcription;

pub use error::{AppError, AppResult};
