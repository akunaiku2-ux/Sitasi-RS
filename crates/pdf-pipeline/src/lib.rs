//! `sitasirs-pdf-pipeline` — pipeline PDF multi-tahap (`MASTER_PROMPT.md` §5.4):
//!
//! - Validasi magic 5 byte `%PDF-` (`Stage 0`).
//! - Perhitungan SHA-256 (`storage::import_pdf` / fungsi lokal `sha256_hex`).
//! - Pada Windows PDFium tertaut statis ke `SitasiRS.exe` (`global_pdfium()` lewat `bind_to_statically_linked_library()`),
//!   sedangkan di Linux/non-Windows `libpdfium.so` dimuat dinamis dari samping executable (`global_pdfium()`).
//! - Ekstraksi metadata `/Info` (Title, Author, Subject, Keywords), URL DOI dari link URI annotation
//!   halaman 1–2, teks halaman 1–2 (`clean_pdf_hyphenation`), deteksi PDF hasil *scan*.
//! - Heuristik konteks Indonesia/OJS (`id-norm::infer_title_from_first_page`, pola `Vol`, `No`, `hal.`,
//!   `e-ISSN`, `p-ISSN`, dan gelar Indonesia seperti *Dr. ... M.Si.* yang HANYA dibersihkan pada penulis).
//! - Skor kepercayaan `0–100` (`🟢 Verified ≥85`, `🟡 NeedsReview 50–84`, `🔴 Unresolved <50`).
//! - Render *thumbnail* halaman 1 & halaman 2 sebagai RGBA (`RenderedBitmap` murni tanpa dependensi `image`).
//! - Konversi ke `Reference` lokal (`MetadataSource::PdfInternal`) siap dibandingkan dengan hasil lookup
//!   Crossref/OpenAlex/DataCite/PubMed di modal *Verify Metadata*.

mod naming;
mod pdfium_layer;
mod score;
mod xmp;

pub use naming::{
    build_pdf_stem_from_template, sanitize_windows_stem, truncate_stem_for_max_path,
    unique_pdf_filename, unique_pdf_target_on_disk,
};
pub use pdfium_layer::{
    RawPdfiumData, RenderedBitmap, extract_with_pdfium, find_pdfium_library_in_dir, global_pdfium,
    render_pages_from_bytes, render_thumbnail_from_path, search_text_in_pdf_bytes,
    search_text_with_pdfium,
};
pub use score::{
    ConfidenceAssessment, clean_title_hint, detect_scanned_from_text, is_junk_pdf_info_title,
    score_pdf_metadata_match,
};
pub use xmp::{XmpMetadata, extract_xmp_metadata};

use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};
use sitasirs_core_model::{Author, MetadataSource, Reference};
use sitasirs_id_norm::{
    DoiContext, clean_author_name, extract_doi_candidates, extract_isbns, extract_issns,
    extract_journal_patterns, infer_title_from_first_page, normalize_isbn, normalize_issn,
};
use thiserror::Error;

/// Hasil ekstraksi mentah tahap lokal (sebelum verifikasi online opsional).
#[derive(Debug, Clone, PartialEq)]
pub struct PdfExtraction {
    pub sha256: String,
    pub byte_len: u64,
    pub page_count: u32,
    pub is_scanned: bool,
    pub info_title: Option<String>,
    pub info_author: Option<String>,
    pub info_subject: Option<String>,
    pub info_keywords: Option<String>,
    /// Teks halaman 1 dan halaman 2 yang sudah digabung & dirapikan kata terpenggal (`hyphenation`).
    pub text_pages_1_2: String,
    pub text_page_1: String,
    pub text_page_2: String,
    /// URL dari tautan hyperlink (`URI`) pada anotasi halaman 1–2.
    pub link_urls: Vec<String>,
    /// DOI yang diambil HANYA dari judul/header/URI halaman 1 (bukan dari daftar pustaka artikel lain!).
    pub primary_doi: Option<String>,
    pub arxiv_id: Option<String>,
    pub isbn: Option<String>,
    pub candidate_title: String,
    pub candidate_authors: Vec<String>,
    pub candidate_journal: Option<String>,
    pub volume: Option<String>,
    pub issue: Option<String>,
    pub pages: Option<String>,
    pub issn: Option<String>,
    pub eissn: Option<String>,
    pub abstract_text: String,
    pub local_reference: Reference,
    /// Pesan jika PDFium tidak tersedia tetapi file tetap PDF valid (fallback metadata dari nama file).
    pub pdfium_error: Option<String>,
}

#[derive(Debug, Error)]
pub enum PdfError {
    #[error("Berkas '{path}' bukan PDF yang sah (5 byte awal bukan `%PDF-`).")]
    InvalidPdfHeader { path: String },
    #[error("Berkas PDF tidak dapat dibaca ({path}): {message}")]
    ReadFailed { path: String, message: String },
    #[error("Gagal memuat library PDFium dari '{path}': {message}")]
    PdfiumLoadFailed { path: String, message: String },
    #[error("Library PDFium belum tersedia atau gagal diinisialisasi: {0}")]
    PdfiumUnavailable(String),
    #[error("Operasi PDFium gagal: {0}")]
    PdfiumOperation(String),
    #[error("Path tujuan melebihi batas Windows MAX_PATH (260 karakter): {0}")]
    PathTooLong(String),
}

/// Memeriksa bahwa byte awal file adalah tepat 5 byte `%PDF-` (`0x25 0x50 0x44 0x46 0x2D`).
pub fn has_pdf_magic(bytes: &[u8]) -> bool {
    bytes.len() >= 5 && bytes.get(..5) == Some(b"%PDF-")
}

/// Menghitung SHA-256 hex (64 karakter lowercase) untuk deduplikasi PDF (`§3.2`).
pub fn sha256_hex(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut s = String::with_capacity(64);
    for b in digest {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Mengambil hint metadata dari nama berkas bila PDF tidak punya teks / `/Info` cukup baik.
pub fn hint_from_filename(path: &Path) -> (String, Option<String>, Option<i32>) {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut year: Option<i32> = None;
    for tok in stem.split(|c: char| !c.is_ascii_digit()) {
        if tok.len() == 4 {
            if let Ok(y) = tok.parse::<i32>() {
                if (1900..=2100).contains(&y) {
                    year = Some(y);
                    break;
                }
            }
        }
    }
    let mut parts: Vec<&str> = stem
        .split(['_', '-'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    // Template default `{year}_{first_author}_{short_title}`: buang token tahun di awal untuk judul.
    if parts
        .first()
        .is_some_and(|p| p.len() == 4 && p.chars().all(|c| c.is_ascii_digit()))
    {
        parts.remove(0);
    }
    let human_title = if !parts.is_empty() {
        parts.join(" ")
    } else {
        stem.replace(['_', '-'], " ").trim().to_string()
    };
    (human_title, parts.first().map(|s| (*s).to_string()), year)
}

/// Tahap 1–3 lokal: baca byte, validasi `%PDF-`, hitung SHA-256, panggil PDFium (dari folder executable),
/// bangun `Reference` lokal (`MetadataSource::PdfInternal`, `VerificationStatus::NeedsReview`).
/// Bila PDFium tidak tersedia di lingkungan pengguna, tetap mengembalikan `Ok(PdfExtraction)` dari metadata
/// dasar/nama file dengan `pdfium_error = Some(penjelasan)` agar alur *add PDF* tidak terhenti diam-diam.
pub fn extract_local_from_path(path: &Path) -> Result<PdfExtraction, PdfError> {
    let bytes = fs::read(path).map_err(|e| PdfError::ReadFailed {
        path: path.display().to_string(),
        message: e.to_string(),
    })?;
    extract_local_from_bytes(&bytes)
}

pub fn extract_local_from_bytes(bytes: &[u8]) -> Result<PdfExtraction, PdfError> {
    extract_local_from_bytes_with_pdfium(bytes, None)
}

pub fn extract_local_from_bytes_with_pdfium(
    bytes: &[u8],
    pdfium: Option<&pdfium_render::prelude::Pdfium>,
) -> Result<PdfExtraction, PdfError> {
    if !has_pdf_magic(bytes) {
        return Err(PdfError::InvalidPdfHeader {
            path: "<bytes di memori>".to_string(),
        });
    }
    let sha = sha256_hex(bytes);

    let raw_pdf_data = match pdfium {
        Some(p) => pdfium_layer::extract_raw_with_instance(p, bytes).ok(),
        None => pdfium_layer::extract_via_default_runtime(bytes).ok(),
    };

    let xmp_meta = xmp::extract_xmp_metadata(bytes);
    let (page_count, info_title, info_author, info_subject, info_keywords, t1, t2, links, pdfium_error) =
        match &raw_pdf_data {
            Some(d) => (
                d.page_count,
                d.info_title.clone().or_else(|| xmp_meta.title.clone()),
                d.info_author.clone().or_else(|| {
                    if xmp_meta.authors.is_empty() {
                        None
                    } else {
                        Some(xmp_meta.authors.join("; "))
                    }
                }),
                d.info_subject.clone(),
                d.info_keywords.clone(),
                d.text_page_1.clone(),
                d.text_page_2.clone(),
                d.link_urls.clone(),
                None,
            ),
            None => (
                0,
                xmp_meta.title.clone(),
                if xmp_meta.authors.is_empty() {
                    None
                } else {
                    Some(xmp_meta.authors.join("; "))
                },
                None,
                None,
                String::new(),
                String::new(),
                Vec::new(),
                Some(
                    "Mesin PDFium tidak dapat memuat isi PDF atau berkas rusak; metadata diambil dari XMP/nama berkas."
                        .to_string(),
                ),
            ),
        };

    let text_pages_1_2 = sitasirs_id_norm::clean_pdf_hyphenation(&format!("{t1}\n{t2}"));
    let is_scanned = page_count > 0 && detect_scanned_from_text(&format!("{t1}{t2}"), page_count);

    // Kumpulkan DOI dari URI link halaman 1, metadata XMP, DAN teks halaman 1 (konteks HeaderOrTitle/BodyText),
    // BUKAN dari bagian daftar pustaka!
    let mut non_biblio_text = String::new();
    for line in text_pages_1_2.lines() {
        let l = line.trim().to_ascii_lowercase();
        if l.starts_with("references")
            || l.starts_with("daftar pustaka")
            || l.starts_with("bibliography")
            || l.starts_with("referensi")
        {
            break;
        }
        non_biblio_text.push_str(line);
        non_biblio_text.push('\n');
    }

    let mut link_dois = Vec::new();
    for u in &links {
        if let Some(d) = sitasirs_id_norm::normalize_doi(u) {
            if !link_dois.contains(&d) {
                link_dois.push(d);
            }
        }
    }
    for d in &xmp_meta.dois {
        if !link_dois.contains(d) {
            link_dois.push(d.clone());
        }
    }
    let text_cands = extract_doi_candidates(&non_biblio_text);
    let mut primary_doi: Option<String> = link_dois.first().cloned();
    if primary_doi.is_none() {
        primary_doi = text_cands
            .iter()
            .find(|c| c.context == DoiContext::HeaderOrTitle)
            .map(|c| c.doi.clone())
            .or_else(|| text_cands.first().map(|c| c.doi.clone()));
    }

    let layout_hints = infer_title_from_first_page(&text_pages_1_2, &link_dois);
    let patterns = extract_journal_patterns(&text_pages_1_2);

    let info_t = info_title
        .as_deref()
        .filter(|t| !is_junk_pdf_info_title(t))
        .map(clean_title_hint);

    let title_guess = layout_hints
        .candidate_title_lines
        .first()
        .map(|s| clean_title_hint(s))
        .or_else(|| {
            layout_hints
                .candidate_title_lines
                .get(1)
                .map(|s| clean_title_hint(s))
        });

    let candidate_title = if let Some(doi_cand) = &primary_doi {
        let _ = doi_cand;
        info_t.clone().unwrap_or_else(|| {
            title_guess
                .clone()
                .filter(|t| t.chars().count() >= 12)
                .unwrap_or_default()
        })
    } else {
        info_t.clone().unwrap_or_else(|| {
            title_guess
                .clone()
                .filter(|t| t.chars().count() >= 12)
                .unwrap_or_default()
        })
    };

    // Kandidat penulis: prioritas Info.Author (dipisah `;`/`,`), lalu blok penulis halaman 1.
    let mut candidate_authors: Vec<String> = Vec::new();
    if let Some(ia) = info_author.as_deref().filter(|s| !s.trim().is_empty()) {
        for piece in ia.split([';', '|', ',']) {
            let clean = clean_author_name(piece);
            if clean.cleaned.chars().count() >= 2 && !looks_like_non_name(&clean.cleaned) {
                candidate_authors.push(clean.cleaned);
            }
        }
    }
    if candidate_authors.is_empty() {
        // Gunakan fungsi `clean_extracted_author_candidates` dari `id-norm` untuk blok multi-baris penulis.
        let block = layout_hints.candidate_authors_block.as_str();
        for clean in sitasirs_id_norm::clean_extracted_author_candidates(block) {
            if clean.chars().count() >= 2 && !looks_like_non_name(&clean) {
                candidate_authors.push(clean);
            }
        }
    }
    candidate_authors.truncate(12);

    let issn_val = patterns
        .issn
        .clone()
        .or_else(|| {
            layout_hints
                .issn_candidates
                .iter()
                .find_map(|i| normalize_issn(i))
        })
        .or_else(|| extract_issns(&text_pages_1_2).into_iter().next());
    let eissn_val = patterns.eissn.clone();
    let isbn_val = layout_hints
        .isbn_candidates
        .first()
        .and_then(|s| normalize_isbn(s))
        .or_else(|| extract_isbns(&text_pages_1_2).into_iter().next());

    let volume_s = patterns.volume.clone().unwrap_or_default();
    let issue_s = patterns.issue.clone().unwrap_or_default();
    let pages_s = patterns.pages.clone().unwrap_or_default();
    let journal_hint = patterns
        .journal_name_hint
        .clone()
        .or(layout_hints.patterns.journal_name_hint.clone());
    let abstract_s = layout_hints.abstract_text.clone();

    let mut reference = Reference {
        item_type: sitasirs_core_model::ItemType::ArticleJournal,
        title: if candidate_title.trim().is_empty() {
            "Referensi dari PDF (judul belum terverifikasi)".to_string()
        } else {
            candidate_title.clone()
        },
        metadata_source: MetadataSource::PdfInternal,
        doi: primary_doi.clone().unwrap_or_default(),
        isbn: isbn_val.clone().unwrap_or_default(),
        issn: issn_val.clone().unwrap_or_default(),
        eissn: eissn_val.clone().unwrap_or_default(),
        volume: volume_s.clone(),
        issue: issue_s.clone(),
        pages: pages_s.clone(),
        abstract_text: abstract_s.clone(),
        ..Reference::default()
    };
    reference.authors = candidate_authors
        .iter()
        .map(|raw| {
            let cleaned = clean_author_name(raw);
            author_from_person_name(&cleaned.person, &cleaned.cleaned)
        })
        .collect();
    let _ = reference.journal_year_guess_text(&text_pages_1_2);

    Ok(PdfExtraction {
        sha256: sha,
        byte_len: bytes.len() as u64,
        page_count,
        is_scanned,
        info_title,
        info_author,
        info_subject,
        info_keywords,
        text_pages_1_2,
        text_page_1: t1,
        text_page_2: t2,
        link_urls: links,
        primary_doi,
        arxiv_id: None,
        isbn: isbn_val,
        candidate_title: reference.title.clone(),
        candidate_authors,
        candidate_journal: journal_hint,
        volume: patterns.volume,
        issue: patterns.issue,
        pages: patterns.pages,
        issn: issn_val,
        eissn: eissn_val,
        abstract_text: abstract_s,
        local_reference: reference,
        pdfium_error,
    })
}

fn author_from_person_name(p: &sitasirs_id_norm::PersonName, fallback: &str) -> Author {
    if p.is_single_name || p.literal_name.is_some() {
        let lit = p
            .literal_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(if p.family_name.is_empty() {
                fallback
            } else {
                &p.family_name
            });
        return Author::literal(lit);
    }
    Author::person(&p.family_name, &p.given_name)
}

fn looks_like_non_name(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.contains("abstract")
        || lower.contains("abstrak")
        || lower.contains("jurnal")
        || lower.contains("journal")
        || lower.contains("issn")
        || lower.contains("http")
        || lower.contains("doi")
        || lower.starts_with("vol ")
}

// Catatan kecil tanpa trait tambahan: fungsi pembantu tahun sederhana (aman, lokal).
trait PdfYearExt {
    fn journal_year_guess_text(&mut self, text: &str) -> bool;
}

impl PdfYearExt for Reference {
    fn journal_year_guess_text(&mut self, text: &str) -> bool {
        if self.year.is_some() {
            return false;
        }
        for tok in text.split(|c: char| !c.is_ascii_digit()) {
            if tok.len() == 4 {
                if let Ok(y) = tok.parse::<i32>() {
                    if (1990..=2100).contains(&y) {
                        self.year = Some(y);
                        return true;
                    }
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests;
