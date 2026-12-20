//! Skor kepercayaan metadata PDF `0–100` (`🟢 Verified ≥ 85`, `🟡 NeedsReview 50–84`, `🔴 Unresolved < 50`)
//! dan deteksi `is_scanned`, persis `MASTER_PROMPT.md` §5.4 Stage 4 & §5.5 penamaan.

use sitasirs_core_model::{Reference, VerificationStatus};

/// Hasil penilaian skor kepercayaan sebuah pasangan (teks PDF vs kandidat metadata resmi).
#[derive(Debug, Clone, PartialEq)]
pub struct ConfidenceAssessment {
    pub score: u8,
    pub status: VerificationStatus,
    pub reason: String,
    pub title_similarity: f64,
    pub year_mismatch: bool,
    pub version_conflict_hint: bool,
}

fn word_set(s: &str) -> std::collections::BTreeSet<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|t| !t.is_empty())
        .collect()
}

/// Kemiripan berbasis irisan kata (Sørensen–Dice) agar judul bertopik berbeda tidak dianggap mirip
/// hanya karena berbagi huruf kecil yang sama pada algoritma karakter Jaro-Winkler.
fn title_token_similarity(a: &str, b: &str) -> f64 {
    let sa = word_set(a);
    let sb = word_set(b);
    if sa.is_empty() || sb.is_empty() {
        return 0.0;
    }
    let inter = sa.intersection(&sb).count() as f64;
    2.0 * inter / (sa.len() + sb.len()) as f64
}

/// Penilaian murni (tanpa jaringan / PDFium) agar deterministik dan diuji di semua OS.
pub fn score_pdf_metadata_match(
    extracted_title: &str,
    official_ref: &Reference,
    identifier_verified_match: bool,
    is_scanned: bool,
    from_title_search: bool,
) -> ConfidenceAssessment {
    if is_scanned {
        return ConfidenceAssessment {
            score: 12,
            status: VerificationStatus::Unresolved,
            reason: "PDF hasil pindai (scan): teks halaman 1–2 sangat sedikit/kosong. Masukkan DOI/judul manual atau lihat pratinjau halaman 1.".to_string(),
            title_similarity: 0.0,
            year_mismatch: false,
            version_conflict_hint: false,
        };
    }

    let pdf_year = extract_pdf_year(extracted_title);
    let sim = if extracted_title.trim().is_empty() {
        0.0
    } else {
        title_token_similarity(extracted_title, &official_ref.title)
    };
    let year_diff = match (pdf_year, official_ref.year) {
        (Some(a), Some(b)) => Some((a - b).abs()),
        _ => None,
    };
    let one_year_diff = year_diff == Some(1);
    let year_mismatch = year_diff.is_some_and(|d| d >= 2);

    if identifier_verified_match && sim >= 0.55 && !year_mismatch {
        if one_year_diff {
            // Early access (preprint online 2023) vs final issue (volume/jurnal 2024).
            return ConfidenceAssessment {
                score: 76,
                status: VerificationStatus::NeedsReview,
                reason: format!(
                    "DOI resmi cocok dengan PDF (judul mirip {:.0}%), tetapi tahun terbit berbeda 1 tahun (kemungkinan early access vs terbitan final jurnal). Periksa konfirmasi 1 klik.",
                    sim * 100.0
                ),
                title_similarity: sim,
                year_mismatch: false,
                version_conflict_hint: true,
            };
        }
        let score = 88_u8 + ((sim - 0.55) / 0.45 * 10.0).round() as u8;
        return ConfidenceAssessment {
            score: score.min(99),
            status: VerificationStatus::Verified,
            reason: format!(
                "Terverifikasi via identifier resmi (DOI/arXiv/PMID) dan judul selaras dengan teks halaman 1 PDF (kemiripan {:.0}%).",
                sim * 100.0
            ),
            title_similarity: sim,
            year_mismatch: false,
            version_conflict_hint: false,
        };
    }

    if identifier_verified_match && sim < 0.25 {
        // Bug klasik: DOI yang tertulis di footnote/daftar pustaka ternyata milik artikel lain!
        return ConfidenceAssessment {
            score: 32,
            status: VerificationStatus::Unresolved,
            reason: format!(
                "Peringatan: identifier yang ditemukan kemungkinan milik artikel lain — judul di metadata resmi tidak selaras dengan judul halaman 1 PDF (kemiripan {:.0}%).",
                sim * 100.0
            ),
            title_similarity: sim,
            year_mismatch,
            version_conflict_hint: false,
        };
    }

    // Metadata /Info internal PDF, DOI tanpa kecocokan teks kuat, atau hasil pencarian judul fuzzy.
    let base_sim = sim.clamp(0.0, 0.85) / 0.85;
    let mut score = (50.0 + base_sim * 34.0).round() as u8;
    if from_title_search && sim < 0.4 {
        score = 45;
    }
    let status = if score >= 50 {
        VerificationStatus::NeedsReview
    } else {
        VerificationStatus::Unresolved
    };
    let source_label = if from_title_search {
        "pencarian judul fuzzy"
    } else if identifier_verified_match {
        "identifier resmi dengan selisih kecil pada teks halaman 1"
    } else {
        "metadata internal PDF (/Info) atau teks halaman 1"
    };
    ConfidenceAssessment {
        score,
        status,
        reason: format!(
            "Metadata berasal dari {source_label} (kemiripan judul {:.0}%). Silakan konfirmasi sekali klik sebelum dianggap Verified.",
            sim * 100.0
        ),
        title_similarity: sim,
        year_mismatch,
        version_conflict_hint: false,
    }
}

/// Menyaring `/Info` title yang khas nama file dokumen Word (`"Microsoft Word - Final_REVISI3.docx"`)
/// sehingga tidak dipakai sebagai judul artikel resmi.
pub fn is_junk_pdf_info_title(raw: &str) -> bool {
    let t = raw.trim().to_ascii_lowercase();
    if t.is_empty() {
        return true;
    }
    t.contains("microsoft word")
        || t.contains(".docx")
        || t.contains(".doc")
        || t.contains("final_rev")
        || t.starts_with("untitled")
        || t == "dokumen"
        || t == "document"
}

/// Membersihkan judul kandidat dari karakter header yang tidak semestinya ada di awal string.
pub fn clean_title_hint(raw: &str) -> String {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(4)
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Mendeteksi apakah teks halaman awal nyaris kosong (ciri PDF hasil scan gambar).
/// Ambang: kurang dari 40 karakter alfanumerik pada halaman 1–2.
pub fn detect_scanned_from_text(first_pages_text: &str, page_count: u32) -> bool {
    if page_count == 0 {
        return false;
    }
    let count = first_pages_text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .count();
    count < 40
}

fn extract_pdf_year(text: &str) -> Option<i32> {
    for token in text.split(|c: char| !c.is_ascii_digit()) {
        if token.len() == 4 {
            if let Ok(y) = token.parse::<i32>() {
                if (1900..=2100).contains(&y) {
                    return Some(y);
                }
            }
        }
    }
    None
}
