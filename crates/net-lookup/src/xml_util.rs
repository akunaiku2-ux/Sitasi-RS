//! Pembaca XML murni Rust berbasis `quick-xml` (`Reader` sinkron di atas string — dipanggil setelah
//! respons sudah diterima, sehingga tidak melakukan I/O blokir terhadap runtime Tokio) dan pemformatan
//! nama bulan PubMed (`Jan`–`Dec`) ke angka `1–12`.

use std::collections::HashMap;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::LookupError;

/// Node XML sederhana yang menyimpan teks kumulatif (termasuk teks turunan inline seperti `<i>`).
#[derive(Debug, Clone, Default)]
pub struct SimpleNode {
    /// Nama tag huruf kecil bagian lokal (tanpa prefix namespace seperti `atom:` / `arxiv:`).
    pub tag: String,
    pub attrs: HashMap<String, String>,
    /// Teks yang terkumpul di dalam elemen ini (termasuk isi child inline sesuai urutan dokumen).
    pub text: String,
    pub children: Vec<SimpleNode>,
}

impl SimpleNode {
    pub fn norm_text(&self) -> String {
        self.text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn attr(&self, key_lower: &str) -> Option<&str> {
        let k = key_lower.to_ascii_lowercase();
        self.attrs.get(&k).map(String::as_str)
    }

    pub fn child(&self, tag_lower: &str) -> Option<&SimpleNode> {
        let t = tag_lower.to_ascii_lowercase();
        self.children.iter().find(|c| c.tag == t)
    }

    pub fn children_named(&self, tag_lower: &str) -> Vec<&SimpleNode> {
        let t = tag_lower.to_ascii_lowercase();
        self.children.iter().filter(|c| c.tag == t).collect()
    }

    pub fn child_text(&self, tag_lower: &str) -> Option<String> {
        self.child(tag_lower)
            .map(SimpleNode::norm_text)
            .filter(|s| !s.is_empty())
    }

    pub fn descendants_named<'a>(&'a self, tag_lower: &str, out: &mut Vec<&'a SimpleNode>) {
        let t = tag_lower.to_ascii_lowercase();
        for c in &self.children {
            if c.tag == t {
                out.push(c);
            }
            c.descendants_named(&t, out);
        }
    }

    pub fn find_all(&self, tag_lower: &str) -> Vec<&SimpleNode> {
        let mut out = Vec::new();
        self.descendants_named(tag_lower, &mut out);
        out
    }
}

fn local_lower(qname: &[u8]) -> String {
    let s = String::from_utf8_lossy(qname);
    let name = s.rsplit(':').next().unwrap_or(&s);
    name.to_ascii_lowercase()
}

fn attrs_of(e: &BytesStart<'_>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for a in e.attributes().flatten() {
        let k = local_lower(a.key.as_ref());
        let val = a
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| String::from_utf8_lossy(a.value.as_ref()).into_owned());
        map.insert(k, val);
    }
    map
}

fn push_text_into_open_stack(stack: &mut [SimpleNode], s: &str) {
    for node in stack.iter_mut().skip(1) {
        node.text.push_str(s);
    }
}

fn resolve_general_ref(g: &quick_xml::events::BytesRef<'_>) -> Option<String> {
    if let Ok(Some(ch)) = g.resolve_char_ref() {
        return Some(ch.to_string());
    }
    let name = g.decode().ok()?.into_owned();
    let ch = match name.as_str() {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        _ => return None,
    };
    Some(ch.to_string())
}

/// Mem-parse string XML menjadi pohon `SimpleNode` (dibatasi kedalaman maksimal 128 level dan 100.000 node
/// sehingga XML yang aneh tidak menyebabkan stack overflow atau penambahan tak terbatas).
pub fn parse_xml_tree(xml: &str) -> Result<SimpleNode, LookupError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut stack: Vec<SimpleNode> = vec![SimpleNode {
        tag: "__root__".to_string(),
        ..SimpleNode::default()
    }];
    let mut node_count: usize = 0;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                if stack.len() >= 128 || node_count >= 100_000 {
                    continue;
                }
                node_count += 1;
                stack.push(SimpleNode {
                    tag: local_lower(e.name().as_ref()),
                    attrs: attrs_of(&e),
                    text: String::new(),
                    children: Vec::new(),
                });
            }
            Ok(Event::Empty(e)) => {
                if node_count >= 100_000 || stack.len() > 128 {
                    continue;
                }
                node_count += 1;
                let node = SimpleNode {
                    tag: local_lower(e.name().as_ref()),
                    attrs: attrs_of(&e),
                    text: String::new(),
                    children: Vec::new(),
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                }
            }
            Ok(Event::End(_)) => {
                if stack.len() > 1 {
                    if let Some(finished) = stack.pop() {
                        if let Some(parent) = stack.last_mut() {
                            parent.children.push(finished);
                        }
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if let Ok(s) = t.decode() {
                    push_text_into_open_stack(&mut stack, &s);
                }
            }
            Ok(Event::CData(c)) => {
                if let Ok(s) = c.decode() {
                    push_text_into_open_stack(&mut stack, &s);
                }
            }
            Ok(Event::GeneralRef(g)) => {
                if let Some(s) = resolve_general_ref(&g) {
                    push_text_into_open_stack(&mut stack, &s);
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => {
                return Err(LookupError::Parse {
                    message: format!("XML tidak valid: {e}"),
                });
            }
        }
    }

    while stack.len() > 1 {
        if let Some(finished) = stack.pop() {
            if let Some(parent) = stack.last_mut() {
                parent.children.push(finished);
            }
        }
    }
    Ok(stack.pop().unwrap_or_default())
}

/// Memetakan nama bulan Inggris lengkap atau singkatan NLM (`"Jan"`, `"January"`, `"jan"`) ke `1..=12`.
pub fn month_name_to_number(raw: &str) -> Option<u32> {
    let t = raw.trim().to_ascii_lowercase();
    match t.as_str() {
        "1" | "jan" | "januari" | "january" => Some(1),
        "2" | "feb" | "februari" | "february" => Some(2),
        "3" | "mar" | "maret" | "march" => Some(3),
        "4" | "apr" | "april" => Some(4),
        "5" | "mei" | "may" => Some(5),
        "6" | "jun" | "juni" | "june" => Some(6),
        "7" | "jul" | "juli" | "july" => Some(7),
        "8" | "aug" | "agt" | "agu" | "agustus" | "august" => Some(8),
        "9" | "sep" | "sept" | "september" => Some(9),
        "10" | "okt" | "oct" | "oktober" | "october" => Some(10),
        "11" | "nov" | "november" => Some(11),
        "12" | "des" | "dec" | "desember" | "december" => Some(12),
        _ => {
            if t.starts_with('m') && t.len() == 2 {
                // mis. "05"
                t.parse::<u32>().ok().filter(|m| (1..=12).contains(m))
            } else {
                None
            }
        }
    }
}

/// Mengurai string tanggal umum (`"2024-05-10"`, `"2024/05/10"`, `"May 2024"`, `"2024 Jan-Feb"`, `"2023"`)
/// menjadi `(year, month, day)` masing-masing `Option`.
pub fn parse_ymd_string(raw: &str) -> (Option<i32>, Option<u32>, Option<u32>) {
    let s = raw.trim();
    if s.is_empty() {
        return (None, None, None);
    }
    let clean = s.replace('/', "-").replace('.', "-");
    let parts: Vec<&str> = clean
        .split('-')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if parts.len() >= 2 {
        if let Ok(y) = parts[0].parse::<i32>() {
            if (1500..=2200).contains(&y) {
                let m = month_name_to_number(parts[1]).or_else(|| {
                    parts[1]
                        .parse::<u32>()
                        .ok()
                        .filter(|m| (1..=12).contains(m))
                });
                let d = parts
                    .get(2)
                    .and_then(|p| p.get(..2).unwrap_or(p).parse::<u32>().ok())
                    .filter(|d| (1..=31).contains(d));
                return (Some(y), m, d);
            }
        }
    }

    // Pola teks campuran, mis. "2021 Jan-Feb" atau "May 15, 2024".
    let tokens: Vec<String> = s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect();
    let mut year = None;
    let mut month = None;
    let mut day = None;
    for tok in &tokens {
        if year.is_none() && tok.len() == 4 && tok.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(y) = tok.parse::<i32>() {
                if (1500..=2200).contains(&y) {
                    year = Some(y);
                    continue;
                }
            }
        }
        if month.is_none() {
            month = month_name_to_number(tok);
        } else if day.is_none() && tok.len() <= 2 && tok.bytes().all(|b| b.is_ascii_digit()) {
            day = tok.parse::<u32>().ok().filter(|d| (1..=31).contains(d));
        }
    }
    (year, month, day)
}

pub fn parse_csl_date_parts(val: &serde_json::Value) -> (Option<i32>, Option<u32>, Option<u32>) {
    if let Some(dp) = val
        .get("date-parts")
        .and_then(serde_json::Value::as_array)
        .and_then(|outer| outer.first())
        .and_then(serde_json::Value::as_array)
    {
        let y = dp
            .first()
            .and_then(serde_json::Value::as_i64)
            .map(|n| n as i32);
        let m = dp
            .get(1)
            .and_then(serde_json::Value::as_u64)
            .and_then(|u| u32::try_from(u).ok())
            .filter(|m| (1..=12).contains(m));
        let d = dp
            .get(2)
            .and_then(serde_json::Value::as_u64)
            .and_then(|u| u32::try_from(u).ok())
            .filter(|d| (1..=31).contains(d));
        return (y, m, d);
    }
    (None, None, None)
}
