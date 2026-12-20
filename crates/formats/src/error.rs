use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum FormatError {
    #[error(
        "Format file referensi tidak dikenali (gunakan .bib, .ris, .enw, .nbib, .json, atau .yml)"
    )]
    UnknownFormat,
    #[error("Gagal memparse {format}: {message}")]
    Parse { format: String, message: String },
    #[error("File impor kosong atau tidak berisi entri referensi yang sah untuk format {format}")]
    EmptyImport { format: String },
    #[error("Gagal membaca/menulis file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Database SQLite ({kind}) tidak dapat dibaca: {message}")]
    Sqlite { kind: String, message: String },
}

impl FormatError {
    pub(crate) fn parse(format: &str, message: impl Into<String>) -> Self {
        Self::Parse {
            format: format.to_string(),
            message: message.into(),
        }
    }
}
