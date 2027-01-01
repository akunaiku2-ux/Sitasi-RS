//! Penamaan file PDF rapi sesuai template dan keamanan Windows `MAX_PATH` 260 karakter (`MASTER_PROMPT.md` §5.5).

use std::path::{Path, PathBuf};

use sitasirs_core_model::Reference;
use unicode_normalization::UnicodeNormalization;

const WINDOWS_ILLEGAL: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// Menghapus tanda diakritik Latin menjadi ASCII yang bersih sambil mempertahankan huruf/angka lain.
fn fold_ascii_words(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.nfkd() {
        if ch.is_ascii() {
            if ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '_' {
                out.push(ch);
            } else {
                out.push(' ');
            }
        }
        // Tanda kombinasi hasil dekomposisi NFKD (non-ASCII accent) dilewati agar tidak memisah kata.
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pascal_join(words: &[&str]) -> String {
    words
        .iter()
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => {
                    let up: String = first.to_uppercase().collect();
                    format!("{up}{}", chars.as_str())
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join("")
}

/// Menghapus karakter terlarang Windows, karakter kontrol, spasi/titik di ujung, dan menangani
/// nama perangkat terlarang (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`).
pub fn sanitize_windows_stem(raw: &str) -> String {
    let filtered: String = raw
        .chars()
        .filter(|c| !WINDOWS_ILLEGAL.contains(c) && !c.is_control() && (*c as u32) >= 0x20)
        .collect();
    let cleaned = filtered
        .trim_matches(|c: char| c == ' ' || c == '.' || c == '\t')
        .to_string();
    let compact = cleaned.split_whitespace().collect::<Vec<_>>().join("_");
    // Hilangkan titik tersisa yang dianggap karakter aneh Windows saat dinamai ulang.
    let compact = compact.replace('.', "");
    let is_reserved = {
        let upper = compact.to_ascii_uppercase();
        matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (upper.len() == 4
                && (upper.starts_with("COM") || upper.starts_with("LPT"))
                && matches!(upper.as_bytes()[3], b'1'..=b'9'))
    };
    if compact.is_empty() {
        "referensi".to_string()
    } else if is_reserved {
        format!("_{compact}")
    } else {
        compact
    }
}

/// Membentuk stem nama file (tanpa `.pdf`) dari template `{year}_{first_author}_{short_title}`.
/// Token didukung: `{year}`, `{first_author}`, `{authors_short}`, `{title}`, `{short_title}`,
/// `{journal}`, `{citekey}`, `{doi_suffix}`.
pub fn build_pdf_stem_from_template(template: &str, r: &Reference) -> String {
    let year_str = r.year.map(|y| y.to_string()).unwrap_or_default();
    let first_family = r
        .authors_only()
        .first()
        .map(|a| a.display_family())
        .unwrap_or_default();
    let first_clean = fold_ascii_words(&first_family).replace(' ', "");

    let auths: Vec<String> = r
        .authors_only()
        .iter()
        .map(|a| fold_ascii_words(&a.display_family()).replace(' ', ""))
        .filter(|s| !s.is_empty())
        .take(3)
        .collect();
    let authors_short = match auths.len() {
        0 => String::new(),
        1 => auths[0].clone(),
        _ => format!("{}_etal", auths[0]),
    };

    let owned_words: Vec<String> = fold_ascii_words(&r.title)
        .split_whitespace()
        .map(str::to_string)
        .collect();

    let short_words: Vec<&str> = owned_words.iter().take(5).map(String::as_str).collect();
    let short_title = pascal_join(&short_words);
    let full_title_joined = owned_words.join("_");

    let journal_clean = fold_ascii_words(&r.container_title).replace(' ', "_");
    let citekey_clean = sanitize_windows_stem(&r.citekey);
    let doi_suffix = r
        .doi
        .trim()
        .rsplit('/')
        .next()
        .map(fold_ascii_words)
        .unwrap_or_default()
        .replace(' ', "");

    let mut rendered = template.trim().to_string();
    if rendered.is_empty() {
        rendered = "{year}_{first_author}_{short_title}".to_string();
    }
    for (token, val) in [
        ("{year}", year_str.as_str()),
        ("{first_author}", first_clean.as_str()),
        ("{authors_short}", authors_short.as_str()),
        ("{title}", full_title_joined.as_str()),
        ("{short_title}", short_title.as_str()),
        ("{journal}", journal_clean.as_str()),
        ("{citekey}", citekey_clean.as_str()),
        ("{doi_suffix}", doi_suffix.as_str()),
    ] {
        rendered = rendered.replace(token, val);
    }
    sanitize_windows_stem(&rendered)
}

/// Memotong stem (secara batas karakter Unicode yang aman) agar panjang total path di bawah `max_path`
/// (default `260` karakter). Sisakan ruang untuk `_2` agar bentrok nama tetap muat.
pub fn truncate_stem_for_max_path(
    stem: &str,
    dir: &Path,
    max_path: usize,
    reserve_for_suffix: usize,
) -> String {
    // Batas `MAX_PATH` Windows dihitung dalam unit UTF-16, bukan skalar Unicode: karakter di
    // luar BMP (mis. aksara Jawa kuno/emoji) memakan 2 unit (audit `A-P2-10`).
    let dir_units: usize = dir.to_string_lossy().encode_utf16().count();
    // Separators (1) + ".pdf" (4) + suffix cadangan.
    let budget = max_path
        .saturating_sub(dir_units)
        .saturating_sub(1 + 4 + reserve_for_suffix)
        .min(220);
    let count = stem.encode_utf16().count();
    if count <= budget {
        let trimmed = stem.trim_end_matches([' ', '.', '_']).to_string();
        return if trimmed.is_empty() {
            "referensi".to_string()
        } else {
            trimmed
        };
    }
    // Potong per karakter sampai unit UTF-16 muat dalam anggaran.
    let mut sisa = budget;
    let mut taken = String::new();
    for ch in stem.chars() {
        let lebar = ch.len_utf16();
        if lebar > sisa {
            break;
        }
        sisa -= lebar;
        taken.push(ch);
    }
    // Pangkas pada batas underscore terdekat bila masih tersisa >= 8 karakter agar kata tidak setengah.
    if let Some(idx) = taken.rfind('_') {
        if idx >= 8 {
            taken.truncate(idx);
        }
    }
    let cleaned = taken.trim_end_matches([' ', '.', '_']).to_string();
    if cleaned.is_empty() {
        // Jangan pernah mengembalikan nama kosong: ambil potongan pertama tanpa pemangkasan.
        let mut sisa2 = budget;
        let mut fallback = String::new();
        for ch in stem.chars() {
            let lebar = ch.len_utf16();
            if lebar > sisa2 {
                break;
            }
            sisa2 -= lebar;
            fallback.push(ch);
        }
        if fallback.trim().is_empty() {
            "referensi".to_string()
        } else {
            fallback
        }
    } else {
        cleaned
    }
}

/// Menghitung nama file unik di dalam `occupied` (daftar nama file yang sudah ada) dengan akhiran `_2`,
/// `_3`, dst., dan menjamin panjang total `dir.join(nama)` ≤ `max_total_chars` (default 260).
pub fn unique_pdf_filename(
    dir: &Path,
    stem: &str,
    occupied: &[String],
    max_total_chars: usize,
) -> String {
    let occupied_lower: std::collections::HashSet<String> =
        occupied.iter().map(|s| s.to_ascii_lowercase()).collect();
    for n in 1..=9999_u32 {
        let suffix = if n == 1 {
            String::new()
        } else {
            format!("_{n}")
        };
        let trimmed_stem =
            truncate_stem_for_max_path(stem, dir, max_total_chars, suffix.encode_utf16().count());
        let candidate = format!("{trimmed_stem}{suffix}.pdf");
        let full_len =
            dir.to_string_lossy().encode_utf16().count() + 1 + candidate.encode_utf16().count();
        if !occupied_lower.contains(&candidate.to_ascii_lowercase()) && full_len <= max_total_chars
        {
            return candidate;
        }
    }
    // Fallback deterministik yang tetap aman (hampir tidak mungkin tercapai).
    format!("pdf_{}.pdf", stem.chars().take(20).collect::<String>())
}

/// Mencari target `PathBuf` unik di direktori fisik di disk (memeriksa `Path::exists()`).
pub fn unique_pdf_target_on_disk(dir: &Path, stem: &str) -> PathBuf {
    let occupied: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flat_map(|rd| rd.flatten())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let name = unique_pdf_filename(dir, stem, &occupied, 260);
    dir.join(name)
}
