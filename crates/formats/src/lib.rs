//! `sitasirs-formats` — impor/ekspor multi-format referensi dengan *round-trip lossless*.
//!
//! Format yang didukung (`MASTER_PROMPT.md` §5.2):
//! - **BibTeX & BibLaTeX** (`.bib`) — ditulis sendiri (bukan parser berkurawal-rapuh) dengan `@string`,
//!   aksen LaTeX, kurawal pelindung `{Indonesia}`/`{COVID-19}` dan penulis korporat `{{...}}` / nama tunggal `Masroni`.
//! - **RIS / RefMan** (`.ris`, `.txt`) — tag `TY`, `AU`/`A1`/`A2`, `TI`/`T1`, `JO`/`JF`/`T2`, `VL`, `IS`, `SP`/`EP`,
//!   `PY`/`Y1`/`DA`, `DO`, `SN`, `UR`, `AB`, `KW`, `N1`, `PB`, `CY`, `ER`, `L1`.
//! - **EndNote Tagged** (`.enw`) — `%0`, `%A`, `%E`, `%T`, `%J`/`%B`, `%V`, `%N`, `%P`, `%D`, `%R`, `%U`, `%X`, `%K`, `%@`, `%I`, `%C`.
//! - **PubMed / NBIB** (`.nbib`) — `PMID`, `TI`, `FAU`/`AU`, `JT`, `DP`, `VI`, `IP`, `PG`, `LID`, `AID`, `AB`, `MH`, `SN`.
//! - **CSL-JSON** (`.json`) — pertukaran standar Zotero/Mendeley/Pandoc (via `Reference::to_csl_json`/`from_csl_json`).
//! - **Hayagriva YAML** (`.yml`, `.yaml`) — kompatibel Typst via `hayagriva` (`Library`/`Entry`), disertai field pendamping
//!   agar tag & tempat terbit tidak hilang.
//! - **Migrasi Zotero & Mendeley** (`migrate`) — impor dari berkas ekspor dengan penautan PDF lokal serta pembaca
//!   **read-only** dari *salinan* sementara `zotero.sqlite` / database Mendeley (tidak pernah menulis ke file sumber!).

mod bibtex;
mod enw;
mod error;
mod hayagriva_fmt;

mod migrate;
mod nbib;
mod ris;

pub use error::FormatError;
pub use hayagriva_fmt::{
    export_hayagriva_yaml, parse_hayagriva_yaml, reference_to_hayagriva_entries,
};
pub use migrate::{
    LinkedPdfCandidate, SqliteMigrationSummary, import_from_mendeley_sqlite_copy,
    import_from_zotero_sqlite_copy, import_with_linked_pdfs, read_local_pdf_hints,
};

use std::path::{Path, PathBuf};

use sitasirs_core_model::Reference;

/// Format referensi yang dikenali oleh importer/eksporter SitasiRS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceFormat {
    Bibtex,
    Ris,
    EndNoteTagged,
    Nbib,
    CslJson,
    HayagrivaYaml,
}

impl ReferenceFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::Bibtex => "BibTeX / BibLaTeX",
            Self::Ris => "RIS / RefMan",
            Self::EndNoteTagged => "EndNote Tagged",
            Self::Nbib => "PubMed / NBIB",
            Self::CslJson => "CSL-JSON",
            Self::HayagrivaYaml => "Hayagriva YAML (Typst)",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Bibtex => "bib",
            Self::Ris => "ris",
            Self::EndNoteTagged => "enw",
            Self::Nbib => "nbib",
            Self::CslJson => "json",
            Self::HayagrivaYaml => "yml",
        }
    }

    pub fn from_extension(ext: &str) -> Option<Self> {
        let lower = ext.trim().trim_start_matches('.').to_ascii_lowercase();
        match lower.as_str() {
            "bib" | "bibtex" => Some(Self::Bibtex),
            "ris" | "ref" => Some(Self::Ris),
            "enw" | "ciw" => Some(Self::EndNoteTagged),
            "nbib" | "medline" => Some(Self::Nbib),
            "json" | "csljson" => Some(Self::CslJson),
            "yml" | "yaml" => Some(Self::HayagrivaYaml),
            _ => None,
        }
    }

    pub fn from_path(path: &Path) -> Option<Self> {
        path.extension()
            .and_then(|e| e.to_str())
            .and_then(Self::from_extension)
    }
}

/// Mendekode byte dari berkas referensi:
/// 1. Membuang *UTF-8 BOM* bila ada (`EF BB BF`).
/// 2. Mencoba UTF-8 murni.
/// 3. Fallback ke **Windows-1252** (`Cp1252` tabel penuh untuk byte `0x80..=0x9F`, byte lain map langsung ke Latin-1).
pub fn decode_reference_bytes(bytes: &[u8]) -> String {
    let slice = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &bytes[3..]
    } else {
        bytes
    };
    if let Ok(s) = std::str::from_utf8(slice) {
        return s.to_string();
    }
    decode_windows_1252(slice)
}

/// Decode Windows-1252 murni Rust (tabel standar IANA untuk rentang `0x80..=0x9F`).
pub fn decode_windows_1252(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        let ch = match b {
            0x80 => '\u{20AC}', // €
            0x82 => '\u{201A}',
            0x83 => '\u{0192}',
            0x84 => '\u{201E}',
            0x85 => '\u{2026}',
            0x86 => '\u{2020}',
            0x87 => '\u{2021}',
            0x88 => '\u{02C6}',
            0x89 => '\u{2030}',
            0x8A => '\u{0160}',
            0x8B => '\u{2039}',
            0x8C => '\u{0152}',
            0x8E => '\u{017D}',
            0x91 => '\u{2018}',
            0x92 => '\u{2019}',
            0x93 => '\u{201C}',
            0x94 => '\u{201D}',
            0x95 => '\u{2022}',
            0x96 => '\u{2013}',
            0x97 => '\u{2014}',
            0x98 => '\u{02DC}',
            0x99 => '\u{2122}',
            0x9A => '\u{0161}',
            0x9B => '\u{203A}',
            0x9C => '\u{0153}',
            0x9E => '\u{017E}',
            0x9F => '\u{0178}',
            // Byte kontrol undefined (0x81, 0x8D, 0x8F, 0x90, 0x9D) dipetakan aman ke U+0080..U+009F.
            other => char::from_u32(u32::from(other)).unwrap_or('\u{FFFD}'),
        };
        out.push(ch);
    }
    out
}

/// Menebak format berdasarkan isi teks bila ekstensi tidak dikenal / tidak tersedia.
pub fn sniff_format(text: &str) -> Option<ReferenceFormat> {
    let trimmed = text.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('[') || (trimmed.starts_with('{') && trimmed.contains("\"type\"")) {
        return Some(ReferenceFormat::CslJson);
    }
    if bibtex::looks_like_bibtex(trimmed) {
        return Some(ReferenceFormat::Bibtex);
    }
    for line in trimmed.lines().take(60) {
        let t = line.trim_start();
        if t.starts_with("TY") && t[2..].trim_start().starts_with('-') {
            return Some(ReferenceFormat::Ris);
        }
        if t.starts_with("%0") || t.starts_with("%T") || t.starts_with("%A") {
            return Some(ReferenceFormat::EndNoteTagged);
        }
        if t.starts_with("PMID")
            || t.starts_with("FAU ")
            || t.starts_with("TI  -")
            || t.starts_with("DP  -")
            || t.starts_with("JT  -")
        {
            return Some(ReferenceFormat::Nbib);
        }
    }
    let lower = trimmed.to_ascii_lowercase();
    if (lower.contains("type:") || lower.contains("author:")) && lower.contains('\n') {
        return Some(ReferenceFormat::HayagrivaYaml);
    }
    None
}

/// Mengurai string teks menggunakan format yang diberikan.
pub fn parse_references(
    text: &str,
    format: ReferenceFormat,
) -> Result<Vec<Reference>, FormatError> {
    let clean = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    match format {
        ReferenceFormat::Bibtex => bibtex::parse_bibtex(clean),
        ReferenceFormat::Ris => ris::parse_ris(clean),
        ReferenceFormat::EndNoteTagged => enw::parse_enw(clean),
        ReferenceFormat::Nbib => nbib::parse_nbib(clean),
        ReferenceFormat::CslJson => parse_csl_json(clean),
        ReferenceFormat::HayagrivaYaml => hayagriva_fmt::parse_hayagriva_yaml(clean),
    }
}

/// Mengurai teks dengan deteksi format otomatis (`sniff_format`).
pub fn parse_auto(text: &str) -> Result<(ReferenceFormat, Vec<Reference>), FormatError> {
    let format = sniff_format(text).ok_or(FormatError::UnknownFormat)?;
    let items = parse_references(text, format)?;
    Ok((format, items))
}

/// Mengurai berkas `.json` CSL-JSON (menerima array `[...]`, objek tunggal `{...}`, atau wrapper Zotero/pandoc `{"items": [...]}`).
pub fn parse_csl_json(text: &str) -> Result<Vec<Reference>, FormatError> {
    let root: serde_json::Value = serde_json::from_str(text).map_err(|e| FormatError::Parse {
        format: "CSL-JSON".to_string(),
        message: e.to_string(),
    })?;
    let items: Vec<serde_json::Value> = match root {
        serde_json::Value::Array(arr) => arr,
        serde_json::Value::Object(ref obj) => {
            if let Some(serde_json::Value::Array(arr)) = obj.get("items") {
                arr.clone()
            } else {
                vec![root.clone()]
            }
        }
        _ => {
            return Err(FormatError::Parse {
                format: "CSL-JSON".to_string(),
                message: "Akar JSON CSL-JSON harus berupa array of objects atau object".to_string(),
            });
        }
    };
    let mut out = Vec::with_capacity(items.len());
    for v in &items {
        if !v.is_object() {
            continue;
        }
        out.push(Reference::from_csl_json(v));
    }
    ensure_nonempty_out(out)
}

fn ensure_nonempty_out(mut out: Vec<Reference>) -> Result<Vec<Reference>, FormatError> {
    for r in &mut out {
        ensure_citekey_nonempty(r);
    }
    Ok(out)
}

/// Bentuk ISSN `XXXX-XXXX` (7 digit + digit/X) untuk metadata penerbit yang lolos format walau checksum
/// tidak standar; dipakai sebagai fallback setelah `normalize_issn` ketat mengembalikan `None`.
pub(crate) fn normalize_issn_shape(raw: &str) -> Option<String> {
    let compact: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, 'x' | 'X'))
        .collect::<String>()
        .to_ascii_uppercase();
    let bytes = compact.as_bytes();
    if bytes.len() == 8 && bytes[..7].iter().all(u8::is_ascii_digit) {
        Some(format!("{}-{}", &compact[..4], &compact[4..]))
    } else {
        None
    }
}

pub(crate) fn ensure_citekey_nonempty(r: &mut Reference) {
    if r.citekey.trim().is_empty() {
        let families: Vec<String> = r.first_author_family().into_iter().collect();
        r.citekey = sitasirs_id_norm::generate_citekey(
            "{author}{year}{firstword}",
            &families,
            r.year,
            &r.title,
        );
    }
    if r.doi.trim().is_empty() {
        if let Some(d) = sitasirs_id_norm::normalize_doi(&r.url) {
            r.doi = d;
        }
    }
}

/// Serialisasi CSL-JSON standar (`[ {...}, ... ]`).
pub fn export_csl_json(refs: &[Reference], pretty: bool) -> Result<String, FormatError> {
    let arr: Vec<serde_json::Value> = refs.iter().map(Reference::to_csl_json).collect();
    let val = serde_json::Value::Array(arr);
    if pretty {
        serde_json::to_string_pretty(&val)
    } else {
        serde_json::to_string(&val)
    }
    .map_err(|e| FormatError::Parse {
        format: "CSL-JSON".to_string(),
        message: format!("Gagal serialisasi JSON: {e}"),
    })
}

/// Menguras referensi menjadi string dalam format target.
pub fn export_references(
    refs: &[Reference],
    format: ReferenceFormat,
) -> Result<String, FormatError> {
    match format {
        ReferenceFormat::Bibtex => Ok(bibtex::export_bibtex(refs)),
        ReferenceFormat::Ris => Ok(ris::export_ris(refs)),
        ReferenceFormat::EndNoteTagged => Ok(enw::export_enw(refs)),
        ReferenceFormat::Nbib => Ok(nbib::export_nbib(refs)),
        ReferenceFormat::CslJson => export_csl_json(refs, true),
        ReferenceFormat::HayagrivaYaml => hayagriva_fmt::export_hayagriva_yaml(refs),
    }
}

/// Membaca berkas referensi dari disk (UTF-8 BOM / UTF-8 / Windows-1252 otomatis) dan mengurai itemnya.
pub fn import_from_path(path: &Path) -> Result<(ReferenceFormat, Vec<Reference>), FormatError> {
    let bytes = std::fs::read(path).map_err(|source| FormatError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let text = decode_reference_bytes(&bytes);
    let format = ReferenceFormat::from_path(path)
        .or_else(|| sniff_format(&text))
        .ok_or(FormatError::UnknownFormat)?;
    let items = parse_references(&text, format)?;
    Ok((format, items))
}

/// Menulis hasil ekspor ke file tujuan secara atomik (`atomic_write_text` dari `core-model`).
pub fn export_to_path(
    refs: &[Reference],
    format: ReferenceFormat,
    path: &Path,
) -> Result<(), FormatError> {
    let text = export_references(refs, format)?;
    sitasirs_core_model::atomic_write_text(path, &text).map_err(|source| FormatError::Io {
        path: path.to_path_buf(),
        source: std::io::Error::other(source.to_string()),
    })?;
    Ok(())
}

/// Utilitas untuk mengecek apakah jalur lokal PDF tersedia pada berkas attachment lokal atau field ekspor.
pub(crate) fn normalize_local_candidate_path(
    raw: &str,
    base_dir: Option<&Path>,
) -> Option<PathBuf> {
    let mut s = raw.trim().trim_matches('"').to_string();
    if s.is_empty() {
        return None;
    }
    let file_body = s.strip_prefix("file://").map(str::to_string);
    if let Some(rest) = file_body {
        s = if let Some(local) = rest.strip_prefix("localhost/") {
            format!("/{local}")
        } else if let Some(rest3) = rest.strip_prefix('/') {
            if rest3.len() >= 2 && rest3.as_bytes()[1] == b':' {
                rest3.to_string()
            } else {
                format!("/{rest3}")
            }
        } else {
            rest
        };
    }
    // Decode URL percent-encoding dasar (%20 -> spasi).
    if s.contains('%') {
        s = percent_decode_simple(&s);
    }
    let p = PathBuf::from(&s);
    if p.is_absolute() || p.exists() {
        return Some(p);
    }
    if let Some(base) = base_dir {
        let joined = base.join(&p);
        if joined.exists() {
            return Some(joined);
        }
    }
    Some(p)
}

fn percent_decode_simple(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((h << 4) | l);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
