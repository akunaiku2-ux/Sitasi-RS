//! `sitasirs-auditor` — Auditor kesehatan sitasi `.docx` (`MASTER_PROMPT.md` §5.7.2 — *100% deterministik / 0% AI*),
//! deteksi retraksi berbasis snapshot CSV lokal Retraction Watch, penggabungan duplikat non-destruktif lewat
//! `LibraryDb` (ke Trash + mendukung Undo), serta *auto-sync* atomik `references.bib` dan `references.yml`.
//!
//! Seluruh modul di crate ini lintas OS murni Rust (tanpa Word COM, tanpa C library tambahan di luar rusqlite
//! bundled / flate2 pure Rust dari `zip`).

mod dedup;
mod health;
mod retraction;
mod sync;

pub use dedup::{MergeSuggestion, execute_merge, preview_duplicate_merges};
pub use health::{
    AuditItem, CitationAuditReport, LegacyCitationItem, MissingMetadataItem, RetractionCitedItem,
    audit_docx_bytes, audit_docx_file, find_uncited_references, missing_metadata_fields,
    render_audit_report_docx,
};
pub use retraction::{
    RetractionCheckReport, RetractionRecord, RetractionWatchIndex, parse_csv_rfc4180,
};
pub use sync::{SyncPaths, sync_bib_and_yml};

use sitasirs_core_model::RetractionStatus;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuditError {
    #[error("Berkas tidak dapat dibaca/ditulis ({path}): {message}")]
    Io { path: String, message: String },
    #[error("Basis data gagal: {0}")]
    Database(String),
    #[error("Format berkas atau CSV tidak valid: {0}")]
    Format(String),
    #[error("Gagal memformat/menulis laporan .docx: {0}")]
    Docx(String),
    #[error("Format ekspor gagal: {0}")]
    Export(String),
}

impl From<sitasirs_storage::StorageError> for AuditError {
    fn from(e: sitasirs_storage::StorageError) -> Self {
        AuditError::Database(e.to_string())
    }
}

impl From<sitasirs_core_model::ModelError> for AuditError {
    fn from(e: sitasirs_core_model::ModelError) -> Self {
        AuditError::Format(e.to_string())
    }
}

impl From<sitasirs_formats::FormatError> for AuditError {
    fn from(e: sitasirs_formats::FormatError) -> Self {
        AuditError::Export(e.to_string())
    }
}

impl From<sitasirs_word_protocol::WordPortError> for AuditError {
    fn from(e: sitasirs_word_protocol::WordPortError) -> Self {
        AuditError::Docx(e.to_string())
    }
}

pub(crate) fn status_label_id(st: RetractionStatus) -> &'static str {
    match st {
        RetractionStatus::Retracted => "Retracted (Ditarik)",
        RetractionStatus::ExpressionOfConcern => "Expression of Concern",
        RetractionStatus::Corrected => "Corrected / Correction",
        RetractionStatus::None => "Tidak ada catatan retraksi",
    }
}

#[cfg(test)]
mod tests;
