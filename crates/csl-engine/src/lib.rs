//! `sitasirs-csl-engine` — pembungkus `hayagriva` + `citationberg` untuk pemformatan CSL 1.0.2.
//!
//! Menyediakan gaya bawaan (APA 7, IEEE, Vancouver/NLM, Harvard, Chicago, MLA), pemuatan berkas `.csl`
//! kustom pengguna (`./data/csl_styles/*.csl`), toggle locale `id-ID` / `en-US` (`dkk.`/`et al.`,
//! `dan`/`&`), disambiguasi tahun (`2024a`/`2024b`), penomoran IEEE/Vancouver, serta hasil dalam bentuk
//! `Vec<RichSpan>` (`italic`/`bold`/`sup`/`sub`/`link`) yang dapat dirender ke teks, RTF (dengan *hanging
//! indent* 1,27 cm / 36 pt), dan OOXML Word.

mod catalog;
mod engine;
mod rich;

pub use catalog::{
    CatalogEntry, bundled_len, catalog_declared_len, catalog_len, is_bundled, search_catalog,
};

pub use engine::{
    BibliographyRender, CitationInput, CitationOptions, CslEngine, FormattedText,
    RenderedBibliographyItem,
};
pub use rich::{
    ParagraphFormatSpec, RichSpan, plain_text, runs_to_ooxml, spans_to_ooxml_paragraph,
    spans_to_plain, spans_to_rtf, xml_escape,
};

use std::path::{Path, PathBuf};

use thiserror::Error;

/// Gaya CSL bawaan yang dibundel langsung ke biner dari `assets/csl/` (tanpa mengunduh saat runtime).
pub const BUNDLED_STYLE_SPECS: &[(&str, &str, &str)] = &[
    (
        "apa",
        "APA 7th Edition",
        include_str!("../../../assets/csl/apa.csl"),
    ),
    (
        "apa-6th-edition",
        "APA 6th Edition",
        include_str!("../../../assets/csl/apa-6th-edition.csl"),
    ),
    ("ieee", "IEEE", include_str!("../../../assets/csl/ieee.csl")),
    (
        "nlm-citation-sequence-brackets",
        "Vancouver (NLM, [1])",
        include_str!("../../../assets/csl/nlm-citation-sequence-brackets.csl"),
    ),
    (
        "nlm-citation-sequence",
        "Vancouver (NLM, nomor tanpa kurawal)",
        include_str!("../../../assets/csl/nlm-citation-sequence.csl"),
    ),
    (
        "harvard-cite-them-right",
        "Harvard (Cite Them Right)",
        include_str!("../../../assets/csl/harvard-cite-them-right.csl"),
    ),
    (
        "chicago-author-date",
        "Chicago (Author-Date)",
        include_str!("../../../assets/csl/chicago-author-date.csl"),
    ),
    (
        "chicago-notes",
        "Chicago (Notes & Bibliography)",
        include_str!("../../../assets/csl/chicago-notes.csl"),
    ),
    (
        "modern-language-association",
        "MLA 9th",
        include_str!("../../../assets/csl/modern-language-association.csl"),
    ),
];

/// Teks XML locale bawaan untuk Bahasa Indonesia (`id-ID`: `dkk.`, `dan`) dan Inggris (`en-US`: `et al.`, `and`).
pub const LOCALE_ID_XML: &str = include_str!("../../../assets/locales/locales-id-ID.xml");
pub const LOCALE_EN_XML: &str = include_str!("../../../assets/locales/locales-en-US.xml");

/// Deskripsi satu gaya sitasi (bawaan maupun berkas `.csl` kustom milik pengguna).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleInfoItem {
    pub id: String,
    pub label: String,
    pub is_custom: bool,
    pub path: Option<PathBuf>,
}

/// Error pemformatan CSL — selalu dikembalikan sebagai `Result`, tanpa `unwrap` pada input pengguna.
#[derive(Debug, Error)]
pub enum CslError {
    #[error("Gaya sitasi '{id}' tidak ditemukan di gaya bawaan maupun folder {searched}")]
    StyleNotFound { id: String, searched: PathBuf },
    #[error("Berkas gaya CSL tidak dapat dibaca ({path}): {message}")]
    Io { path: PathBuf, message: String },
    #[error("Berkas gaya CSL tidak valid: {message}")]
    InvalidStyle { message: String },
    #[error("Gaya CSL dependen '{parent}' membutuhkan gaya induk; gunakan berkas .csl independen.")]
    DependentStyle { parent: String },
    #[error("Locale CSL tidak valid: {message}")]
    InvalidLocale { message: String },
    #[error("Tidak dapat memformat daftar pustaka untuk gaya '{0}' (gaya tanpa daftar pustaka)")]
    NoBibliography(String),
}

/// Daftar gaya CSL bawaan sebagai pasangan `(id, label)`.
pub fn bundled_styles() -> Vec<StyleInfoItem> {
    BUNDLED_STYLE_SPECS
        .iter()
        .map(|(id, label, _)| StyleInfoItem {
            id: (*id).to_string(),
            label: (*label).to_string(),
            is_custom: false,
            path: None,
        })
        .collect()
}

/// Mencantumkan gaya bawaan + seluruh file `.csl` kustom di dalam folder `custom_dir`
/// (`<root_data>/csl_styles/`). Nama file tanpa `.csl` menjadi ID gaya.
pub fn list_available_styles(custom_dir: Option<&Path>) -> Vec<StyleInfoItem> {
    let mut out = bundled_styles();
    if let Some(dir) = custom_dir {
        if let Ok(entries) = std::fs::read_dir(dir) {
            let mut custom: Vec<StyleInfoItem> = Vec::new();
            for ent in entries.flatten() {
                let p = ent.path();
                let is_csl = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("csl"));
                if is_csl && p.is_file() {
                    let stem = p
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    if !stem.is_empty() {
                        custom.push(StyleInfoItem {
                            id: stem.clone(),
                            label: format!("{stem} (Kustom)"),
                            is_custom: true,
                            path: Some(p),
                        });
                    }
                }
            }
            custom.sort_by(|a, b| {
                a.label
                    .to_ascii_lowercase()
                    .cmp(&b.label.to_ascii_lowercase())
            });
            out.extend(custom);
        }
    }
    out
}

#[cfg(test)]
mod tests;
