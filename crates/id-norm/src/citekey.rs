//! Generator citekey deterministik dan konverter kapitalisasi judul (Sentence Case / Title Case)
//! dengan perlindungan nama diri serta akronim khas Indonesia dan ilmiah.

use std::collections::HashSet;

/// Daftar kata umum yang dapat diabaikan saat mencari kata kunci pertama untuk citekey.
const CITEKEY_STOPWORDS: &[&str] = &[
    "a", "an", "the", "of", "in", "on", "for", "and", "to", "with", "at", "from", "by", "yang",
    "dan", "di", "ke", "dari", "pada", "untuk", "dengan", "tentang", "dalam", "sebagai",
];

/// Daftar akronim/nama diri yang harus selalu dipertahankan kapitalnya pada konversi judul.
const PROTECTED_ACRONYMS: &[&str] = &[
    "Indonesia",
    "Indonesian",
    "Indonesiaku",
    "Nusantara",
    "Jakarta",
    "Bireuen",
    "Aceh",
    "Banda",
    "Sumatra",
    "Sumatera",
    "Jawa",
    "Kalimantan",
    "Sulawesi",
    "Papua",
    "Bali",
    "Banjarmasin",
    "BANDA",
    "COVID-19",
    "COVID",
    "SARS-CoV-2",
    "AI",
    "ML",
    "DL",
    "NLP",
    "CNN",
    "RNN",
    "LSTM",
    "GPT",
    "LLM",
    "IoT",
    "ICT",
    "ICU",
    "CT",
    "MRI",
    "USG",
    "EKG",
    "HIV",
    "AIDS",
    "TB",
    "BPOM",
    "BPJS",
    "KTP",
    "SIM",
    "NPWP",
    "Kemenkes",
    "Kemendikbud",
    "BRIN",
    "UGM",
    "UI",
    "ITB",
    "IPB",
    "UNSYIAH",
    "USBYN",
    "ITS",
    "UKDW",
    "UIN",
    "SINTA",
    "OJS",
    "CSL",
    "DOI",
    "ISSN",
    "ISBN",
    "IEEE",
    "ACM",
    "WHO",
    "UNICEF",
    "UNESCO",
    "IMF",
    "WB",
    "GDP",
    "US",
    "UK",
    "EU",
    "UN",
    "SPSS",
    "SQL",
    "PLS-SEM",
    "SEM",
    "AMOS",
    "LISREL",
    "PLS",
    "CB-SEM",
    "R",
    "Python",
    "Rust",
    "CPU",
    "GPU",
    "RAM",
    "SSD",
    "USB",
    "Wi-Fi",
    "HTML",
    "PDF",
    "URL",
    "HTTP",
    "HTTPS",
    "JSON",
    "XML",
    "API",
    "CLI",
    "GUI",
    "UI",
    "UX",
    "OS",
    "PC",
    "BUMN",
    "UMKM",
    "UKM",
    "KPK",
    "MA",
    "MK",
    "UU",
    "KPU",
    "Bawaslu",
    "BMKG",
    "BPBD",
    "BNPB",
    "Puskesmas",
    "RSUD",
    "RSUP",
    "KPI",
    "OJK",
];

fn fold_char(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'ç' | 'Ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => 'i',
        'ñ' | 'Ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'Ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' => 'y',
        _ => c,
    }
}

/// Melipat string menjadi huruf kecil ASCII alfanumerik (dipakai untuk pembersihan citekey).
pub fn fold_ascii_lower(s: &str) -> String {
    s.chars()
        .map(fold_char)
        .flat_map(char::to_lowercase)
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

/// Membuat citekey dasar dari pola `{author}{year}{firstword}` (mis. `masroni2024manajemen`).
pub fn generate_citekey(
    template: &str,
    authors_family: &[String],
    year: Option<i32>,
    title: &str,
) -> String {
    let family_slug = authors_family
        .first()
        .map(|s| fold_ascii_lower(s))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "anon".to_string());
    let authors_slug = if authors_family.len() > 1 {
        format!("{family_slug}etal")
    } else {
        family_slug.clone()
    };
    let year_str = year.map_or_else(String::new, |y| y.to_string());
    let firstword = first_title_keyword(title).unwrap_or_default();
    let pattern = if template.trim().is_empty() {
        "{author}{year}{firstword}"
    } else {
        template
    };
    let rendered = pattern
        .replace("{author}", &family_slug)
        .replace("{authors}", &authors_slug)
        .replace("{year}", &year_str)
        .replace("{firstword}", &firstword)
        .replace("{shorttitle}", &firstword);
    let slug = fold_ascii_lower(&rendered);
    if slug.is_empty() {
        format!("ref{year_str}")
    } else {
        slug
    }
}

/// Kata pertama dari judul yang bukan kata sambung (`yang`, `dan`, `the`, dll.), diambil maksimal 12 karakter.
pub fn first_title_keyword(title: &str) -> Option<String> {
    let clean = strip_latex_commands_for_key(title);
    for word in clean.split_whitespace() {
        let slug = fold_ascii_lower(word);
        if slug.len() < 3 {
            continue;
        }
        if CITEKEY_STOPWORDS.contains(&slug.as_str()) {
            continue;
        }
        return Some(slug.chars().take(12).collect());
    }
    None
}

fn strip_latex_commands_for_key(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_command = false;
    for c in s.chars() {
        if c == '\\' {
            in_command = true;
            continue;
        }
        if in_command {
            if c.is_ascii_alphabetic() {
                continue;
            }
            in_command = false;
            if c == '{' || c == '}' {
                continue;
            }
        }
        if c != '{' && c != '}' {
            out.push(c);
        }
    }
    out
}

/// Menambahkan akhiran huruf `a`, `b`, ... (hingga `z`, `aa`, `ab`, ...) pada citekey yang bentrok.
pub fn deduplicate_citekeys(keys: &mut [String]) {
    let mut used: HashSet<String> = HashSet::with_capacity(keys.len());
    for key in keys.iter_mut() {
        if used.insert(key.clone()) {
            continue;
        }
        let base = key.clone();
        let mut index = 0_usize;
        loop {
            let candidate = format!("{}{}", base, alpha_suffix(index));
            if used.insert(candidate.clone()) {
                *key = candidate;
                break;
            }
            index += 1;
        }
    }
}

fn alpha_suffix(mut index: usize) -> String {
    let mut chars = Vec::new();
    loop {
        chars.push((b'a' + (index % 26) as u8) as char);
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    chars.iter().rev().collect()
}

fn protected_replacement(word: &str) -> Option<String> {
    let canonical_proper_nouns = [
        "Indonesia",
        "Indonesian",
        "Indonesiaku",
        "Nusantara",
        "Jakarta",
        "Bireuen",
        "Aceh",
        "Banda",
        "Sumatra",
        "Sumatera",
        "Jawa",
        "Kalimantan",
        "Sulawesi",
        "Papua",
        "Bali",
        "Kepulauan",
        "Puskesmas",
        "Kemenkes",
        "Kemendikbud",
        "BRIN",
        "Rust",
        "Python",
    ];
    for canonical in canonical_proper_nouns {
        if canonical.eq_ignore_ascii_case(word) {
            return Some(canonical.to_string());
        }
    }
    for canonical_acronym in PROTECTED_ACRONYMS {
        if canonical_acronym.eq_ignore_ascii_case(word) {
            let is_pure_acronym = canonical_acronym
                .chars()
                .filter(|c| c.is_alphabetic())
                .all(char::is_uppercase);
            if is_pure_acronym {
                return Some(canonical_acronym.to_uppercase());
            }
            return Some((*canonical_acronym).to_string());
        }
    }
    let has_lower = word.chars().any(char::is_lowercase);
    let has_mid_upper = word.chars().skip(1).any(char::is_uppercase);
    if has_lower && has_mid_upper {
        return Some(word.to_string());
    }
    None
}

fn is_protected_token(word: &str) -> bool {
    protected_replacement(word).is_some()
}

/// Mengubah teks judul menjadi **Sentence Case** sambil melindungi nama diri (`Indonesia`, `Bireuen`),
/// akronim (`AI`, `COVID-19`, `IEEE`, `SPSS`, `SQL`, `PLS-SEM`) dan teks di dalam kurawal pelindung LaTeX `{...}`.
pub fn to_sentence_case(input: &str) -> String {
    if input.trim().is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(input.len());
    let mut in_braces = 0_i32;
    let mut first_letter_done = false;
    let mut start_of_clause = true;
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0_usize;
    while i < chars.len() {
        if chars[i] == '{' {
            in_braces += 1;
            i += 1;
            continue;
        }
        if chars[i] == '}' {
            in_braces = (in_braces - 1).max(0);
            i += 1;
            continue;
        }
        if in_braces > 0 {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        if chars[i].is_alphabetic() {
            let word_start = i;
            while i < chars.len()
                && (chars[i].is_alphanumeric() || chars[i] == '-' || chars[i] == '\'')
            {
                i += 1;
            }
            let word: String = chars[word_start..i].iter().collect();
            if let Some(keep) = protected_replacement(&word) {
                out.push_str(&keep);
            } else {
                let mut w = word.to_lowercase();
                if start_of_clause && !first_letter_done {
                    let mut it = w.chars();
                    if let Some(first) = it.next() {
                        w = first.to_uppercase().collect::<String>() + it.as_str();
                    }
                }
                out.push_str(&w);
            }
            first_letter_done = true;
            start_of_clause = false;
        } else {
            let c = chars[i];
            if matches!(c, '.' | '?' | '!' | ':') {
                start_of_clause = true;
            }
            out.push(c);
            i += 1;
        }
    }
    out
}

const TITLE_CASE_MINOR_WORDS: &[&str] = &[
    "a", "an", "the", "and", "or", "but", "nor", "for", "so", "yet", "at", "by", "in", "of", "on",
    "to", "up", "as", "with", "from", "into", "onto", "upon", "via", "yang", "dan", "atau", "di",
    "ke", "dari", "pada", "untuk", "dengan", "dalam", "tentang", "bagi", "terhadap", "serta",
    "dari",
];

/// Mengubah teks judul menjadi **Title Case** (proteksi akronim/nama diri sama seperti `to_sentence_case`).
pub fn to_title_case(input: &str) -> String {
    let sentences = to_sentence_case(input);
    let words: Vec<&str> = sentences.split_whitespace().collect();
    // Catatan: bila judul sudah dalam bentuk huruf kapital semua (`ANALISIS...`), `to_sentence_case` menurunkannya dulu agar Title Case bersih.
    let total = words.len();
    let mut result = Vec::with_capacity(total);
    for (idx, word) in words.iter().enumerate() {
        // Pisahkan tanda baca di awal/akhir supaya `(` atau `”` tidak merusak kapitalisasi huruf pertama.
        let trimmed = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '{');
        let is_major = idx == 0
            || idx + 1 == total
            || !TITLE_CASE_MINOR_WORDS.contains(&trimmed.to_ascii_lowercase().as_str())
            || trimmed.contains('-');
        if is_protected_token(word) || word.contains('{') {
            result.push((*word).to_string());
        } else if is_major {
            result.push(capitalize_first_alpha(word));
        } else {
            result.push(word.to_lowercase());
        }
    }
    result.join(" ")
}

fn capitalize_first_alpha(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut done = false;
    for c in word.chars() {
        if !done && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            done = true;
        } else {
            out.push(c);
        }
    }
    out
}

/// Membungkus kata-kata sensitif huruf kapital dalam kurawal BibTeX agar tidak diturunkan oleh *BibTeX style*.
/// Contoh: `Manajemen Mutu di RS Indonesia` -> `Manajemen Mutu di {RS} {Indonesia}` (hanya saat diekspor BibTeX).
pub fn bibtex_protect_case(title: &str, protected_terms: &[&str]) -> String {
    let mut result = title.to_string();
    for term in protected_terms {
        let term_str = *term;
        let mut search_from = 0_usize;
        let mut out = String::new();
        while search_from <= result.len() {
            let Some(slice) = result.get(search_from..) else {
                break;
            };
            let lower_slice = slice.to_lowercase();
            let lower_term = term_str.to_lowercase();
            if lower_slice.len() != slice.len() {
                // Hindari mismatch byte-offset jika panjang lowercase Unicode berbeda.
                out.push_str(slice);
                search_from = result.len();
                break;
            }
            if let Some(rel) = lower_slice.find(&lower_term) {
                let abs = search_from + rel;
                let end = abs + term_str.len();
                if !result.is_char_boundary(abs) || !result.is_char_boundary(end) {
                    out.push_str(slice);
                    search_from = result.len();
                    break;
                }
                let before_ok = abs == 0 || !result.as_bytes()[abs - 1].is_ascii_alphanumeric();
                let after_ok =
                    end >= result.len() || !result.as_bytes()[end].is_ascii_alphanumeric();
                if before_ok && after_ok {
                    out.push_str(&result[search_from..abs]);
                    out.push('{');
                    out.push_str(&result[abs..end]);
                    out.push('}');
                    search_from = end;
                    continue;
                } else {
                    out.push_str(&result[search_from..abs + term_str.len()]);
                    search_from = abs + term_str.len();
                    continue;
                }
            }
            break;
        }
        if search_from < result.len() {
            out.push_str(&result[search_from..]);
        }
        result = out;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn citekey_generation_and_collision_suffixes() {
        let authors = vec!["Masroni".to_string(), "Siregar".to_string()];
        let k = generate_citekey(
            "{author}{year}{firstword}",
            &authors,
            Some(2024),
            "Manajemen Mutu Rumah Sakit di Indonesia",
        );
        assert_eq!(k, "masroni2024manajemen");

        let mut keys = vec![
            "masroni2024manajemen".to_string(),
            "masroni2024manajemen".to_string(),
            "masroni2024manajemen".to_string(),
        ];
        deduplicate_citekeys(&mut keys);
        assert_eq!(
            keys,
            vec![
                "masroni2024manajemen",
                "masroni2024manajemena",
                "masroni2024manajemenb"
            ]
        );
    }

    #[test]
    fn sentence_and_title_case_preserve_indonesia_and_acronyms() {
        let input = "Analisis PLS-SEM dengan SPSS dan AI terhadap COVID-19 di Indonesia";
        let s = to_sentence_case(input);
        assert_eq!(
            s, "Analisis PLS-SEM dengan SPSS dan AI terhadap COVID-19 di Indonesia",
            "got: {s}"
        );
        let s2 =
            to_sentence_case("MODEL analisis data menggunakan SPSS dan PLS-SEM untuk INDONESIA");
        assert!(s2.contains("SPSS"), "{s2}");
        assert!(s2.contains("PLS-SEM"), "{s2}");
        assert!(s2.starts_with("Model analisis data"), "{s2}");

        let t = to_title_case("studi kualitas layanan rumah sakit di bireuen, indonesia");
        assert!(t.starts_with("Studi Kualitas Layanan"), "{t}");
        assert!(t.contains("Indonesia"), "{t}");
        assert!(t.contains("di"), "{t}");

        let brace =
            to_sentence_case("The role of {Indonesia} and {COVID-19} in modern {AI} research");
        assert_eq!(
            brace, "The role of Indonesia and COVID-19 in modern AI research",
            "{brace}"
        );
    }
}
