//! `id-norm` — normalisasi identifier akademik dan tata nama penulis Indonesia.
//!
//! Crate ini murni Rust (`std` saja, bebas I/O jaringan dan bebas dependensi eksternal)
//! sehingga deterministik, cepat, dan dapat dipakai oleh hampir seluruh crate lain.
//!
//! Aturan keselamatan utama:
//! - Fungsi pembersih gelar **hanya** boleh dipanggil pada string **nama penulis/penyunting**,
//!   tidak pernah pada judul artikel atau judul buku.
//! - Penulis satu kata seperti `Masroni` atau `Sukarno` dipertahankan sebagai nama literal
//!   (`is_single_name = true`) agar CSL-JSON dapat menulis `{"literal":"Masroni"}`.

#![deny(clippy::all)]

mod citekey;
mod identifiers;
mod names;
mod patterns;

pub use citekey::{
    bibtex_protect_case, deduplicate_citekeys, fold_ascii_lower, generate_citekey,
    to_sentence_case, to_title_case,
};
pub use identifiers::{
    DoiCandidate, DoiContext, extract_doi_candidates, extract_dois, extract_isbns, extract_issns,
    is_valid_doi, isbn10_to_isbn13, isbn13_to_isbn10, normalize_arxiv_id, normalize_doi,
    normalize_isbn, normalize_issn, normalize_pmid, validate_issn,
};
pub use names::{
    CleanedAuthor, PersonName, clean_author_name, display_person, parse_bibtex_author,
    parse_person, split_bibtex_authors, split_plain_authors, strip_degrees, swap_person_parts,
};
pub use patterns::{
    JournalPatterns, PdfLayoutHints, clean_extracted_author_candidates, clean_pdf_hyphenation,
    extract_journal_patterns, infer_title_from_first_page, strip_watermark_lines,
};

/// Mengukur kemiripan dua judul dalam rentang `[0.0, 1.0]` menggunakan `Jaro-Winkler` setelah normalisasi
/// huruf kecil dan spasi (dipakai untuk skor kepercayaan PDF dan deteksi duplikat cerdas).
pub fn title_similarity(a: &str, b: &str) -> f64 {
    let norm = |s: &str| -> String {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let na = norm(a);
    let nb = norm(b);
    if na.is_empty() || nb.is_empty() {
        return 0.0;
    }
    if na == nb {
        return 1.0;
    }
    strsim::jaro_winkler(&na, &nb)
}
