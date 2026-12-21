//! Ekstraksi ringan metadata XMP XML tertanam di dalam berkas PDF (`MASTER_PROMPT.md` §5.4 Stage 2).
//!
//! Mendukung `<prism:doi>`, `<pdfx:doi>`, `<dc:identifier>` (DOI), `<dc:title>`, dan `<dc:creator>`
//! tanpa dependensi parser eksternal tambahan dan dengan batas ukuran aman agar tidak pernah macet
//! atau menghabiskan memori pada PDF berukuran besar.

use sitasirs_id_norm::normalize_doi;

/// Batas byte pemindaian untuk mencari blok `<x:xmpmeta ...>...</x:xmpmeta>` di PDF.
const MAX_XMP_SCAN_BYTES: usize = 4 * 1024 * 1024;
/// Batas ukuran satu blok XMP agar tidak memproses payload tidak wajar.
const MAX_XMP_BLOCK_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct XmpMetadata {
    pub title: Option<String>,
    pub authors: Vec<String>,
    pub dois: Vec<String>,
}

/// Memindai byte PDF secara aman untuk menemukan blok `<x:xmpmeta>...</x:xmpmeta>` (atau `<rdf:RDF>`)
/// lalu mengekstrak judul, penulis, dan DOI bila tersedia.
pub fn extract_xmp_metadata(pdf_bytes: &[u8]) -> XmpMetadata {
    let mut out = XmpMetadata::default();
    let scan_end = pdf_bytes.len().min(MAX_XMP_SCAN_BYTES);
    let hay = String::from_utf8_lossy(&pdf_bytes[..scan_end]);
    let block = extract_packet(&hay, "<x:xmpmeta", "</x:xmpmeta>")
        .or_else(|| extract_packet(&hay, "<rdf:RDF", "</rdf:RDF>"));
    let Some(xml) = block else {
        return out;
    };

    for tag in ["prism:doi", "pdfx:doi", "pdfx:DOI", "crossmark:DOI"] {
        for raw in extract_tag_texts(xml, tag) {
            push_doi(&mut out.dois, &raw);
        }
        if let Some(attr) = extract_attr_value(xml, tag) {
            push_doi(&mut out.dois, &attr);
        }
    }
    for raw in extract_tag_texts(xml, "dc:identifier") {
        push_doi(&mut out.dois, &raw);
    }

    if let Some(title_raw) = extract_tag_texts(xml, "dc:title")
        .into_iter()
        .find_map(|s| extract_li_or_plain(&s))
    {
        if !title_raw.is_empty() {
            out.title = Some(title_raw);
        }
    }

    if let Some(creator_block) = extract_tag_texts(xml, "dc:creator").into_iter().next() {
        for li in extract_tag_texts(&creator_block, "rdf:li") {
            let cleaned = clean_xml_text(&li);
            if !cleaned.is_empty() && !out.authors.contains(&cleaned) {
                out.authors.push(cleaned);
            }
        }
        if out.authors.is_empty() {
            let cleaned = clean_xml_text(&creator_block);
            if !cleaned.is_empty() {
                out.authors.push(cleaned);
            }
        }
    }

    out
}

fn push_doi(out: &mut Vec<String>, raw: &str) {
    let cleaned = clean_xml_text(raw);
    if let Some(d) = normalize_doi(&cleaned) {
        if !out.contains(&d) {
            out.push(d);
        }
    }
}

fn extract_packet<'a>(hay: &'a str, start_tag: &str, end_tag: &str) -> Option<&'a str> {
    let s = hay.find(start_tag)?;
    let rest = hay.get(s..)?;
    let e_rel = rest.find(end_tag)?;
    let end = e_rel + end_tag.len();
    if end > MAX_XMP_BLOCK_BYTES {
        return None;
    }
    rest.get(..end)
}

fn extract_tag_texts(xml: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut results = Vec::new();
    let mut pos = 0_usize;
    while let Some(rel) = xml.get(pos..).and_then(|s| s.find(&open)) {
        let start = pos + rel;
        let after_open = start + open.len();
        let Some(ch) = xml.get(after_open..).and_then(|s| s.chars().next()) else {
            break;
        };
        if !matches!(ch, '>' | ' ' | '\t' | '\r' | '\n' | '/') {
            pos = after_open;
            continue;
        }
        let Some(gt_rel) = xml.get(after_open..).and_then(|s| s.find('>')) else {
            break;
        };
        let gt_pos = after_open + gt_rel;
        if xml
            .get(gt_pos.saturating_sub(1)..gt_pos)
            .is_some_and(|s| s == "/")
        {
            pos = gt_pos + 1;
            continue;
        }
        let content_start = gt_pos + 1;
        let Some(close_rel) = xml.get(content_start..).and_then(|s| s.find(&close)) else {
            break;
        };
        let content_end = content_start + close_rel;
        if let Some(inner) = xml.get(content_start..content_end) {
            results.push(inner.to_string());
        }
        pos = content_end + close.len();
    }
    results
}

fn extract_attr_value(xml: &str, attr_name: &str) -> Option<String> {
    let needle = format!("{attr_name}=\"");
    let idx = xml.find(&needle)?;
    let start = idx + needle.len();
    let end_rel = xml.get(start..)?.find('"')?;
    xml.get(start..start + end_rel).map(str::to_string)
}

fn extract_li_or_plain(raw: &str) -> Option<String> {
    if let Some(first_li) = extract_tag_texts(raw, "rdf:li").into_iter().next() {
        let c = clean_xml_text(&first_li);
        if !c.is_empty() {
            return Some(c);
        }
    }
    let c = clean_xml_text(raw);
    if c.is_empty() { None } else { Some(c) }
}

fn clean_xml_text(raw: &str) -> String {
    let stripped = strip_simple_tags(raw);
    stripped
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_simple_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_doi_title_and_authors_from_xmp_packet() {
        let pdf = br#"%PDF-1.7
1 0 obj << /Type /Metadata >> stream
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:prism="http://prismstandard.org/namespaces/basic/2.0/" prism:doi="10.1234/xmp.2025.99">
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">Analisis &amp; Evaluasi Sistem Referensi</rdf:li></rdf:Alt></dc:title>
   <dc:creator><rdf:Seq><rdf:li>Rina Kartika</rdf:li><rdf:li>Masroni</rdf:li></rdf:Seq></dc:creator>
   <dc:identifier>doi:10.1234/xmp.2025.99</dc:identifier>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
endstream endobj"#;
        let xmp = extract_xmp_metadata(pdf);
        assert_eq!(xmp.dois, vec!["10.1234/xmp.2025.99"]);
        assert_eq!(
            xmp.title.as_deref(),
            Some("Analisis & Evaluasi Sistem Referensi")
        );
        assert_eq!(xmp.authors, vec!["Rina Kartika", "Masroni"]);
    }
}
