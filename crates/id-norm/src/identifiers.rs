//! Normalisasi dan ekstraksi DOI, ISBN, ISSN, PMID, dan arXiv ID.

/// Posisi konteks penemuan DOI pada teks halaman PDF — dipakai untuk mencegah pengambilan DOI kutipan orang lain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoiContext {
    /// Awal halaman pertama (header/judul) di luar bagian Daftar Pustaka (prioritas tertinggi).
    HeaderOrTitle,
    /// Bagian teks tubuh halaman 1–2 di luar blok daftar pustaka.
    BodyText,
    /// Muncul setelah judul bagian `References` / `Daftar Pustaka` / `Bibliography`.
    Bibliography,
}

/// Kandidat DOI beserta posisi byte dan konteks kemunculannya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoiCandidate {
    pub doi: String,
    pub byte_offset: usize,
    pub context: DoiContext,
}

fn is_ascii_boundary_byte(b: u8) -> bool {
    !b.is_ascii_alphanumeric()
}

fn strip_surrounding_wrappers(s: &str) -> &str {
    let mut t = s.trim();
    loop {
        let prev = t;
        for pair in [('<', '>'), ('"', '"'), ('\'', '\''), ('“', '”'), ('`', '`')] {
            let lead = pair.0.len_utf8();
            let trail = pair.1.len_utf8();
            if t.starts_with(pair.0) && t.ends_with(pair.1) && t.len() >= lead + trail {
                t = t[lead..t.len() - trail].trim();
            }
        }
        if t == prev {
            return t;
        }
    }
}

fn strip_doi_prefixes(s: &str) -> &str {
    let prefixes = [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "http://dx.doi.org/",
        "https://www.doi.org/",
        "http://www.doi.org/",
        "doi.org/",
        "dx.doi.org/",
        "doi:",
    ];
    let mut current = s;
    loop {
        let trimmed =
            current.trim_start_matches(|c: char| c.is_whitespace() || c == '<' || c == '"');
        current = trimmed;
        let mut matched = false;
        for prefix in prefixes {
            if current
                .get(..prefix.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
            {
                current = &current[prefix.len()..];
                matched = true;
                break;
            }
        }
        if !matched {
            return current.trim();
        }
    }
}

fn trim_doi_end(mut s: &str) -> &str {
    loop {
        let prev = s;
        s = s.trim_end_matches(|c: char| {
            matches!(
                c,
                '.' | ',' | ';' | ':' | '\'' | '"' | '’' | '“' | '”' | '>' | '\u{0}'
            )
        });
        for (open, close) in [('(', ')'), ('[', ']'), ('{', '}')] {
            if s.ends_with(close)
                && s.chars().filter(|&c| c == close).count()
                    > s.chars().filter(|&c| c == open).count()
            {
                s = &s[..s.len() - close.len_utf8()];
            }
        }
        if s == prev {
            return s;
        }
    }
}

/// Memeriksa apakah sebuah string adalah DOI dengan sintaks sah (`10.` + 4..=9 digit + `/` + suffix).
pub fn is_valid_doi(candidate: &str) -> bool {
    let s = candidate.trim();
    if s.len() < 10 || s.chars().any(char::is_whitespace) {
        return false;
    }
    let Some(rest) = s.strip_prefix("10.") else {
        return false;
    };
    let Some(slash) = rest.find('/') else {
        return false;
    };
    let registrant = &rest[..slash];
    let suffix = &rest[slash + 1..];
    (4..=9).contains(&registrant.len())
        && registrant.bytes().all(|b| b.is_ascii_digit())
        && !suffix.is_empty()
        && suffix.chars().all(|c| !c.is_control())
}

fn doi_char_allowed(b: u8) -> bool {
    b.is_ascii_graphic() && !matches!(b, b'<' | b'>' | b'"')
}

/// Menormalkan input pengguna (`https://doi.org/...`, `doi:...`, atau DOI bersih) menjadi DOI lowercase kanonis.
pub fn normalize_doi(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let cleaned = strip_surrounding_wrappers(trimmed);
    let cleaned = strip_doi_prefixes(cleaned);
    let cleaned = strip_surrounding_wrappers(cleaned);
    if !cleaned.chars().any(char::is_whitespace) {
        let direct = trim_doi_end(cleaned).to_ascii_lowercase();
        if is_valid_doi(&direct) {
            return Some(direct);
        }
    }
    // Bila input adalah potongan kalimat/URL panjang, gunakan pemindai konteks (pilih DOI non-bibliografi bila ada).
    let candidates = extract_doi_candidates(raw);
    if let Some(non_bib) = candidates
        .iter()
        .find(|c| c.context != DoiContext::Bibliography)
    {
        return Some(non_bib.doi.clone());
    }
    candidates.into_iter().next().map(|c| c.doi)
}

fn looks_like_doi_start(bytes: &[u8], i: usize) -> bool {
    if bytes.get(i) != Some(&b'1')
        || bytes.get(i + 1) != Some(&b'0')
        || bytes.get(i + 2) != Some(&b'.')
    {
        return false;
    }
    if i > 0 && !is_ascii_boundary_byte(bytes[i - 1]) {
        return false;
    }
    let mut j = i + 3;
    while j < bytes.len() && bytes[j].is_ascii_digit() {
        j += 1;
    }
    let n_digits = j - (i + 3);
    (4..=9).contains(&n_digits) && bytes.get(j) == Some(&b'/')
}

fn classify_offset_context(text: &str, offset: usize) -> DoiContext {
    let lower = text.to_ascii_lowercase();
    let markers = [
        "\ndaftar pustaka",
        "\nreferences",
        "\nreferensi",
        "\nbibliografi",
        "\nbibliography",
        "daftar pustaka\n",
        "references\n",
    ];
    let mut last_marker: Option<usize> = None;
    for m in markers {
        if let Some(pos) = lower.rfind(m)
            && pos < offset
        {
            last_marker = Some(last_marker.map_or(pos, |prev| prev.max(pos)));
        }
    }
    if last_marker.is_some() {
        return DoiContext::Bibliography;
    }
    if offset < 1_800 {
        DoiContext::HeaderOrTitle
    } else {
        DoiContext::BodyText
    }
}

/// Menemukan semua DOI unik dalam teks (urutan kemunculan pertama dipertahankan).
pub fn extract_dois(text: &str) -> Vec<String> {
    extract_doi_candidates(text)
        .into_iter()
        .map(|c| c.doi)
        .collect()
}

/// Menemukan semua kandidat DOI lengkap dengan posisi byte dan klasifikasi konteks.
pub fn extract_doi_candidates(text: &str) -> Vec<DoiCandidate> {
    let bytes = text.as_bytes();
    let mut out: Vec<DoiCandidate> = Vec::new();
    let mut i = 0_usize;
    while i < bytes.len() {
        if looks_like_doi_start(bytes, i) {
            let start = i;
            let mut j = i + 3;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            // Tambahan titik yang mungkin ada di registrant prefix (contoh 10.1000.1234/abc).
            while j < bytes.len() && bytes[j] == b'.' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
            }
            if bytes.get(j) == Some(&b'/') {
                let mut end = j + 1;
                while end < bytes.len() && doi_char_allowed(bytes[end]) {
                    end += 1;
                }
                // Untuk UTF-8 non-ASCII yang mungkin sah, biarkan di dalam suffix sampai whitespace.
                while end < bytes.len() && bytes[end] >= 0x80 {
                    end += 1;
                    while end < bytes.len()
                        && !bytes[end].is_ascii_whitespace()
                        && doi_char_allowed(bytes[end])
                    {
                        end += 1;
                    }
                    if end < bytes.len() && bytes[end] < 0x80 && !bytes[end].is_ascii_whitespace() {
                        break;
                    }
                }
                let raw_slice = &text[start..end];
                let clean = trim_doi_end(raw_slice).to_ascii_lowercase();
                if is_valid_doi(&clean) {
                    let context = classify_offset_context(text, start);
                    if !out.iter().any(|c: &DoiCandidate| c.doi == clean) {
                        out.push(DoiCandidate {
                            doi: clean,
                            byte_offset: start,
                            context,
                        });
                    }
                }
                i = end.max(start + 3);
                continue;
            }
        }
        i += 1;
    }
    out
}

fn isbn_checksum_ok(digits: &[u8]) -> bool {
    match digits.len() {
        10 => {
            let mut sum = 0_u32;
            for (idx, &b) in digits.iter().enumerate() {
                let val = if idx == 9 && b == b'X' {
                    10
                } else {
                    u32::from(b - b'0')
                };
                sum += (10 - idx as u32) * val;
            }
            sum.is_multiple_of(11)
        }
        13 => {
            if digits[0] != b'9' || !(digits[1] == b'7' || digits[1] == b'8') {
                return false;
            }
            let mut sum = 0_u32;
            for (idx, &b) in digits[..12].iter().enumerate() {
                let weight = if idx.is_multiple_of(2) { 1 } else { 3 };
                sum += weight * u32::from(b - b'0');
            }
            let check = (10 - (sum % 10)) % 10;
            digits[12] == b'0' + check as u8
        }
        _ => false,
    }
}

/// Menormalkan ISBN-10 atau ISBN-13 menjadi string digit bersih dan memvalidasi checksumnya.
pub fn normalize_isbn(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    for prefix in [
        "ISBN-13:", "ISBN-10:", "isbn-13:", "isbn-10:", "ISBN:", "isbn:",
    ] {
        if s.get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        {
            s = s[prefix.len()..].trim();
        }
    }
    let compact: String = s
        .chars()
        .filter(|c| !matches!(c, '-' | '–' | '—' | ' ' | '\t' | '.'))
        .collect::<String>()
        .to_ascii_uppercase();
    let bytes = compact.as_bytes();
    if bytes.len() != 10 && bytes.len() != 13 {
        return None;
    }
    if !bytes[..bytes.len() - 1].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let last = bytes[bytes.len() - 1];
    if !last.is_ascii_digit() && last != b'X' {
        return None;
    }
    if isbn_checksum_ok(bytes) {
        Some(compact)
    } else {
        None
    }
}

/// Mencari semua ISBN valid yang muncul di teks bebas.
pub fn extract_isbns(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut i = 0;
    while i < n {
        if bytes[i].is_ascii_digit() {
            let start = i;
            let mut j = i;
            let mut digits_count = 0;
            while j < n {
                if bytes[j].is_ascii_digit() {
                    digits_count += 1;
                    j += 1;
                } else if bytes[j] == b'X' || bytes[j] == b'x' {
                    // Hanya terima 'X' bila berada di posisi ke-10 sebuah ISBN-10 (sisa non-digit hanya pemisah kecil).
                    if digits_count == 9 {
                        j += 1;
                        break;
                    } else {
                        break;
                    }
                } else if matches!(bytes[j], b'-' | b' ' | b'\t') {
                    // Lanjutkan melewati pemisah hanya bila belum melewati 30 karakter total.
                    j += 1;
                    if j - start > 28 {
                        break;
                    }
                } else {
                    break;
                }
            }
            // Mundur dari trailing spasi/`-` yang ikut tersapu.
            while j > start
                && (bytes[j - 1] == b' ' || bytes[j - 1] == b'-' || bytes[j - 1] == b'\t')
            {
                j -= 1;
            }
            let slice = &text[start..j];
            // Hanya uji substring yang seluruh pemisahnya wajar dan berawalan 97 / 979 / 978 atau panjang 10 digit.
            let compact_digits: String = slice.chars().filter(char::is_ascii_digit).collect();
            if (compact_digits.len() == 10 || compact_digits.len() == 13)
                && let Some(isbn) = normalize_isbn(slice)
                && !found.contains(&isbn)
            {
                found.push(isbn);
            }
            i = j.max(start + 1);
        } else {
            i += 1;
        }
    }
    found
}

/// Mengubah ISBN-10 valid menjadi ISBN-13 (`978` + 9 digit awal + check digit baru).
pub fn isbn10_to_isbn13(isbn10: &str) -> Option<String> {
    let n = normalize_isbn(isbn10)?;
    if n.len() != 10 {
        return None;
    }
    let core = format!("978{}", &n[..9]);
    let mut sum = 0_u32;
    for (idx, b) in core.bytes().enumerate() {
        sum += (if idx.is_multiple_of(2) { 1 } else { 3 }) * u32::from(b - b'0');
    }
    let check = (10 - (sum % 10)) % 10;
    Some(format!("{core}{check}"))
}

/// Mengubah ISBN-13 berawalan `978` menjadi ISBN-10 (`None` bila prefix `979`).
pub fn isbn13_to_isbn10(isbn13: &str) -> Option<String> {
    let n = normalize_isbn(isbn13)?;
    if n.len() != 13 || !n.starts_with("978") {
        return None;
    }
    let prefix9 = &n[3..12];
    let mut sum = 0_u32;
    for (idx, b) in prefix9.bytes().enumerate() {
        sum += (10 - idx as u32) * u32::from(b - b'0');
    }
    let check = (11 - (sum % 11)) % 11;
    let last_char = if check == 10 {
        'X'
    } else {
        char::from(b'0' + check as u8)
    };
    Some(format!("{prefix9}{last_char}"))
}

/// Memvalidasi kebenaran checksum sebuah ISSN.
pub fn validate_issn(normalized_or_raw: &str) -> bool {
    normalize_issn(normalized_or_raw).is_some()
}

/// Menormalkan ISSN menjadi bentuk kanonis `XXXX-XXXX` (check digit mod-11 diverifikasi).
pub fn normalize_issn(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    for label in ["e-ISSN:", "p-ISSN:", "ISSN:", "E-ISSN:", "P-ISSN:"] {
        if s.get(..label.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(label))
        {
            s = s[label.len()..].trim();
        }
    }
    let compact: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, 'x' | 'X'))
        .collect::<String>()
        .to_ascii_uppercase();
    if compact.len() != 8 || !compact[..7].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let bytes = compact.as_bytes();
    let mut sum = 0_u32;
    for (idx, &b) in bytes[..7].iter().enumerate() {
        sum += (8 - idx as u32) * u32::from(b - b'0');
    }
    let rem = sum % 11;
    let check_val = if rem == 0 { 0 } else { 11 - rem };
    let ok = if check_val == 10 {
        bytes[7] == b'X'
    } else {
        bytes[7] == b'0' + check_val as u8
    };
    if ok {
        Some(format!("{}-{}", &compact[..4], &compact[4..]))
    } else {
        None
    }
}

/// Mencari semua ISSN valid berpola `XXXX-XXXX` di teks bebas.
pub fn extract_issns(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 9 <= bytes.len() {
        let pattern_ok = bytes[i..i + 4].iter().all(u8::is_ascii_digit)
            && bytes[i + 4] == b'-'
            && bytes[i + 5..i + 8].iter().all(u8::is_ascii_digit)
            && (bytes[i + 8].is_ascii_digit() || bytes[i + 8] == b'X' || bytes[i + 8] == b'x')
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric())
            && (i + 9 == bytes.len() || !bytes[i + 9].is_ascii_alphanumeric());
        if pattern_ok {
            if let Some(issn) = normalize_issn(&text[i..i + 9])
                && !out.contains(&issn)
            {
                out.push(issn);
            }
            i += 9;
        } else {
            i += 1;
        }
    }
    out
}

/// Menormalkan PMID dari input `PMID: 12345678` atau URL PubMed menjadi angka murni.
pub fn normalize_pmid(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    for prefix in [
        "PMID:",
        "https://pubmed.ncbi.nlm.nih.gov/",
        "http://pubmed.ncbi.nlm.nih.gov/",
        "pubmed.ncbi.nlm.nih.gov/",
    ] {
        if s.get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        {
            s = s[prefix.len()..].trim();
        }
    }
    let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
    if (1..=10).contains(&digits.len()) {
        Some(digits)
    } else {
        None
    }
}

/// Menormalkan arXiv ID format baru (`YYMM.NNNNN`) maupun lama (`cs.LG/YYMMNNN`) tanpa suffix versi.
pub fn normalize_arxiv_id(raw: &str) -> Option<String> {
    let mut s = raw.trim().trim_matches(|c| c == '<' || c == '>');
    for prefix in [
        "https://arxiv.org/abs/",
        "http://arxiv.org/abs/",
        "https://arxiv.org/pdf/",
        "http://arxiv.org/pdf/",
        "arxiv.org/abs/",
        "arXiv:",
        "arxiv:",
    ] {
        if s.get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        {
            s = s[prefix.len()..].trim();
        }
    }
    if let Some(stripped) = s.strip_suffix(".pdf") {
        s = stripped;
    }
    s = s.trim_end_matches(['.', ',', ';', ')', ']']);
    let base = if let Some(vpos) = s.rfind('v') {
        let tail = &s[vpos + 1..];
        if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) && vpos >= 4 {
            &s[..vpos]
        } else {
            s
        }
    } else {
        s
    };
    if let Some((prefix, num)) = base.split_once('.') {
        if prefix.len() == 4
            && prefix.bytes().all(|b| b.is_ascii_digit())
            && (num.len() == 4 || num.len() == 5)
            && num.bytes().all(|b| b.is_ascii_digit())
        {
            return Some(base.to_ascii_lowercase());
        }
        // Format lama dengan subkategori huruf, contoh `math.GT/0309136` memiliki titik di kategori, bukan pemisah tahun.
        if base.contains('/') {
            let (category, id) = base.split_once('/')?;
            if id.len() == 7
                && id.bytes().all(|b| b.is_ascii_digit())
                && category.len() >= 2
                && category
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
            {
                return Some(format!("{}/{}", category.to_ascii_lowercase(), id));
            }
        }
        return None;
    }
    if let Some((category, id)) = base.split_once('/') {
        if id.len() == 7
            && id.bytes().all(|b| b.is_ascii_digit())
            && category.len() >= 2
            && category
                .chars()
                .all(|c| c.is_ascii_alphabetic() || c == '-')
        {
            return Some(format!("{}/{}", category.to_ascii_lowercase(), id));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doi_normalization_handles_urls_prefixes_case_and_punctuation() {
        assert_eq!(
            normalize_doi(" https://doi.org/10.1109/CVPR.2019.00148. ").as_deref(),
            Some("10.1109/cvpr.2019.00148")
        );
        assert_eq!(
            normalize_doi("doi:10.1016/j.jksuci.2024.01.002;").as_deref(),
            Some("10.1016/j.jksuci.2024.01.002")
        );
        assert_eq!(
            normalize_doi("<http://dx.doi.org/10.48550/arXiv.1706.03762>").as_deref(),
            Some("10.48550/arxiv.1706.03762")
        );
        assert_eq!(
            normalize_doi("10.1000/j.doi(3)").as_deref(),
            Some("10.1000/j.doi(3)")
        );
        assert_eq!(normalize_doi("bukan doi"), None);
        assert_eq!(
            normalize_doi("10.12/short"),
            None,
            "registrant minimal 4 digit"
        );
        assert_eq!(
            normalize_doi("Silakan lihat https://doi.org/10.1234/abcd.efgh, terima kasih.")
                .as_deref(),
            Some("10.1234/abcd.efgh")
        );
    }

    #[test]
    fn extract_dois_separates_body_from_bibliography_dois() {
        let text = "Judul Artikel Menarik\nDOI: https://doi.org/10.1234/ARTIKELUTAMA\nPenulis Pertama\n\nDaftar Pustaka\n1. Orang Lain (2020) Artikel Lain doi:10.9999/doi-kutipan.";
        let cands = extract_doi_candidates(text);
        assert_eq!(cands.len(), 2);
        assert_eq!(cands[0].doi, "10.1234/artikelutama");
        assert_eq!(cands[0].context, DoiContext::HeaderOrTitle);
        assert_eq!(cands[1].doi, "10.9999/doi-kutipan");
        assert_eq!(cands[1].context, DoiContext::Bibliography);
    }

    #[test]
    fn isbn_validation_and_conversion_are_exact() {
        assert_eq!(
            normalize_isbn("978-602-1234-56-7"),
            normalize_isbn("9786021234567")
        );
        assert_eq!(
            normalize_isbn("978-0-13-468599-1"),
            Some("9780134685991".to_string())
        );
        assert_eq!(
            normalize_isbn("978-0-13-468599-2"),
            None,
            "checksum salah harus ditolak"
        );
        assert_eq!(
            isbn10_to_isbn13("0-13-468599-7"),
            Some("9780134685991".to_string())
        );
        assert_eq!(
            isbn13_to_isbn10("9780134685991"),
            Some("0134685997".to_string())
        );
        assert_eq!(
            normalize_isbn("0-8044-2957-X"),
            Some("080442957X".to_string())
        );
        let found = extract_isbns("Terbitan buku ISBN: 978-0-13-468599-1 dan juga 9780134685991.");
        assert_eq!(found, vec!["9780134685991".to_string()]);
    }

    #[test]
    fn issn_validation_and_extraction() {
        assert_eq!(normalize_issn("0028-0836"), Some("0028-0836".to_string()));
        assert_eq!(normalize_issn("1234-561X"), Some("1234-561X".to_string()));
        assert_eq!(normalize_issn("1234-5610"), None);
        let issns = extract_issns("Jurnal Uji (p-ISSN 2085-1235; e-ISSN 2502-9878) Vol. 12 No. 3");
        assert_eq!(
            issns,
            vec!["2085-1235".to_string(), "2502-9878".to_string()]
        );
    }

    #[test]
    fn pmid_and_arxiv_normalization() {
        assert_eq!(
            normalize_pmid("PMID: 34567890").as_deref(),
            Some("34567890")
        );
        assert_eq!(
            normalize_pmid("https://pubmed.ncbi.nlm.nih.gov/12345678/").as_deref(),
            Some("12345678")
        );
        assert_eq!(
            normalize_arxiv_id("arXiv:1706.03762v7").as_deref(),
            Some("1706.03762")
        );
        assert_eq!(
            normalize_arxiv_id("https://arxiv.org/abs/2301.00019.pdf").as_deref(),
            Some("2301.00019")
        );
        assert_eq!(
            normalize_arxiv_id("cs/9901001").as_deref(),
            Some("cs/9901001")
        );
        assert_eq!(
            normalize_arxiv_id("cs.LG/0309136v2").as_deref(),
            Some("cs.lg/0309136")
        );
        assert_eq!(normalize_arxiv_id("bukan arxiv"), None);
        assert_eq!(
            normalize_doi("“https://doi.org/10.1234/curly.2026”").as_deref(),
            Some("10.1234/curly.2026")
        );
        assert_eq!(
            normalize_doi("“10.1234/wrapped.2026”").as_deref(),
            Some("10.1234/wrapped.2026")
        );
    }
}
