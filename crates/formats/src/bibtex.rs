//! Parser & serializer BibTeX / BibLaTeX yang ditulis sendiri (`MASTER_PROMPT.md` §5.2).
//!
//! Fitur parser:
//! - Kurawal `{}` seimbang dan string `"..."` yang mendukung kurawal bersarang di dalamnya.
//! - Konektor makro `@string{ nama = "..." }` dan operator konkatenasi `#`.
//! - Tipe entri `@phdthesis`, `@mastersthesis`, `@inproceedings`, `@online`/`@misc` disimpan apa adanya di
//!   `extra_json["bibtex_entry_type"]` sehingga ekspor ulang menghasilkan tipe entri asli (*lossless*).
//! - Bidang tak dikenal disimpan di `extra_json["bibtex_extra"]` dan ditulis kembali utuh.
//! - Aksen LaTeX (`{\'e}`, `{\"u}`, `\c{c}`, dll.) dikonversi ke Unicode pada judul/penulis; nama penulis
//!   tunggal seperti `Masroni` menjadi literal tanpa inisial palsu, korporat `{{...}}` tetap literal utuh.

use std::collections::HashMap;

use serde_json::{Map, Value};
use sitasirs_core_model::{
    Author, AuthorRole, ItemType, MetadataSource, Reference, VerificationStatus,
};
use sitasirs_id_norm::{normalize_doi, normalize_isbn, parse_bibtex_author, split_bibtex_authors};

use crate::{FormatError, ensure_citekey_nonempty};

pub(crate) fn looks_like_bibtex(trimmed: &str) -> bool {
    let lower = trimmed.to_ascii_lowercase();
    [
        "@article",
        "@book",
        "@inproceedings",
        "@incollection",
        "@phdthesis",
        "@mastersthesis",
        "@thesis",
        "@report",
        "@techreport",
        "@misc",
        "@online",
        "@comment",
        "@string",
        "@conference",
        "@unpublished",
        "@dataset",
        "@software",
        "@manual",
        "@proceedings",
        "@patent",
        "@inbook",
    ]
    .iter()
    .any(|p| lower.contains(p))
        || (trimmed.starts_with('@') && trimmed.contains('(')
            || trimmed.starts_with('@') && trimmed.contains('{'))
}

struct Cursor<'a> {
    s: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(s: &'a str) -> Self {
        Self { s, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.s[self.pos.min(self.s.len())..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn skip_ws_and_commas(&mut self) {
        while self.peek().is_some_and(|c| c.is_whitespace() || c == ',') {
            self.bump();
        }
    }

    fn consume_close(&mut self, close: char) -> bool {
        self.skip_ws();
        if self.peek() == Some(close) {
            self.bump();
            return true;
        }
        false
    }

    fn read_identifier(&mut self) -> String {
        self.skip_ws();
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || matches!(c, '_' | '-' | ':' | '.' | '+') {
                self.bump();
            } else {
                break;
            }
        }
        self.s[start..self.pos].to_string()
    }

    /// Membaca blok berkurawal seimbang mulai dari `open` saat ini.
    /// Mengembalikan isi **di dalam** kurawal terluar (kurawal luar dilepas, kurawal dalam tetap ada).
    fn read_braced_inner(&mut self) -> Result<String, FormatError> {
        let open = self
            .bump()
            .ok_or_else(|| FormatError::parse("BibTeX", "Akhir file tak terduga"))?;
        let close = match open {
            '{' => '}',
            '(' => ')',
            other => {
                return Err(FormatError::parse(
                    "BibTeX",
                    format!("Simbol pembuka tidak sah: '{other}'"),
                ));
            }
        };
        let start = self.pos;
        let mut depth = 1_i32;
        while let Some(c) = self.bump() {
            if is_char_escaped(&self.s.as_bytes()[..self.pos - c.len_utf8()]) {
                continue;
            }
            if c == open {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    let end = self.pos - c.len_utf8();
                    let inner = self.s[start..end].to_string();
                    // Jika open == '(' dan ada kurawal tidak berpasangan di dalamnya, tidak apa-apa selama kurawal `}` bukan penutup.
                    return Ok(inner);
                }
            }
        }
        Err(FormatError::parse(
            "BibTeX",
            "Kurawal `{`/`}` tidak seimbang (ada entri yang tidak ditutup)",
        ))
    }

    fn read_quoted(&mut self) -> Result<String, FormatError> {
        self.bump(); // buang tanda "
        let mut out = String::new();
        let mut brace_depth = 0_i32;
        while let Some(c) = self.bump() {
            if c == '\\' {
                out.push(c);
                if let Some(n) = self.bump() {
                    out.push(n);
                }
                continue;
            }
            if c == '{' {
                brace_depth += 1;
            } else if c == '}' && brace_depth > 0 {
                brace_depth -= 1;
            } else if c == '"' && brace_depth == 0 {
                return Ok(out);
            }
            out.push(c);
        }
        Err(FormatError::parse(
            "BibTeX",
            "String `\"...\"` tidak ditutup dengan benar",
        ))
    }

    fn read_value_part(
        &mut self,
        strings: &HashMap<String, String>,
    ) -> Result<String, FormatError> {
        self.skip_ws();
        match self.peek() {
            Some('{') => {
                let inner = self.read_braced_inner()?;
                Ok(inner.trim_matches('"').to_string())
            }
            Some('"') => Ok(self.read_quoted()?),
            Some('}') | Some(')') | None => Ok(String::new()),
            Some(_) => {
                // Bisa berupa nama makro @string (kunci hingga `#`, `,` atau penutup) atau angka bulan `jan`.
                let start = self.pos;
                while let Some(c) = self.peek() {
                    if c == '#' || c == ',' || c == '}' || c == ')' || c.is_whitespace() {
                        break;
                    }
                    self.bump();
                }
                let tok = self.s[start..self.pos].trim();
                if tok.is_empty() {
                    self.bump(); // lompat karakter asing agar tidak loop selamanya
                    return Ok(String::new());
                }
                let key = tok
                    .trim_matches(|c: char| c == '{' || c == '}')
                    .to_ascii_lowercase();
                if let Some(macro_val) = strings.get(&key) {
                    return Ok(macro_val.clone());
                }
                Ok(tok.to_string())
            }
        }
    }

    fn read_full_value(
        &mut self,
        strings: &HashMap<String, String>,
    ) -> Result<String, FormatError> {
        let mut result = self.read_value_part(strings)?;
        loop {
            self.skip_ws();
            if self.peek() == Some('#') {
                self.bump();
                let next = self.read_value_part(strings)?;
                result.push_str(&next);
            } else {
                break;
            }
        }
        Ok(result)
    }
}

fn is_char_escaped(before: &[u8]) -> bool {
    let mut backslashes = 0_usize;
    for b in before.iter().rev() {
        if *b == b'\\' {
            backslashes += 1;
        } else {
            break;
        }
    }
    backslashes % 2 == 1
}

pub fn parse_bibtex(text: &str) -> Result<Vec<Reference>, FormatError> {
    let mut cur = Cursor::new(text);
    let mut strings: HashMap<String, String> = HashMap::new();
    let mut refs = Vec::new();

    loop {
        // Lompat ke karakter '@' berikutnya (di luar komentar bebas).
        while let Some(c) = cur.peek() {
            if c == '@' {
                break;
            }
            cur.bump();
        }
        if cur.peek().is_none() {
            break;
        }
        cur.bump(); // '@'
        let kind = cur.read_identifier().to_ascii_lowercase();
        cur.skip_ws();
        match kind.as_str() {
            "" => continue,
            "comment" => {
                if matches!(cur.peek(), Some('{') | Some('(')) {
                    // Konsumsi blok kurawal/ kurung seimbang tanpa menghasilkan entri.
                    let _ = cur.read_braced_inner()?;
                } else {
                    // Bentuk @comment baris tanpa kurawal: lewati sampai akhir baris.
                    while let Some(c) = cur.bump() {
                        if c == '\n' {
                            break;
                        }
                    }
                }
            }
            "string" => {
                if !matches!(cur.peek(), Some('{') | Some('(')) {
                    continue;
                }
                let close = if cur.peek() == Some('{') { '}' } else { ')' };
                cur.bump();
                cur.skip_ws();
                let name = cur.read_identifier().to_ascii_lowercase();
                cur.skip_ws();
                if cur.peek() == Some('=') {
                    cur.bump();
                }
                let val = cur.read_full_value(&strings)?;
                if !name.is_empty() {
                    strings.insert(name, clean_bibtex_text(&val, false));
                }
                let _ = cur.consume_close(close);
            }
            "preamble" => {
                if matches!(cur.peek(), Some('{') | Some('(')) {
                    let _ = cur.read_braced_inner()?;
                }
            }
            entry_type => {
                let close = match cur.peek() {
                    Some('{') => {
                        cur.bump();
                        '}'
                    }
                    Some('(') => {
                        cur.bump();
                        ')'
                    }
                    _ => {
                        return Err(FormatError::parse(
                            "BibTeX",
                            format!("Entri @{entry_type} harus dibuka dengan '{{' atau '('"),
                        ));
                    }
                };
                // Baca citekey sampai koma.
                cur.skip_ws();
                let key_start = cur.pos;
                while let Some(c) = cur.peek() {
                    if c == ',' || c == close {
                        break;
                    }
                    cur.bump();
                }
                let citekey_raw = cur.s[key_start..cur.pos].trim().to_string();
                if cur.peek() == Some(',') {
                    cur.bump();
                }

                let mut fields: Vec<(String, String)> = Vec::new();
                loop {
                    cur.skip_ws_and_commas();
                    if cur.peek().is_none() {
                        return Err(FormatError::parse(
                            "BibTeX",
                            format!(
                                "Entri '{citekey_raw}' tidak ditutup `{close}` sampai akhir berkas"
                            ),
                        ));
                    }
                    if cur.peek() == Some(close) || (close == ')' && cur.peek() == Some('}')) {
                        cur.bump();
                        break;
                    }
                    if cur.peek() == Some('}') {
                        cur.bump();
                        break;
                    }
                    // Nama field diambil sampai '=' (aman terhadap karakter non-ASCII).
                    let fstart = cur.pos;
                    while let Some(c) = cur.peek() {
                        if c == '=' || c == close {
                            break;
                        }
                        cur.bump();
                    }
                    let fname = cur.s[fstart..cur.pos].trim().to_ascii_lowercase();
                    if cur.peek() == Some('=') {
                        cur.bump();
                    } else {
                        // Baris kosong/sisa koma — lewati ke baris berikutnya bila bukan penutup.
                        while let Some(c) = cur.bump() {
                            if c == '\n' || c == close {
                                break;
                            }
                        }
                        continue;
                    }
                    let fval = cur.read_full_value(&strings)?;
                    if !fname.is_empty() {
                        fields.push((fname, fval));
                    }
                }

                let mut r = entry_from_fields(entry_type, &citekey_raw, &fields);
                ensure_citekey_nonempty(&mut r);
                refs.push(r);
            }
        }
    }

    Ok(refs)
}

fn bibtex_type_to_item_type(btype: &str, fields: &[(String, String)]) -> ItemType {
    match btype {
        "article" | "articlet" | "jarticle" => ItemType::ArticleJournal,
        "book" | "wholecollection" | "booklet" => {
            if btype == "booklet" {
                ItemType::Document
            } else {
                ItemType::Book
            }
        }
        "incollection" | "inbook" => ItemType::Chapter,
        "inproceedings" | "conference" => ItemType::PaperConference,
        "phdthesis" | "mastersthesis" | "bachelorthesis" | "thesis" => ItemType::Thesis,
        "techreport" | "report" => ItemType::Report,
        "unpublished" | "preprint" => ItemType::Preprint,
        "online" | "www" | "electronic" | "url" => ItemType::Webpage,
        "dataset" | "data" => ItemType::Dataset,
        "software" | "computerprogram" => ItemType::Software,
        "patent" => ItemType::Patent,
        "proceedings" | "collection" | "anthology" => ItemType::Collection,
        "inreference" | "reference" => ItemType::EntryEncyclopedia,
        "inproceedings_poster" => ItemType::PaperConference,
        "article-newspaper" | "newspaper" => ItemType::ArticleNewspaper,
        "manuscript" => ItemType::Manuscript,
        "standard" => ItemType::Standard,
        "map" => ItemType::Map,
        "music" | "audio" => ItemType::Song,
        "video" | "movie" => ItemType::MotionPicture,
        "manual" | "misc" => {
            let _ = fields;
            ItemType::Document
        }
        other => ItemType::from_str_opt(other).unwrap_or(ItemType::Document),
    }
}

fn entry_from_fields(btype: &str, citekey: &str, fields: &[(String, String)]) -> Reference {
    let mut r = Reference {
        item_type: bibtex_type_to_item_type(btype, fields),
        citekey: citekey.trim().to_string(),
        metadata_source: MetadataSource::Bibtex,
        verification_status: VerificationStatus::NeedsReview,
        confidence_score: 65,
        verification_reason: "Diimpor dari berkas BibTeX".to_string(),
        ..Reference::default()
    };

    let mut extra = Map::new();
    extra.insert(
        "bibtex_entry_type".to_string(),
        Value::String(btype.to_string()),
    );
    let mut bib_extra = Map::new();

    // Ambil beberapa kunci sebagai fallback (contoh journaltitle vs journal, number vs issue).
    let find_first = |names: &[&str]| -> Option<&str> {
        for n in names {
            if let Some((_, v)) = fields.iter().find(|(k, _)| k == n) {
                return Some(v.as_str());
            }
        }
        None
    };

    if let Some(t) = find_first(&["title"]) {
        r.title = clean_bibtex_text(t, true);
    }
    if let Some(st) = find_first(&["shorttitle", "short_title"]) {
        let s = clean_bibtex_text(st, true);
        if !s.is_empty() {
            r.short_title = Some(s);
        }
    }
    if let Some(c) = find_first(&[
        "journaltitle",
        "journal",
        "booktitle",
        "eventtitle",
        "publication",
    ]) {
        let cl = find_first(&["journaltitle", "journal"])
            .map(|v| clean_bibtex_text(v, true))
            .filter(|s| !s.is_empty());
        if let Some(jv) = cl {
            r.container_title = jv;
            // Bila ini @inproceedings atau @incollection, simpan juga booktitle di extra bila keduanya ada.
            if r.item_type == ItemType::PaperConference || r.item_type == ItemType::Chapter {
                if let Some((_, bt)) = fields.iter().find(|(k, _)| k == "booktitle") {
                    let btc = clean_bibtex_text(bt, true);
                    if !btc.is_empty() {
                        r.container_title = btc;
                    }
                }
            }
        } else {
            r.container_title = clean_bibtex_text(c, true);
        }
    }
    if let Some(p) = find_first(&["publisher"]) {
        r.publisher = clean_bibtex_text(p, true);
    } else if let Some(sc) = find_first(&["school", "institution"]) {
        r.publisher = clean_bibtex_text(sc, true);
    }
    if let Some(pl) = find_first(&["address", "location"]) {
        r.publisher_place = clean_bibtex_text(pl, true);
    }
    if let Some(v) = find_first(&["volume"]) {
        r.volume = clean_bibtex_text(v, true);
    }
    if let Some(n) = find_first(&["number", "issue"]) {
        r.issue = clean_bibtex_text(n, true);
    }
    if let Some(pg) = find_first(&["pages"]) {
        let cleaned = clean_bibtex_text(pg, true)
            .replace("--", "-")
            .replace('–', "-");
        r.pages = cleaned;
    }
    if let Some(y) = find_first(&["year", "date"]) {
        let clean_y = clean_bibtex_text(y, true);
        r.year = clean_y
            .get(..4)
            .and_then(|p| p.parse::<i32>().ok())
            .or_else(|| extract_year_digits(&clean_y));
        // Bila format biblatex `date = {2024-05-12}`, baca bulan dan hari juga!
        if clean_y.contains('-') {
            let parts: Vec<&str> = clean_y.split('-').collect();
            if parts.len() >= 2 {
                r.month = parts[1]
                    .trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|m| (1..=12).contains(m));
            }
            if parts.len() >= 3 {
                r.day = parts[2]
                    .trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|d| (1..=31).contains(d));
            }
        }
    }
    if let Some(m) = find_first(&["month"]) {
        let clean_m = clean_bibtex_text(m, true).to_ascii_lowercase();
        r.month = parse_month_number(&clean_m);
    }
    if r.day.is_some() && r.month.is_none() {
        r.day = None;
    }
    if let Some(ed) = find_first(&["edition"]) {
        r.edition = clean_bibtex_text(ed, true);
    }
    if let Some(l) = find_first(&["language"]) {
        r.language = clean_bibtex_text(l, true);
    }
    if let Some(a) = find_first(&["abstract"]) {
        r.abstract_text = clean_bibtex_text(a, true);
    }
    if let Some(u) = find_first(&["url"]) {
        r.url = clean_bibtex_text(u, true);
    }
    if let Some(acc) = find_first(&["urldate", "lastchecked", "accessed"]) {
        r.accessed_date = normalize_access_date(&clean_bibtex_text(acc, true));
    }
    if let Some(d) = find_first(&["doi"]) {
        let raw = clean_bibtex_text(d, true);
        r.doi = normalize_doi(&raw).unwrap_or_else(|| raw.trim().to_ascii_lowercase());
    } else if let Some(u) = find_first(&["url"]) {
        if let Some(d) = normalize_doi(u) {
            r.doi = d;
        }
    }
    if let Some(isbn) = find_first(&["isbn"]) {
        let clean_i = clean_bibtex_text(isbn, true);
        r.isbn = normalize_isbn(&clean_i).unwrap_or_else(|| clean_i.replace('-', ""));
    }
    if let Some(issn) = find_first(&["issn"]) {
        r.issn = clean_bibtex_text(issn, true);
    }
    if let Some(eissn) = find_first(&["eissn", "e-issn"]) {
        r.eissn = clean_bibtex_text(eissn, true);
    }
    if let Some(pmid) = find_first(&["pmid"]) {
        r.pmid = clean_bibtex_text(pmid, true);
    }
    if let Some(eprint) = find_first(&["eprint", "eprinttype", "arxiv"]) {
        let ev = clean_bibtex_text(eprint, true);
        let eid = if ev.to_ascii_lowercase().contains("arxiv") || r.item_type == ItemType::Preprint
        {
            sitasirs_id_norm::normalize_arxiv_id(&ev).unwrap_or(ev)
        } else {
            ev
        };
        r.arxiv_id = eid;
    }

    // Penulis: decode aksen LaTeX tanpa menghilangkan kurawal pelindung agar `{World Health Organization}` tetap literal.
    if let Some((_, raw_auth)) = fields.iter().find(|(k, _)| k == "author") {
        let decoded = decode_latex_string(raw_auth);
        for part in split_bibtex_authors(&decoded) {
            let p = parse_bibtex_author(&part);
            let mut a = Author {
                family_name: p.family_name,
                given_name: p.given_name,
                suffix: p.suffix,
                literal_name: p.literal_name,
                is_single_name: p.is_single_name,
                role: AuthorRole::Author,
            };
            if a.literal_name.is_some() {
                a.literal_name = a.literal_name.take().map(|s| strip_outer_braces_text(&s));
            }
            if !a.family_name.is_empty() || a.literal_name.is_some() {
                r.authors.push(a);
            }
        }
    }
    if let Some((_, raw_ed)) = fields.iter().find(|(k, _)| k == "editor") {
        let decoded = decode_latex_string(raw_ed);
        for part in split_bibtex_authors(&decoded) {
            let p = parse_bibtex_author(&part);
            let mut a = Author {
                family_name: p.family_name,
                given_name: p.given_name,
                suffix: p.suffix,
                literal_name: p.literal_name.map(|s| strip_outer_braces_text(&s)),
                is_single_name: p.is_single_name,
                role: AuthorRole::Editor,
            };
            if a.family_name.trim().is_empty() {
                if let Some(lit) = &a.literal_name {
                    a.family_name = lit.clone();
                }
            }
            r.authors.push(a);
        }
    }

    // Tag / keyword
    if let Some((_, kw)) = fields
        .iter()
        .find(|(k, _)| k == "keywords" || k == "keyword")
    {
        for tag in kw.split([',', ';']) {
            let t = clean_bibtex_text(tag, true);
            if !t.is_empty() {
                r.tags.push(t);
            }
        }
    }

    // Field tambahan yang tidak dipetakan disimpan utuh di `bibtex_extra` agar tidak hilang.
    let handled: &[&str] = &[
        "author",
        "editor",
        "title",
        "shorttitle",
        "short_title",
        "journal",
        "journaltitle",
        "booktitle",
        "eventtitle",
        "publication",
        "publisher",
        "school",
        "institution",
        "address",
        "location",
        "volume",
        "number",
        "issue",
        "pages",
        "year",
        "date",
        "month",
        "edition",
        "language",
        "abstract",
        "url",
        "urldate",
        "lastchecked",
        "accessed",
        "doi",
        "isbn",
        "issn",
        "eissn",
        "e-issn",
        "pmid",
        "eprint",
        "eprinttype",
        "arxiv",
        "keywords",
        "keyword",
    ];
    for (k, v) in fields {
        if handled.contains(&k.as_str()) {
            continue;
        }
        let clean_v = clean_bibtex_text(v, true);
        if !clean_v.is_empty() {
            bib_extra.insert(k.clone(), Value::String(clean_v));
        }
    }
    // Genre tesis (Ph.D., S.Pd, dll.) dapat disimpan pada extra tanpa memodifikasi nama penulis.
    extra.insert("bibtex_extra".to_string(), Value::Object(bib_extra));
    r.extra_json = Value::Object(extra).to_string();
    r
}

fn extract_year_digits(s: &str) -> Option<i32> {
    let bytes = s.as_bytes();
    for i in 0..bytes.len().saturating_sub(3) {
        if bytes[i..i + 4].iter().all(u8::is_ascii_digit) {
            return s[i..i + 4].parse::<i32>().ok();
        }
    }
    None
}

fn parse_month_number(s: &str) -> Option<u32> {
    let t = s
        .trim()
        .trim_matches(|c: char| !c.is_ascii_alphanumeric())
        .to_ascii_lowercase();
    if let Ok(m) = t.parse::<u32>() {
        return (1..=12).contains(&m).then_some(m);
    }
    let names = [
        ("jan", 1_u32),
        ("feb", 2),
        ("mar", 3),
        ("apr", 4),
        ("mei", 5),
        ("may", 5),
        ("jun", 6),
        ("jul", 7),
        ("agu", 8),
        ("aug", 8),
        ("sep", 9),
        ("okt", 10),
        ("oct", 10),
        ("nov", 11),
        ("des", 12),
        ("dec", 12),
    ];
    names
        .iter()
        .find(|(n, _)| t.starts_with(n))
        .map(|(_, v)| *v)
}

fn normalize_access_date(raw: &str) -> String {
    let parts: Vec<&str> = raw.trim().split(['-', '/', '.']).collect();
    if parts.len() >= 3
        && parts[0].len() == 4
        && let Ok(year) = parts[0].trim().parse::<i32>()
    {
        let m = parts[1].trim().parse::<u32>().unwrap_or(1).clamp(1, 12);
        let d = parts[2].trim().parse::<u32>().unwrap_or(1).clamp(1, 31);
        return format!("{year:04}-{m:02}-{d:02}");
    }
    raw.trim().to_string()
}

fn strip_outer_braces_text(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && t.starts_with('{') && t.ends_with('}') {
        t[1..t.len() - 1].trim().to_string()
    } else {
        t.to_string()
    }
}

/// Membersihkan string BibTeX dari kurawal pelindung case (`{Indonesia}` -> `Indonesia`),
/// sementara `{World Health Organization}` pada penulis ditangani khusus sebelum fungsi ini dipanggil.
fn clean_bibtex_text(raw: &str, _keep_case: bool) -> String {
    let decoded = decode_latex_string(raw);
    let mut out = String::with_capacity(decoded.len());
    let mut chars = decoded.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '\\' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' | '}' => {}
            other => out.push(other),
        }
    }
    collapse_spaces(&out)
}

fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(c);
            prev_ws = false;
        }
    }
    out.trim().to_string()
}

/// Menerjemahkan aksen dan simbol LaTeX umum menjadi karakter Unicode yang bersih.
pub fn decode_latex_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            if c == '~' {
                out.push(' ');
            } else {
                out.push(c);
            }
            continue;
        }
        // Ada backslash: periksa karakter berikutnya.
        let Some(next) = chars.peek().copied() else {
            out.push('\\');
            break;
        };
        // Aksen pendek tanpa kurawal: \'e, \"u, \`a, \^o, \~n, \=a, \.z
        if matches!(next, '\'' | '`' | '"' | '^' | '~' | '=' | '.') {
            chars.next();
            let mut target = chars.peek().copied();
            let has_open_brace = target == Some('{');
            if has_open_brace {
                chars.next();
                target = chars.peek().copied();
            }
            if let Some(tc) = target {
                chars.next();
                if let Some(mapped) = apply_accent(next, tc) {
                    out.push(mapped);
                } else {
                    out.push(tc);
                }
            }
            if has_open_brace {
                // Konsumsi kurawal penutup opsional } segera setelah huruf.
                if chars.peek() == Some(&'}') {
                    chars.next();
                }
            }
            continue;
        }

        if next == '{' {
            // Kurawal tunggal yang mengelompokkan perintah LaTeX seperti {\'e} — periksa isi dalam grup satu karakter.
            chars.next();
            let inner = collect_until_balanced_close(&mut chars);
            let decoded_inner = decode_latex_string(&inner);
            out.push_str(&decoded_inner);
            continue;
        }

        // Perintah berbasis nama (\ss, \c{c}, \LaTeX, \& dsb.)
        if next.is_ascii_alphabetic() {
            let mut cmd = String::new();
            while let Some(&nc) = chars.peek() {
                if nc.is_ascii_alphabetic() || nc == '@' {
                    cmd.push(nc);
                    chars.next();
                } else {
                    break;
                }
            }
            // Bila diikuti kurawal langsung (\c{c}, \ss{}, \LaTeX{}), konsumsi isinya bila perintah berargumen.
            let mut brace_arg: Option<String> = None;
            if chars.peek() == Some(&'{')
                && matches!(cmd.as_str(), "c" | "k" | "H" | "b" | "d" | "r" | "u" | "v")
            {
                chars.next();
                let mut arg = String::new();
                while let Some(ac) = chars.next() {
                    if ac == '}' {
                        break;
                    }
                    arg.push(ac);
                }
                brace_arg = Some(arg);
            }
            match cmd.as_str() {
                "ss" => out.push('ß'),
                "SS" => out.push('ß'),
                "ae" => out.push('æ'),
                "AE" => out.push('Æ'),
                "oe" => out.push('œ'),
                "OE" => out.push('Œ'),
                "aa" => out.push('å'),
                "AA" => out.push('Å'),
                "o" => out.push('ø'),
                "O" => out.push('Ø'),
                "l" => out.push('ł'),
                "L" => out.push('Ł'),
                "LaTeX" => out.push_str("LaTeX"),
                "TeX" => out.push_str("TeX"),
                "c" => {
                    if let Some(arg) = brace_arg {
                        for ch in arg.chars() {
                            out.push(apply_cedilla(ch));
                        }
                    } else {
                        while chars.peek().is_some_and(|ch| ch.is_whitespace()) {
                            chars.next();
                        }
                        if let Some(ch) = chars.next() {
                            out.push(apply_cedilla(ch));
                        }
                    }
                }
                "textendash" | "endash" => out.push('–'),
                "textemdash" | "emdash" => out.push('—'),
                "textquotesingle" => out.push('\''),
                "textquotedblleft" | "textquotedblright" => out.push('"'),
                _ => {
                    // Perintah tak dikenal dibiarkan sebagai teks huruf (hilangkan backslash format LaTeX bila simpel).
                    if matches!(
                        cmd.as_str(),
                        "emph" | "textit" | "textbf" | "text" | "mathrm"
                    ) {
                        // perintah gaya font — isi kurawal akan dibaca otomatis di iterasi berikutnya.
                    } else if !cmd.is_empty() {
                        out.push_str(&cmd);
                    }
                }
            }
            continue;
        }

        // Simbol non-huruf: \& \% \$ \# \_ \{ \} \~ dsb.
        chars.next();
        match next {
            '&' => out.push('&'),
            '%' => out.push('%'),
            '$' => out.push('$'),
            '#' => out.push('#'),
            '_' => out.push('_'),
            '{' => out.push('{'),
            '}' => out.push('}'),
            '-' => {
                // -- menjadi en-dash kecuali pages (pages direplace lagi oleh pemanggilnya, jadi aman).
                if chars.peek() == Some(&'-') {
                    chars.next();
                    out.push('—');
                } else {
                    out.push('–');
                }
            }
            other => out.push(other),
        }
    }
    out
}

fn collect_until_balanced_close<I: Iterator<Item = char>>(iter: &mut I) -> String {
    let mut s = String::new();
    let mut depth = 1_i32;
    while let Some(c) = iter.next() {
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 {
                return s;
            }
        }
        s.push(c);
    }
    s
}

fn apply_cedilla(ch: char) -> char {
    match ch {
        'c' => 'ç',
        'C' => 'Ç',
        other => other,
    }
}

fn apply_accent(accent: char, base: char) -> Option<char> {
    let mapped = match (accent, base) {
        ('\'', 'a') => 'á',
        ('\'', 'A') => 'Á',
        ('\'', 'e') => 'é',
        ('\'', 'E') => 'É',
        ('\'', 'i') => 'í',
        ('\'', 'I') => 'Í',
        ('\'', 'o') => 'ó',
        ('\'', 'O') => 'Ó',
        ('\'', 'u') => 'ú',
        ('\'', 'U') => 'Ú',
        ('\'', 'y') => 'ý',
        ('\'', 'c') => 'ć',
        ('\'', 'n') => 'ń',
        ('\'', 's') => 'ś',
        ('\'', 'z') => 'ź',
        ('`', 'a') => 'à',
        ('`', 'A') => 'À',
        ('`', 'e') => 'è',
        ('`', 'E') => 'È',
        ('`', 'i') => 'ì',
        ('`', 'o') => 'ò',
        ('`', 'u') => 'ù',
        ('"', 'a') => 'ä',
        ('"', 'A') => 'Ä',
        ('"', 'e') => 'ë',
        ('"', 'E') => 'Ë',
        ('"', 'i') => 'ï',
        ('"', 'I') => 'Ï',
        ('"', 'o') => 'ö',
        ('"', 'O') => 'Ö',
        ('"', 'u') => 'ü',
        ('"', 'U') => 'Ü',
        ('"', 'y') => 'ÿ',
        ('^', 'a') => 'â',
        ('^', 'A') => 'Â',
        ('^', 'e') => 'ê',
        ('^', 'E') => 'Ê',
        ('^', 'i') => 'î',
        ('^', 'o') => 'ô',
        ('^', 'O') => 'Ô',
        ('^', 'u') => 'û',
        ('^', 'U') => 'Û',
        ('~', 'a') => 'ã',
        ('~', 'A') => 'Ã',
        ('~', 'n') => 'ñ',
        ('~', 'N') => 'Ñ',
        ('~', 'o') => 'õ',
        ('~', 'O') => 'Õ',
        ('~', 'i') => 'ĩ',
        ('=', 'a') => 'ā',
        ('=', 'A') => 'Ā',
        ('=', 'e') => 'ē',
        ('=', 'o') => 'ō',
        ('=', 'i') => 'ī',
        ('=', 'u') => 'ū',
        ('.', 'z') => 'ż',
        ('.', 'Z') => 'Ż',
        ('.', 'c') => 'ċ',
        _ => return None,
    };
    Some(mapped)
}

// ---------------------------------------------------------------------------
// Serializer BibTeX
// ---------------------------------------------------------------------------

/// Menulis string sebagai grup berkurawal BibTeX aman (seimbang).
///
/// Dua masalah nyata pada data dunia nyata ditangani di sini:
/// 1. **Kurung kurawal tak seimbang** di dalam nilai membuat grup berakhir lebih awal sehingga
///    berkas `.bib` gagal diparse (BibTeX klasik menghitung setiap `{`/`}` tanpa menghormati `\{`).
///    Karena kurung di dalam nilai hanya berfungsi sebagai pelindung kapitalisasi, kurung
///    **berlebih** dibuang agar hasil selalu seimbang untuk semua parser.
/// 2. **Karakter kendali ASCII** (mis. sisa ekstraksi PDF) dibuang; `\n` dan `\t` dipertahankan
///    karena legal di dalam grup kurawal.
pub fn format_bibtex_field_value(value: &str) -> String {
    let mut depth: i32 = 0;
    for c in value.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
    }
    let mut out = String::with_capacity(value.len() + 2);
    out.push('{');
    if depth > 0 {
        // Kelebihan `{`: buang mulai dari kanan agar awalan yang bermakna tetap utuh.
        let mut surplus = depth;
        let kept: Vec<char> = value
            .chars()
            .filter(|c| !is_illegal_bibtex_control(*c))
            .collect();
        let mut body: Vec<char> = Vec::with_capacity(kept.len());
        for c in kept.iter().rev() {
            if *c == '{' && surplus > 0 {
                surplus -= 1;
            } else {
                body.push(*c);
            }
        }
        body.reverse();
        out.extend(body);
    } else {
        // Seimbang atau kelebihan `}`: buang `}` berlebih mulai dari kiri.
        let mut deficit = -depth;
        for c in value.chars().filter(|c| !is_illegal_bibtex_control(*c)) {
            if c == '}' && deficit > 0 {
                deficit -= 1;
            } else {
                out.push(c);
            }
        }
    }
    out.push('}');
    out
}

/// Karakter kendali ASCII yang tidak boleh muncul di dalam nilai field BibTeX.
fn is_illegal_bibtex_control(c: char) -> bool {
    c.is_control() && c != '\n' && c != '\t'
}

/// Melindungi akronim/kata kunci sensitif huruf kapital (`Indonesia`, `COVID-19`, `IEEE`) dengan `{...}`
/// menggunakan iterasi `char` aman UTF-8 (tidak pernah memotong di tengah codepoint).
pub fn protect_bibtex_title_case(title: &str) -> String {
    let extra_terms = [
        "Indonesia",
        "Indonesian",
        "Aceh",
        "Jakarta",
        "COVID-19",
        "SARS-CoV-2",
        "BRIN",
    ];
    let mut tokens_out: Vec<String> = Vec::new();
    for token in title.split_whitespace() {
        if token.contains('{') || token.contains('}') {
            tokens_out.push(token.to_string());
            continue;
        }
        // Pisahkan tanda baca non-alnum di kiri dan kanan secara aman melalui slice hasil trim_matches (selalu batas char!).
        let stripped_lead = token.trim_start_matches(|c: char| !c.is_alphanumeric());
        let lead_len = token.len() - stripped_lead.len();
        let core_full = token[lead_len..].trim_end_matches(|c: char| !c.is_alphanumeric());
        let tail_start = lead_len + core_full.len();
        let leading = &token[..lead_len];
        let trailing = &token[tail_start..];

        let is_acronym = {
            let letters: Vec<char> = core_full.chars().filter(|c| c.is_alphabetic()).collect();
            letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase())
        };
        let matches_extra = extra_terms
            .iter()
            .any(|t| t.eq_ignore_ascii_case(core_full));
        if is_acronym || matches_extra {
            tokens_out.push(format!("{leading}{{{core_full}}}{trailing}"));
        } else {
            tokens_out.push(token.to_string());
        }
    }
    tokens_out.join(" ")
}

fn format_bibtex_authors(r: &Reference) -> String {
    let parts: Vec<String> = r
        .authors
        .iter()
        .filter(|a| a.role == AuthorRole::Author)
        .map(|a| {
            if a.is_single_name || a.literal_name.is_some() {
                let lit = a.literal_name.as_deref().unwrap_or(&a.family_name);
                let lit_clean = lit.trim_matches(|c| c == '{' || c == '}');
                // Satu kata: `Masroni` aman tanpa kurawal; multi kata (nama institusi) diberi kurawal pelindung agar literal!
                if lit_clean.split_whitespace().count() == 1 {
                    lit_clean.to_string()
                } else {
                    format!("{{{lit_clean}}}")
                }
            } else if !a.given_name.trim().is_empty() {
                if a.suffix.trim().is_empty() {
                    format!("{}, {}", a.family_name, a.given_name)
                } else {
                    format!("{}, {}, {}", a.family_name, a.suffix, a.given_name)
                }
            } else {
                a.family_name.clone()
            }
        })
        .filter(|s| !s.is_empty())
        .collect();
    parts.join(" and ")
}

fn map_item_type_to_bibtex(r: &Reference) -> String {
    if let Some(orig) = r.extra_str("bibtex_entry_type") {
        return orig;
    }
    match r.item_type {
        ItemType::ArticleJournal | ItemType::Article | ItemType::ArticleMagazine => {
            "article".to_string()
        }
        ItemType::ArticleNewspaper => "article".to_string(),
        ItemType::Book | ItemType::Collection => "book".to_string(),
        ItemType::Chapter
        | ItemType::Entry
        | ItemType::EntryEncyclopedia
        | ItemType::EntryDictionary => "incollection".to_string(),
        ItemType::PaperConference => "inproceedings".to_string(),
        ItemType::Thesis => "phdthesis".to_string(),
        ItemType::Report | ItemType::Standard => "techreport".to_string(),
        ItemType::Preprint | ItemType::Manuscript => "unpublished".to_string(),
        ItemType::Webpage | ItemType::Post | ItemType::PostWeblog => "online".to_string(),
        ItemType::Dataset => "dataset".to_string(),
        ItemType::Software => "software".to_string(),
        ItemType::Patent => "patent".to_string(),
        _ => "misc".to_string(),
    }
}

pub fn export_bibtex(refs: &[Reference]) -> String {
    let mut out = String::new();
    for r in refs {
        let btype = map_item_type_to_bibtex(r);
        let key = if r.citekey.trim().is_empty() {
            sitasirs_id_norm::generate_citekey(
                "{author}{year}{firstword}",
                &r.first_author_family().into_iter().collect::<Vec<_>>(),
                r.year,
                &r.title,
            )
        } else {
            r.citekey.trim().to_string()
        };
        out.push_str(&format!("@{btype}{{{key},\n"));

        let mut f: Vec<(String, String)> = Vec::new();
        let authors = format_bibtex_authors(r);
        if !authors.is_empty() {
            f.push(("author".to_string(), authors));
        }
        let editors: Vec<String> = r
            .editors_only()
            .into_iter()
            .map(|a| {
                if a.is_single_name || a.literal_name.is_some() {
                    let lit = a
                        .literal_name
                        .as_deref()
                        .unwrap_or(&a.family_name)
                        .trim_matches(|c| c == '{' || c == '}');
                    if lit.split_whitespace().count() == 1 {
                        lit.to_string()
                    } else {
                        format!("{{{lit}}}")
                    }
                } else if !a.given_name.trim().is_empty() {
                    format!("{}, {}", a.family_name, a.given_name)
                } else {
                    a.family_name.clone()
                }
            })
            .collect();
        if !editors.is_empty() {
            f.push(("editor".to_string(), editors.join(" and ")));
        }
        if !r.title.trim().is_empty() {
            f.push(("title".to_string(), protect_bibtex_title_case(&r.title)));
        }
        if let Some(st) = r.short_title.as_ref().filter(|s| !s.trim().is_empty()) {
            f.push(("shorttitle".to_string(), protect_bibtex_title_case(st)));
        }
        if !r.container_title.trim().is_empty() {
            let field = match r.item_type {
                ItemType::Chapter
                | ItemType::Entry
                | ItemType::EntryEncyclopedia
                | ItemType::EntryDictionary => "booktitle",
                ItemType::PaperConference => "booktitle",
                ItemType::Webpage if r.publisher.is_empty() => "website",
                _ => "journal",
            };
            // Hindari menulis `website` karena di luar field klasik — gunakan `journal`/`booktitle` konsisten.
            let field_fixed = if field == "website" { "journal" } else { field };
            f.push((
                field_fixed.to_string(),
                protect_bibtex_title_case(&r.container_title),
            ));
        }
        if !r.publisher.trim().is_empty() {
            let pf = if r.item_type == ItemType::Thesis {
                "school"
            } else {
                "publisher"
            };
            f.push((pf.to_string(), r.publisher.clone()));
        }
        if !r.publisher_place.trim().is_empty() {
            f.push(("address".to_string(), r.publisher_place.clone()));
        }
        if !r.volume.trim().is_empty() {
            f.push(("volume".to_string(), r.volume.clone()));
        }
        if !r.issue.trim().is_empty() {
            f.push(("number".to_string(), r.issue.clone()));
        }
        if !r.pages.trim().is_empty() {
            let bp = r
                .pages
                .replace('–', "-")
                .replace("---", "-")
                .replace("--", "-")
                .replace('-', "--");
            f.push(("pages".to_string(), bp));
        }
        if let Some(y) = r.year {
            f.push(("year".to_string(), y.to_string()));
        }
        if let Some(m) = r.month.filter(|m| (1..=12).contains(m)) {
            f.push(("month".to_string(), m.to_string()));
        }
        if !r.edition.trim().is_empty() {
            f.push(("edition".to_string(), r.edition.clone()));
        }
        if !r.language.trim().is_empty() {
            f.push(("language".to_string(), r.language.clone()));
        }
        if !r.doi.trim().is_empty() {
            f.push(("doi".to_string(), r.doi.clone()));
        }
        if !r.isbn.trim().is_empty() {
            f.push(("isbn".to_string(), r.isbn.clone()));
        }
        if !r.issn.trim().is_empty() {
            f.push(("issn".to_string(), r.issn.clone()));
        }
        if !r.eissn.trim().is_empty() {
            f.push(("eissn".to_string(), r.eissn.clone()));
        }
        if !r.pmid.trim().is_empty() {
            f.push(("pmid".to_string(), r.pmid.clone()));
        }
        if !r.arxiv_id.trim().is_empty() {
            f.push(("eprint".to_string(), r.arxiv_id.clone()));
        }
        if !r.url.trim().is_empty() {
            f.push(("url".to_string(), r.url.clone()));
        }
        if !r.accessed_date.trim().is_empty() {
            f.push(("urldate".to_string(), r.accessed_date.clone()));
        }
        if !r.abstract_text.trim().is_empty() {
            f.push(("abstract".to_string(), r.abstract_text.clone()));
        }
        if !r.tags.is_empty() {
            f.push(("keywords".to_string(), r.tags.join(", ")));
        }

        let extra_map = r.extra_map();
        if let Some(obj) = extra_map.get("bibtex_extra").and_then(Value::as_object) {
            for (k, v) in obj {
                if f.iter().any(|(existing, _)| existing == k) {
                    continue;
                }
                if let Some(s) = v.as_str() {
                    f.push((k.clone(), s.to_string()));
                }
            }
        }

        for (k, v) in f {
            out.push_str(&format!("  {k} = {},\n", format_bibtex_field_value(&v)));
        }
        out.push_str("}\n\n");
    }
    out
}
