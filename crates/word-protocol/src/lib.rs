//! `sitasirs-word-protocol` — format field ADDIN CSL sitasi/daftar pustaka di Microsoft Word (`§9.1`).
//!
//! Field klasik (`wdFieldAddin = 81`) dipakai karena stabil, berfungsi pada Word Desktop tanpa add-in VSTO
//! Office JS yang harus di-sideload, dan teks hasil di dalamnya dapat diformat penuh (italic nama jurnal,
//! hanging indent daftar pustaka 1,27 cm / 36 pt) serta *unlink*-safe saat *Export Clean Copy*.
//!
//! Kompatibilitas dua arah:
//! - Menulis SitasiRS `ADDIN CSL_CITATION {"citationID": ..., "citationItems": [{"id", "uris", "itemData"}], ...}`
//!   (setiap `itemData` adalah CSL-JSON lengkap → *traveling library* mandiri walau dibuka di komputer tanpa DB
//!   SitasiRS!). Di `properties.sitasirs` kita menandai bahwa field ini milik SitasiRS.
//! - Membaca field Zotero (`ADDIN ZOTERO_ITEM CSL_CITATION ...`, `ADDIN ZOTERO_BIBL ... CSL_BIBLIOGRAPHY`)
//!   dan field klasik Mendeley Desktop (`ADDIN CSL_CITATION` dengan `properties.mendeley` dan URI
//!   `mendeley.com/documents/?uuid=...`, `ADDIN Mendeley Bibliography CSL_BIBLIOGRAPHY`).
//!
//! Modul ini 100% *cross-platform* (`WordDocumentPort` trait + `MockDocument` + pembaca/penulis `.docx`),
//! sehingga diuji penuh di CI Ubuntu dan Windows, sedangkan jembatan COM ke Word asli ada di `word-bridge-win`.

mod model;
mod ooxml;
mod traveling;
mod workflow;

pub use model::{
    FieldInsertionSpec, MockDocument, MockField, MockItem, MockParagraph, MockRun, MockUndoEntry,
    StoryLocation, UndoRecordGuard, WordDocumentPort, WordFieldInfo, WordPortError,
};
pub use ooxml::{
    BodyBlock, DocxInspection, ParsedDocxField, StoryKind, export_clean_docx_file, inspect_docx,
    inspect_docx_bytes, write_clean_docx,
};
pub use traveling::{
    CitationClusterData, CitationItemData, FieldOrigin, ImportTravelingResult,
    build_csl_bibliography_code, build_csl_citation_code, build_sitasis_citation_plain_fallback,
    classify_field_code, extract_balanced_json_object, extract_citation_data,
    extract_citations_from_fields, import_traveling_library, is_bibliography_code,
    is_sitasirs_citation_code, parse_citation_json,
};
pub use workflow::{
    CleanCopyResult, RefreshSummary, collect_cited_references_in_doc, export_clean_copy_to_dir,
    insert_citation_and_refresh, insert_citation_field_only, refresh_bibliography_only,
    refresh_document,
};

use sitasirs_csl_engine::ParagraphFormatSpec;

/// Konstanta VBA Word `WdFieldType.wdFieldAddin` (`§9.1`: nilai `81`).
pub const WD_FIELD_ADDIN: i32 = 81;
/// Konstanta `WdFieldType.wdFieldAddin` kedua tidak ada — gunakan `wdFieldAddin = 81` untuk semua field SitasiRS.

/// Kode field Word harus dibungkus spasi depan & belakang saat ditulis via `Fields.Add` pada Word COM
/// (`" ADDIN CSL_CITATION {...} "`). Fungsi pembaca (`trim()`) juga menoleransi tanpa spasi.
pub fn wrap_field_instruction(raw_instruction: &str) -> String {
    format!(" {} ", raw_instruction.trim())
}

/// Konversi nilai gaya teks paragraf `first_line_indent_pt` ke RTF twip (`36 pt` → `720` twip).
pub fn hanging_indent_twips(para: &ParagraphFormatSpec) -> (i32, i32) {
    (
        (para.left_indent_pt * 20.0).round() as i32,
        (para.first_line_indent_pt * 20.0).round() as i32,
    )
}

#[cfg(test)]
mod tests;
