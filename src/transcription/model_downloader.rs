use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use super::WhisperModel;
use crate::error::{AppError, AppResult};

const CHUNK_SIZE: usize = 64 * 1024;

/// Progreso de una descarga en bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: Option<u64>,
}

impl DownloadProgress {
    /// Fracción completada (0.0..=1.0) si se conoce el tamaño total.
    pub fn fraction(&self) -> Option<f32> {
        self.total
            .filter(|total| *total > 0)
            .map(|total| (self.downloaded as f64 / total as f64) as f32)
    }
}

/// Se encarga de que el modelo exista en disco, descargándolo si hace falta.
#[derive(Debug, Clone)]
pub struct ModelDownloader {
    models_dir: PathBuf,
}

impl Default for ModelDownloader {
    fn default() -> Self {
        Self::new(WhisperModel::default_models_dir())
    }
}

impl ModelDownloader {
    pub fn new(models_dir: impl Into<PathBuf>) -> Self {
        Self {
            models_dir: models_dir.into(),
        }
    }

    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }

    pub fn is_downloaded(&self, model: WhisperModel) -> bool {
        model.path_in(&self.models_dir).is_file()
    }

    /// Devuelve la ruta del modelo, descargándolo primero si no existe.
    pub fn ensure(
        &self,
        model: WhisperModel,
        mut on_progress: impl FnMut(DownloadProgress),
    ) -> AppResult<PathBuf> {
        let target = model.path_in(&self.models_dir);
        if target.is_file() {
            return Ok(target);
        }
        fs::create_dir_all(&self.models_dir)?;

        // Se descarga a un archivo temporal para no dejar modelos corruptos
        // si la descarga se interrumpe.
        let partial = target.with_extension("part");
        let result = download(&model.download_url(), &partial, &mut on_progress);
        if let Err(error) = result {
            let _ = fs::remove_file(&partial);
            return Err(error);
        }
        fs::rename(&partial, &target)?;
        Ok(target)
    }
}

fn download(
    url: &str,
    destination: &Path,
    on_progress: &mut impl FnMut(DownloadProgress),
) -> AppResult<()> {
    let response = ureq::get(url).call()?;
    let total = response.body().content_length();
    let mut reader = response.into_body().into_reader();
    let mut writer = BufWriter::new(File::create(destination)?);

    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut downloaded = 0u64;
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        writer.write_all(&buffer[..read])?;
        downloaded += read as u64;
        on_progress(DownloadProgress { downloaded, total });
    }
    writer.flush()?;

    if total.is_some_and(|total| total != downloaded) {
        return Err(AppError::Download("la descarga quedó incompleta".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_fraction() {
        let progress = DownloadProgress {
            downloaded: 50,
            total: Some(200),
        };
        assert_eq!(progress.fraction(), Some(0.25));
        let unknown = DownloadProgress {
            downloaded: 50,
            total: None,
        };
        assert_eq!(unknown.fraction(), None);
    }
}
