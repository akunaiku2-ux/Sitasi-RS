//! Pola akademik khusus Indonesia/OJS/SINTA dan pembersihan teks halaman pertama PDF.

use std::collections::BTreeMap;

use crate::names::{clean_author_name, strip_degrees};

/// Hasil ekstraksi pola Vol/No/Halaman/ISSN pada header artikel jurnal Indonesia maupun internasional.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JournalPatterns {
    pub volume: Option<String>,
    pub issue: Option<String>,
    pub pages: Option<String>,
    pub page_start: Option<String>,
    pub page_end: Option<String>,
    pub issn: Option<String>,
    pub eissn: Option<String>,
    pub issn_any: Option<String>,
    pub journal_name_hint: Option<String>,
}

fn find_number_after(text: &str, labels: &[&str]) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    for label in labels {
        let mut from = 0_usize;
        while let Some(rel) = lower[from..].find(label) {
            let pos = from + rel;
            let before_ok = pos == 0 || !lower.as_bytes()[pos - 1].is_ascii_alphanumeric();
            let after_pos = pos + label.len();
            if before_ok {
                let tail = lower[after_pos..].trim_start_matches([' ', '\t', '.', ':']);
                let num: String = tail
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '–' || *c == '—')
                    .collect();
                let cleaned = num.trim_end_matches(['-', '–', '—']);
                if !cleaned.is_empty() {
                    return Some(cleaned.to_string());
                }
            }
            from = (pos + label.len()).min(lower.len());
            if from >= lower.len() {
                break;
            }
        }
    }
    None
}

fn find_page_range(text: &str) -> Option<(String, String, String)> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut i = 0_usize;
    while i < n {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < n && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let first_end = i;
            // Lanjutkan bila segera diikuti oleh tanda hubung jenis apapun (`-`, `–`, `—`).
            let rest = &text[i..];
            let dash_len = if rest.starts_with('-') {
                1
            } else if rest.starts_with('–') || rest.starts_with('—') {
                // `–` dan `—` adalah 3 byte UTF-8.
                3
            } else {
                0
            };
            if dash_len > 0 {
                let after_dash = i + dash_len;
                let next_non_space = text[after_dash..]
                    .bytes()
                    .take_while(u8::is_ascii_whitespace)
                    .count();
                let s2 = after_dash + next_non_space;
                let mut e2 = s2;
                while e2 < n && text.as_bytes()[e2].is_ascii_digit() {
                    e2 += 1;
                }
                if e2 > s2 {
                    // Pastikan bagian ini muncul di dekat label halaman atau Vol/No agar tidak menangkap rentang tahun halaman 1-2 judul.
                    let window_start = start.saturating_sub(35);
                    let before = text[window_start..start].to_lowercase();
                    let window_end = (e2 + 25).min(n);
                    let after = text[e2..window_end].to_lowercase();
                    let near_label = before.contains("hal")
                        || before.contains("pp")
                        || before.contains("p.")
                        || before.contains("page")
                        || before.contains("no.")
                        || after.starts_with(" hal")
                        || after.contains("jurnal")
                        || before.contains("vol");
                    if near_label || (first_end - start) >= 2 {
                        return Some((
                            text[start..first_end].to_string(),
                            text[s2..e2].to_string(),
                            format!("{}–{}", &text[start..first_end], &text[s2..e2]),
                        ));
                    }
                }
            }
            i = first_end.max(i);
        } else {
            i += 1;
        }
    }
    None
}

/// Mengekstrak `Vol. X`, `No. Y`, rentang halaman, serta ISSN/e-ISSN/p-ISSN dari potongan header jurnal.
pub fn extract_journal_patterns(text: &str) -> JournalPatterns {
    let head: String = text.chars().take(4_500).collect();
    let vol_raw = find_number_after(&head, &["vol.", "vol ", "jilid ", "volume "]);
    let issue_raw = find_number_after(&head, &["no.", "no ", "nomor "]);

    let mut issn = None;
    let mut eissn = None;
    let lower = head.to_ascii_lowercase();
    for (label, is_electronic) in [
        ("e-issn", true),
        ("p-issn", false),
        ("issn elektronik", true),
        ("issn tercetak", false),
        ("issn", false),
    ] {
        let mut from = 0_usize;
        while let Some(rel) = lower[from..].find(label) {
            let pos = from + rel;
            let after = pos + label.len();
            let slice_end = (after + 22).min(head.len());
            let candidate = &head[after..slice_end];
            if let Some(found) = candidate
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
                .find_map(|tok| crate::identifiers::normalize_issn(tok))
            {
                if is_electronic {
                    if eissn.is_none() {
                        eissn = Some(found.clone());
                    }
                } else if issn.is_none() {
                    issn = Some(found.clone());
                }
            }
            from = (after + 1).min(lower.len());
            if from >= lower.len() {
                break;
            }
        }
    }
    let all_issn = crate::identifiers::extract_issns(&head);
    let mut pages = None;
    let mut page_start = None;
    let mut page_end = None;
    if let Some((start, end, pretty)) = find_page_range(&head) {
        pages = Some(pretty);
        page_start = Some(start);
        page_end = Some(end);
    }

    JournalPatterns {
        volume: vol_raw,
        issue: issue_raw,
        pages,
        page_start,
        page_end,
        issn: issn.clone().or_else(|| all_issn.first().cloned()),
        eissn: eissn.clone().or_else(|| {
            all_issn
                .iter()
                .find(|i| Some(*i) != issn.as_ref() || all_issn.len() > 1)
                .cloned()
        }),
        issn_any: all_issn.first().cloned(),
        journal_name_hint: None,
    }
}

/// Menyambung kembali kata yang terputus tanda hubung di ujung baris PDF (`manaje-\nmen` -> `manajemen`).
pub fn clean_pdf_hyphenation(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0_usize;
    while i < chars.len() {
        let is_break =
            (chars[i] == '-' || chars[i] == '\u{00AD}') && chars.get(i + 1) == Some(&'\n');
        if is_break && i > 0 && chars[i - 1].is_alphabetic() {
            i += 2; // lewati `-` dan `\n`
            // Jangan membuang indentasi huruf kapital setelah pemisah baris, cukup sambung langsung.
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

const WATERMARK_PREFIXES: &[&str] = &[
    "downloaded from",
    "download from",
    "see discussions, stats",
    "researchgate",
    "citation for published version",
    "provided by",
    "copyright ©",
    "© 20",
    "© 19",
    "all rights reserved",
    "this article is licensed",
    "open access this article",
    "diunduh dari",
    "unduh di",
    "sinta",
    "garuda",
    "e-journal",
    "ejournal",
    "issn:",
    "p-issn:",
    "e-issn:",
    "jurnal ",
    "vol.",
    "vol ",
];

/// Membuang baris footer/header berulang atau watermark khas PDF akademik (`Downloaded from...`, dsb.)
/// agar tidak terbaca sebagai bagian nama penulis atau judul. Baris judul `Vol` tidak dibuang bila panjang.
pub fn strip_watermark_lines(text: &str, journal_candidate: Option<&str>) -> Vec<String> {
    let mut kept = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            kept.push(String::new());
            continue;
        }
        let lower = line.to_lowercase();
        let is_vol_only_short = lower.starts_with("vol") && line.len() < 45;
        let is_watermark =
            WATERMARK_PREFIXES.iter().any(|w| lower.starts_with(w)) && line.len() < 140;
        let is_pure_page_number = line.len() < 12
            && line
                .chars()
                .all(|c| c.is_ascii_digit() || c == '/' || c == '-');
        let is_journal_line = journal_candidate.is_some_and(|j| {
            let jt = j.trim().to_lowercase();
            !jt.is_empty() && jt.len() >= 8 && lower == jt
        });
        if is_watermark || is_pure_page_number || is_vol_only_short || is_journal_line {
            continue;
        }
        kept.push(line.to_string());
    }
    while kept.first().is_some_and(String::is_empty) {
        kept.remove(0);
    }
    while kept.last().is_some_and(String::is_empty) {
        kept.pop();
    }
    kept
}

/// Petunjuk tata letak halaman pertama PDF yang dipakai oleh *PDF pipeline* untuk skor kepercayaan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PdfLayoutHints {
    pub candidate_title_lines: Vec<String>,
    pub candidate_authors_block: String,
    pub abstract_text: String,
    pub keywords: Vec<String>,
    pub doi_from_header: Option<String>,
    pub doi_from_bibliography_only: Vec<String>,
    pub issn_candidates: Vec<String>,
    pub isbn_candidates: Vec<String>,
    pub patterns: JournalPatterns,
    pub affiliations_guessed: bool,
}

const SECTION_LABELS: &[&str] = &[
    "abstract",
    "abstrak",
    "keywords",
    "key words",
    "kata kunci",
    "kata kunci:",
    "keywords:",
    "introduction",
    "pendahuluan",
    "abstract:",
    "abstrak:",
    "abstract. ",
    "abstrak.",
    "received",
    "accepted",
];

fn is_section_header(line: &str) -> bool {
    let l = line.trim().to_ascii_lowercase();
    SECTION_LABELS.iter().any(|s| l.starts_with(s))
}

fn looks_like_affiliation_or_email(line: &str) -> bool {
    let lower = line.to_lowercase();
    lower.contains('@')
        || lower.contains("universitas")
        || lower.contains("university")
        || lower.contains("institut")
        || lower.contains("institute")
        || lower.contains("politeknik")
        || lower.contains("fakultas")
        || lower.contains("program studi")
        || lower.contains("departemen")
        || lower.contains("department")
        || lower.contains("kementerian")
        || lower.contains("lembaga")
        || lower.contains("stikes")
        || lower.contains("universidade")
        || lower.contains("hospital")
        || lower.contains("rumah sakit")
        || lower.contains("rsud")
        || lower.contains("brin")
        || lower.starts_with('1')
            && (lower.contains("staf") || lower.contains("jalan") || lower.contains("jl."))
        || lower.contains("indonesia") && line.len() > 40
}

/// Memisahkan judul kandidat (posisi atas halaman 1), blok penulis, dan abstrak dari teks halaman 1–2 PDF.
pub fn infer_title_from_first_page(text_pages_1_2: &str, links_doi: &[String]) -> PdfLayoutHints {
    let cleaned = clean_pdf_hyphenation(text_pages_1_2);
    let non_watermark = strip_watermark_lines(&cleaned, None);
    let lines: Vec<&str> = non_watermark
        .iter()
        .map(String::as_str)
        .filter(|l| !l.trim().is_empty())
        .collect();

    let mut hints = PdfLayoutHints {
        issn_candidates: crate::identifiers::extract_issns(&cleaned),
        isbn_candidates: crate::identifiers::extract_isbns(&cleaned),
        patterns: extract_journal_patterns(&cleaned),
        ..PdfLayoutHints::default()
    };

    // DOI: prioritaskan DOI non-daftar pustaka, kemudian tautan hyperlink PDF halaman 1–2.
    let doi_candidates = crate::identifiers::extract_doi_candidates(&cleaned);
    for c in &doi_candidates {
        if c.context == crate::identifiers::DoiContext::Bibliography {
            if !hints.doi_from_bibliography_only.contains(&c.doi) {
                hints.doi_from_bibliography_only.push(c.doi.clone());
            }
        } else if hints.doi_from_header.is_none() {
            hints.doi_from_header = Some(c.doi.clone());
        }
    }
    if hints.doi_from_header.is_none() {
        hints.doi_from_header = links_doi
            .iter()
            .filter_map(|u| crate::identifiers::normalize_doi(u))
            .next();
    }

    // Kumpulkan judul di awal sebelum blok penulis/abstrak (maksimal 4 baris berurutan yang masuk akal).
    let mut title_lines = Vec::new();
    let mut author_lines = Vec::new();
    let mut mode = "title";
    let mut author_line_count = 0_usize;
    for line in lines.iter().take(45) {
        let lower = line.to_ascii_lowercase();
        if mode == "title" {
            if lower.starts_with("abstract") || lower.starts_with("abstrak") {
                mode = "abstract";
                continue;
            }
            if looks_like_affiliation_or_email(line) && !title_lines.is_empty() {
                mode = "authors_done";
                continue;
            }
            // Baris nama penulis biasanya pendek, berisi beberapa nama dengan koma/dan, atau berakhiran gelar.
            let likely_author_line = (line.contains(',') && line.len() < 110)
                || lower.contains(" dan ") && line.len() < 130
                || [
                    "s.sos", "s.t.", "m.si", "m.kom", "ph.d", "phd", "prof.", "dr.", "s.pd", "s.si",
                ]
                .iter()
                .any(|g| lower.contains(g));
            if title_lines.len() >= 1 && likely_author_line {
                mode = "authors";
            } else {
                title_lines.push((*line).to_string());
                if title_lines.join(" ").len() > 260 || title_lines.len() >= 4 {
                    mode = "authors";
                }
                continue;
            }
        }
        if mode == "authors" {
            if lower.starts_with("abstract")
                || lower.starts_with("abstrak")
                || lower.starts_with("pendahuluan")
            {
                mode = "abstract";
                continue;
            }
            if author_line_count < 8 && !lower.contains("doi") {
                author_lines.push((*line).to_string());
                author_line_count += 1;
            }
        } else if mode == "abstract" {
            // Jangan memasukkan label abstrak itu sendiri ke teks abstrak.
        }
    }

    // Gabungkan judul dan juga abstrak dari indeks kata kunci Abstrak.
    hints.candidate_title_lines = title_lines;
    hints.candidate_authors_block = author_lines.join(" ");
    hints.affiliations_guessed = !author_lines.is_empty()
        && lines
            .iter()
            .take(25)
            .any(|l| looks_like_affiliation_or_email(l));

    if let Some(pos) = find_abstract_position(&non_watermark) {
        let joined = non_watermark.join("\n");
        let lower = joined.to_lowercase();
        let labels = ["abstract", "abstrak"];
        let mut best_start = None;
        let mut best_label_len = 0;
        for label in labels {
            if let Some(rel) = lower.find(label) {
                best_start = Some(rel);
                best_label_len = label.len();
                break;
            }
        }
        let _ = pos;
        if let Some(start) = best_start {
            let tail = joined[start + best_label_len..]
                .trim_start_matches(|c: char| c == ':' || c == '.' || c.is_whitespace());
            let mut abstract_lines = Vec::new();
            for ln in tail.lines() {
                let l = ln.trim();
                if l.is_empty() && abstract_lines.len() > 3 {
                    break;
                }
                if is_section_header(l)
                    && !l.to_ascii_lowercase().starts_with("abstract")
                    && !l.to_ascii_lowercase().starts_with("abstrak")
                {
                    // Berhenti pada bagian Keywords/Kata Kunci atau Pendahuluan.
                    break;
                }
                let low = l.to_lowercase();
                if low.starts_with("keyword") || low.starts_with("kata kunci") {
                    hints.keywords = extract_keyword_list(l);
                    break;
                }
                if !l.is_empty() {
                    abstract_lines.push(l.to_string());
                }
                if abstract_lines.join(" ").len() > 3_000 {
                    break;
                }
            }
            hints.abstract_text = abstract_lines.join(" ").trim().to_string();
        }
    }
    hints
}

fn find_abstract_position(lines: &[String]) -> Option<usize> {
    lines.iter().position(|l| {
        let t = l.trim().to_ascii_lowercase();
        t.starts_with("abstract") || t.starts_with("abstrak")
    })
}

fn extract_keyword_list(line: &str) -> Vec<String> {
    let cleaned = line
        .trim_start_matches(|c: char| c.is_alphabetic() && c != ' ' && !matches!(c, 'k' | 'K'))
        .trim_start_matches(|c: char| c == ':' || c == '—' || c == '-' || c.is_whitespace());
    cleaned
        .split(|c: char| c == ';' || c == ',')
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() < 60)
        .map(str::to_string)
        .collect()
}

/// Menyederhanakan daftar penulis mentah hasil teks PDF menjadi nama bersih bebas gelar.
pub fn clean_extracted_author_candidates(block: &str) -> Vec<String> {
    let mut seen = BTreeMap::new();
    for raw in crate::names::split_plain_authors(&block.replace(',', ";")) {
        // Hapus penanda afiliasi superscript/numerik di awal atau akhir (`1Budi`, `Budi 1,2`, `(a)`).
        let stripped: String = raw
            .trim_matches(|c: char| !c.is_alphabetic())
            .split_whitespace()
            .filter(|w| {
                !w.chars()
                    .all(|c| c.is_ascii_digit() || c == '*' || c == '#')
                    && !w.starts_with('(')
                    && !matches!(*w, "*" | "**")
            })
            .collect::<Vec<_>>()
            .join(" ");
        if stripped.len() >= 2 && !looks_like_affiliation_or_email(&stripped) {
            let (clean, _) = strip_degrees(&stripped);
            let cleaned_person = clean_author_name(&clean);
            let display = if cleaned_person.cleaned.is_empty() {
                clean
            } else {
                cleaned_person.cleaned
            };
            if display.split_whitespace().count() <= 8 {
                seen.entry(display.to_ascii_lowercase()).or_insert(display);
            }
        }
    }
    seen.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_ojs_and_sinta_patterns() {
        let text = "Jurnal Kesehatan Masyarakat Aceh\nVol. 12, No. 2, Mei 2024, hal. 101–115\ne-ISSN: 2654-3318; p-ISSN: 2085-1235\nhttps://doi.org/10.12345/jkma.v12i2.5678";
        let p = extract_journal_patterns(text);
        assert_eq!(p.volume.as_deref(), Some("12"), "volume={:?}", p.volume);
        assert_eq!(p.issue.as_deref(), Some("2"));
        assert_eq!(p.page_start.as_deref(), Some("101"));
        assert_eq!(p.page_end.as_deref(), Some("115"));
        assert!(p.eissn.is_some() || p.issn_any.is_some(), "{p:?}");
        let hints = infer_title_from_first_page(text, &[]);
        assert_eq!(
            hints.doi_from_header.as_deref(),
            Some("10.12345/jkma.v12i2.5678")
        );
    }

    #[test]
    fn hyphenation_and_watermarks_cleaned() {
        let t = "Manajemen\nrumah-\nsakit di Indonesia\nDownloaded from http://ojs.example.com\nJurnal X Vol. 1\n\nSistem Informasi\n";
        let cleaned = clean_pdf_hyphenation(t);
        assert!(cleaned.contains("rumahsakit di Indonesia"), "{cleaned}");
        let stripped = strip_watermark_lines(&cleaned, None);
        assert!(
            stripped.iter().all(|l| !l.contains("Downloaded from")),
            "{stripped:?}"
        );
        assert!(stripped.iter().any(|l| l == "Manajemen"), "{stripped:?}");
    }
}
