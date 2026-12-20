//! Jenis error lapisan penyimpanan (selalu dikembalikan sebagai `Result`, tanpa panic).

use thiserror::Error;

use sitasirs_core_model::ModelError;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite gagal: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Model/IO inti gagal: {0}")]
    Model(#[from] ModelError),
    #[error("Operasi file penyimpanan gagal pada {path}: {source}")]
    Io {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Data JSON backup tidak valid atau versi tidak didukung: {reason}")]
    BackupFormat { reason: String },
    #[error("Referensi dengan id '{0}' tidak ditemukan")]
    ReferenceNotFound(String),
    #[error("Koleksi dengan id '{0}' tidak ditemukan")]
    CollectionNotFound(String),
    #[error("Pemindahan folder ditolak: struktur folder akan menjadi siklus ({0})")]
    CollectionCycle(String),
}

impl StorageError {
    pub(crate) fn io(path: impl Into<std::path::PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}
