//! Tipe error dasar model dan jalur data SitasiRS (tanpa `unwrap`/`panic`).

use std::path::PathBuf;

use thiserror::Error;

/// Error yang dapat dipulihkan pada konfigurasi, path portabel, dan I/O atomik.
#[derive(Debug, Error)]
pub enum ModelError {
    #[error("Operasi file gagal pada {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error(
        "Folder data tidak dapat ditulis (mungkin read-only seperti C:\\Program Files): {path}. Pesan ramah: pilih folder data lain melalui Pengaturan atau jalankan dengan --data-dir <folder lain>."
    )]
    ReadOnlyFolder { path: PathBuf },
    #[error("Path relatif tidak sah ('{value}'): {reason}")]
    InvalidRelativePath { value: String, reason: String },
    #[error("Berkas config.toml gagal dibaca atau diparse: {reason}")]
    ConfigParse { reason: String },
    #[error("Format JSON data referensi tidak sah: {reason}")]
    JsonFormat { reason: String },
}

impl ModelError {
    pub(crate) fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }

    /// Pesan ramah berbahasa Indonesia dan Inggris untuk ditampilkan di dialog GUI saat folder read-only.
    pub fn friendly_user_message(&self) -> String {
        match self {
            Self::ReadOnlyFolder { path } => format!(
                "Folder data tidak dapat ditulis:\n{}\n\nSitasiRS berjalan dalam mode portabel tetapi folder ini mungkin berada di lokasi khusus admin (mis. C:\\Program Files) atau memiliki izin baca-saja. Silakan pilih folder data lain (mis. D:\\SitasiRS-Data atau Dokumen\\SitasiRS) melalui dialog pemilih folder, atau jalankan ulang dengan opsi --data-dir <folder>. Data Anda tidak akan diubah.\n\nEnglish: The data folder is read-only. Please choose a writable folder (or pass --data-dir). No panic or crash occurred.",
                path.display()
            ),
            Self::InvalidRelativePath { value, reason } => format!(
                "Path relatif '{value}' ditolak demi keamanan ({reason}). Semua berkas PDF disimpan relatif terhadap folder data."
            ),
            other => other.to_string(),
        }
    }
}
