//! Ekstraktor tag `<meta name="citation_*">` dari halaman landing artikel OJS (Open Journal Systems)
//! dan situs jurnal SINTA/Garuda/DOAJ lainnya (`MASTER_PROMPT.md` §5.3 `OJS HTML meta extractor`).
//!
//! Toleran terhadap:
//! - tag `<meta ...>` tanpa `/>` (HTML5) maupun `<meta ... />` (XHTML).
//! - urutan atribut acak (`content="..." name="citation_title"`).
//! - tanda kutip tunggal `'...'` maupun ganda `"..."`, atau nilai tanpa kutip.
//! - entitas HTML (`&amp;`, `&quot;`, `&#039;`, `&#8211;`, `&#x2013;`, `&mdash;`, `&nbsp;`, dll.).

use sitasirs_core_model::{Author, ItemType, MetadataSource, Reference, VerificationStatus};
use sitasirs_id_norm::{clean_author_name, normalize_doi, normalize_issn, parse_person};
use url::Url;

use crate::xml_util::parse_ymd_string;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OjsMeta {
    pub title: String,
    pub authors: Vec<String>,
    pub doi: String,
    pub journal_title: String,
    pub volume: String,
    pub issue: String,
    pub first_page: String,
    pub last_page: String,
    pub pages: String,
    pub publication_date: String,
    pub issn: String,
    pub eissn: String,
    pub pdf_url: String,
    pub citation_url: String,
    pub abstract_text: String,
    pub keywords: Vec<String>,
    pub publisher: String,
    pub language: String,
}

/// Mendekode entitas HTML/XML paling umum (named + numerik desimal/desimal hex `&#x...;`).
pub fn decode_html_entities(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len());
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0_usize;
    while i < chars.len() {
        if chars[i] == '&' {
            // Cari ';' terdekat dalam jarak wajar (maks 12 karakter).
            let mut end = None;
            for j in (i + 1)..(i + 14).min(chars.len()) {
                if chars[j] == ';' {
                    end = Some(j);
                    break;
                }
                if chars[j].is_whitespace() {
                    break;
                }
            }
            if let Some(j) = end {
                let name: String = chars[(i + 1)..j].iter().collect();
                if let Some(rep) = resolve_entity_name(&name) {
                    out.push_str(&rep);
                    i = j + 1;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn resolve_entity_name(name: &str) -> Option<String> {
    let n = name.trim();
    if let Some(rest) = n.strip_prefix("#x").or_else(|| n.strip_prefix("#X")) {
        let v = u32::from_str_radix(rest, 16).ok()?;
        return char::from_u32(v).map(|c| c.to_string());
    }
    if let Some(rest) = n.strip_prefix('#') {
        let v = rest.parse::<u32>().ok()?;
        return char::from_u32(v).map(|c| c.to_string());
    }
    let out = match n.to_ascii_lowercase().as_str() {
        "amp" => "&".to_string(),
        "lt" => "<".to_string(),
        "gt" => ">".to_string(),
        "quot" => "\"".to_string(),
        "apos" | "#39" => "'".to_string(),
        "nbsp" => " ".to_string(),
        "mdash" => "\u{2014}".to_string(),
        "ndash" => "\u{2013}".to_string(),
        "hellip" => "\u{2026}".to_string(),
        "ldquo" => "\u{201c}".to_string(),
        "rdquo" => "\u{201d}".to_string(),
        "lsquo" => "\u{2018}".to_string(),
        "rsquo" => "\u{2019}".to_string(),
        "copy" => "©".to_string(),
        "reg" => "®".to_string(),
        "trade" => "™".to_string(),
        _ => return None,
    };
    Some(out)
}

#[derive(Debug, Clone, Default)]
struct RawTagAttrs {
    pairs: Vec<(String, String)>,
}

impl RawTagAttrs {
    fn get(&self, key: &str) -> Option<&str> {
        let target = key.to_ascii_lowercase();
        self.pairs
            .iter()
            .find(|(k, _)| k.to_ascii_lowercase() == target)
            .map(|(_, v)| v.as_str())
    }
}

fn parse_tag_attributes(inner: &str) -> RawTagAttrs {
    let mut pairs = Vec::new();
    let bytes = inner.as_bytes();
    let mut i = 0_usize;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let key_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let key = String::from_utf8_lossy(&bytes[key_start..i]).into_owned();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let vstart = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                value =
                    decode_html_entities(&String::from_utf8_lossy(&bytes[vstart..i]).into_owned());
                if i < bytes.len() {
                    i += 1;
                }
            } else {
                let vstart = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                value =
                    decode_html_entities(&String::from_utf8_lossy(&bytes[vstart..i]).into_owned());
            }
        }
        if !key.is_empty() {
            pairs.push((key, value));
        } else if i == key_start {
            i += 1;
        }
    }
    RawTagAttrs { pairs }
}

/// Mengekstrak daftar tag `<meta ...>` mentah dari dokumen HTML.
fn scan_meta_tags(html: &str) -> Vec<RawTagAttrs> {
    let lower = html.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut pos = 0_usize;
    while let Some(rel) = lower.get(pos..).and_then(|s| s.find("<meta")) {
        let start = pos + rel;
        let after = start + 5;
        // Pastikan kata berikutnya adalah delimiter (` `, `>`, `/`, `\n`, `\r`, `\t`).
        let next_byte = lower.as_bytes().get(after).copied().unwrap_or(b' ');
        if !next_byte.is_ascii_whitespace() && next_byte != b'>' && next_byte != b'/' {
            pos = after;
            continue;
        }
        let mut j = after;
        let bbytes = lower.as_bytes();
        let mut in_quote: Option<u8> = None;
        while j < bbytes.len() {
            let ch = bbytes[j];
            if let Some(q) = in_quote {
                if ch == q {
                    in_quote = None;
                }
            } else if ch == b'"' || ch == b'\'' {
                in_quote = Some(ch);
            } else if ch == b'>' {
                break;
            }
            j += 1;
        }
        if let Some(tag_slice) = html.get(after..j.min(html.len())) {
            out.push(parse_tag_attributes(tag_slice));
        }
        pos = j + 1;
        if pos > html.len() {
            break;
        }
    }
    out
}

/// Mengekstrak tag `citation_*` dari HTML menjadi `OjsMeta` (URL PDF relatif di-resolve terhadap `page_url`).
pub fn extract_ojs_meta(html: &str, page_url: &str) -> OjsMeta {
    let metas = scan_meta_tags(html);
    let mut m = OjsMeta {
        citation_url: page_url.to_string(),
        ..OjsMeta::default()
    };

    let resolve_url = |raw: &str| -> String {
        let t = raw.trim();
        if t.is_empty() {
            return String::new();
        }
        if let Ok(base) = Url::parse(page_url) {
            if let Ok(full) = base.join(t) {
                return full.to_string();
            }
        }
        t.to_string()
    };

    for tag in &metas {
        let name = tag
            .get("name")
            .or_else(|| tag.get("property"))
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let content = tag.get("content").unwrap_or("").trim().to_string();
        if content.is_empty() {
            continue;
        }
        match name.as_str() {
            "citation_title" | "dc.title" => {
                if m.title.is_empty() {
                    m.title = clean_html_text(&content);
                }
            }
            "citation_author" | "dc.creator" => {
                // Simpan string penulis apa adanya dulu; dibersihkan gelarnya di fungsi build_reference
                // HANYA untuk nama penulis (tidak pernah untuk judul).
                if !m.authors.contains(&content) {
                    m.authors.push(content);
                }
            }
            "citation_doi" | "dc.identifier.doi" => {
                if m.doi.is_empty() {
                    m.doi = normalize_doi(&content).unwrap_or(content);
                }
            }
            "citation_journal_title" => {
                if m.journal_title.is_empty() {
                    m.journal_title = content;
                }
            }
            "citation_volume" => {
                if m.volume.is_empty() {
                    m.volume = content;
                }
            }
            "citation_issue" => {
                if m.issue.is_empty() {
                    m.issue = content;
                }
            }
            "citation_firstpage" => {
                if m.first_page.is_empty() {
                    m.first_page = content;
                }
            }
            "citation_lastpage" => {
                if m.last_page.is_empty() {
                    m.last_page = content;
                }
            }
            "citation_publication_date" | "citation_date" | "dc.date" => {
                if m.publication_date.is_empty() {
                    m.publication_date = content;
                }
            }
            "citation_issn" => {
                if m.issn.is_empty() {
                    m.issn = normalize_issn(&content).unwrap_or(content);
                }
            }
            "citation_eissn" => {
                if m.eissn.is_empty() {
                    m.eissn = normalize_issn(&content).unwrap_or(content);
                }
            }
            "citation_pdf_url" => {
                // OJS mengulang tag ini untuk suplemen/koreksi; ambil PDF utama pertama.
                if m.pdf_url.is_empty() {
                    m.pdf_url = resolve_url(&content);
                }
            }
            "citation_abstract" | "dc.description" => {
                if m.abstract_text.is_empty() {
                    m.abstract_text = clean_html_text(&content);
                }
            }
            "citation_keywords" => {
                for k in content.split([';', ',']) {
                    let kt = k.trim();
                    if !kt.is_empty() && !m.keywords.iter().any(|x| x.eq_ignore_ascii_case(kt)) {
                        m.keywords.push(kt.to_string());
                    }
                }
            }
            "citation_publisher" | "dc.publisher" => {
                if m.publisher.is_empty() {
                    m.publisher = content;
                }
            }
            "citation_language" | "dc.language" => {
                if m.language.is_empty() {
                    m.language = content;
                }
            }
            _ => {}
        }
    }

    m.pages = match (m.first_page.is_empty(), m.last_page.is_empty()) {
        (false, false) if m.first_page != m.last_page => {
            format!("{}-{}", m.first_page, m.last_page)
        }
        (false, _) => m.first_page.clone(),
        _ => String::new(),
    };
    m
}

/// Menghapus tag HTML sederhana seperti `<p>`, `<em>` dan merapikan spasi (dipakai untuk abstrak JATS/Crossref juga).
pub fn clean_html_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        if ch == '<' {
            in_tag = true;
            continue;
        }
        if in_tag {
            if ch == '>' {
                in_tag = false;
            }
            continue;
        }
        out.push(ch);
    }
    let decoded = decode_html_entities(&out);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Mengubah `OjsMeta` menjadi `Reference` siap simpan (`MetadataSource::OjsHtml`).
pub fn ojs_meta_to_reference(meta: &OjsMeta, fallback_landing_url: &str) -> Reference {
    let mut r = Reference {
        item_type: ItemType::ArticleJournal,
        title: if meta.title.trim().is_empty() {
            "Referensi dari halaman OJS (judul tidak ditemukan)".to_string()
        } else {
            meta.title.trim().to_string()
        },
        container_title: meta.journal_title.trim().to_string(),
        publisher: meta.publisher.trim().to_string(),
        volume: meta.volume.trim().to_string(),
        issue: meta.issue.trim().to_string(),
        pages: meta.pages.trim().to_string(),
        issn: meta.issn.trim().to_string(),
        eissn: meta.eissn.trim().to_string(),
        doi: normalize_doi(&meta.doi).unwrap_or_else(|| meta.doi.trim().to_string()),
        url: if meta.citation_url.is_empty() {
            fallback_landing_url.to_string()
        } else {
            meta.citation_url.clone()
        },
        abstract_text: meta.abstract_text.trim().to_string(),
        language: meta.language.trim().to_string(),
        tags: meta.keywords.clone(),
        metadata_source: MetadataSource::OjsHtml,
        verification_status: if meta.title.trim().is_empty() {
            VerificationStatus::Unresolved
        } else if meta.doi.trim().is_empty() {
            VerificationStatus::NeedsReview
        } else {
            VerificationStatus::NeedsReview
        },
        confidence_score: if meta.doi.trim().is_empty() { 68 } else { 82 },
        verification_reason:
            "Metadata diambil dari tag citation_* halaman OJS — konfirmasi dengan pengguna."
                .to_string(),
        ..Reference::default()
    };

    for raw_author in &meta.authors {
        // Strip gelar HANYA pada penulis (Dr., M.Kes., drh., Sp. ...).
        let cleaned = clean_author_name(raw_author);
        let p = if cleaned.person.family_name.is_empty() {
            parse_person(&cleaned.cleaned)
        } else {
            cleaned.person.clone()
        };
        let mut a = if p.is_single_name || p.literal_name.is_some() {
            Author::literal(if p.family_name.is_empty() {
                cleaned.cleaned.as_str()
            } else {
                p.family_name.as_str()
            })
        } else {
            Author::person(&p.family_name, &p.given_name)
        };
        a.is_single_name = p.is_single_name;
        r.authors.push(a);
    }

    let (y, m, d) = parse_ymd_string(&meta.publication_date);
    r.year = y;
    r.month = m;
    r.day = d;

    if !meta.pdf_url.trim().is_empty() {
        r.set_extra_str("ojs_pdf_url", &meta.pdf_url.trim());
    }
    r
}

/// Convenience function: ekstrak HTML OJS dan ubah menjadi `Vec<Reference>` (kosong bila tidak ada `citation_*`).
pub fn parse_ojs_landing_html(html: &str, page_url: &str) -> Vec<Reference> {
    let meta = extract_ojs_meta(html, page_url);
    let has_any = !meta.title.is_empty()
        || !meta.authors.is_empty()
        || !meta.doi.is_empty()
        || !meta.pdf_url.is_empty();
    if !has_any {
        return Vec::new();
    }
    vec![ojs_meta_to_reference(&meta, page_url)]
}
