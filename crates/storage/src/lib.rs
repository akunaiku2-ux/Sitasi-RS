//! `sitasirs-storage` — SQLite (WAL + FTS5) dengan relative path PDF dan fitur pustaka lengkap.

mod backup;
mod crud;
mod error;
mod helpers;
mod import_pdf;
mod schema;

pub use error::StorageError;
pub use helpers::{BulkImportSummary, DuplicatePair, ListScope, SidebarCounts};
pub use import_pdf::{
    attachment_disk_path, hex_lower, link_pdf_copy_into_layout, sanitize_pdf_filename_stem,
    sha256_hex,
};

use std::path::PathBuf;

use rusqlite::Connection;
use sitasirs_core_model::Reference;

use crate::helpers::UndoSnapshot;

/// Koneksi SQLite utama perpustakaan (`library.sqlite` dalam root data portabel).
pub struct LibraryDb {
    pub(crate) conn: Connection,
    pub(crate) data_root: PathBuf,
    pub(crate) undo_stack: Vec<UndoSnapshot>,
    pub(crate) redo_stack: Vec<UndoSnapshot>,
}

impl LibraryDb {
    /// Membuka koneksi SQLite ke file yang sudah ada tanpa membuat folder baru (mis. salinan Zotero read-only bila diaktifkan).
    /// Penggunaan utama adalah [`LibraryDb::open`].
    pub fn path(&self) -> PathBuf {
        self.data_root.join("library.sqlite")
    }

    /// Root data portabel untuk database ini.
    pub fn data_root(&self) -> &std::path::Path {
        &self.data_root
    }

    /// Mengambil referensi tunggal (`None` bila tidak ditemukan).
    pub fn get(&self, id: &str) -> Result<Option<Reference>, StorageError> {
        helpers::load_reference_by_id(&self.conn, id)
    }
}

#[cfg(test)]
mod tests;
