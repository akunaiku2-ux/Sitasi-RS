//! Impor & ekspor RIS (Research Information Systems) — standar Zotero / Mendeley / EndNote.

use serde_json::Value;
use sitasirs_core_model::{
    Author, AuthorRole, ItemType, MetadataSource, Reference, VerificationStatus,
};
use sitasirs_id_norm::{
    extract_isbns, extract_issns, normalize_doi, normalize_isbn, normalize_issn, parse_person,
    split_plain_authors,
};

use crate::{FormatError, ensure_citekey_nonempty};

pub fn parse_ris(text: &str) -> Result<Vec<Reference>, FormatError> {
    // Ganti CRLF menjadi LF untuk keseragaman baris.
    let normalized = text.replace("\r\n", "\n");
    let mut records: Vec<Vec<(String, String)>> = Vec::new();
    let mut current: Vec<(String, String)> = Vec::new();
    let mut last_tag: Option<String> = None;

    for raw_line in normalized.lines() {
        let line = raw_line.trim_end_matches('\u{FEFF}');
        let parsed_tag = parse_tag_line(line);
        let Some((tag, val)) = parsed_tag else {
            // Baris lanjutan (wrapped abstract/title) bila bukan kosong dan sedang dalam record.
            if !line.trim().is_empty() && !current.is_empty() {
                if let Some((_, v)) = current.last_mut() {
                    if tag_is_continuation_friendly(last_tag.as_deref()) {
                        if !v.ends_with(' ') {
                            v.push(' ');
                        }
                        v.push_str(line.trim());
                    }
                }
            }
            continue;
        };

        if tag == "TY" {
            if !current.is_empty() {
                records.push(std::mem::take(&mut current));
            }
        }
        if tag == "ER" {
            records.push(std::mem::take(&mut current));
            last_tag = None;
            continue;
        }
        current.push((tag.clone(), val));
        last_tag = Some(tag);
    }
    if !current.is_empty() {
        records.push(current);
    }

    let mut out = Vec::new();
    for rec in records {
        if rec.is_empty() {
            continue;
        }
        out.push(record_to_ref(&rec));
    }
    for r in &mut out {
        ensure_citekey_nonempty(r);
    }
    Ok(out)
}

fn tag_is_continuation_friendly(tag: Option<&str>) -> bool {
    matches!(tag, Some("AB" | "TI" | "T1" | "N1" | "JO" | "JF" | "T2"))
}

fn parse_tag_line(line: &str) -> Option<(String, String)> {
    if line.trim().is_empty() {
        return None;
    }
    let trimmed = line.trim_start();
    if trimmed.len() < 3 {
        return None;
    }
    let tag_part: String = trimmed.chars().take(2).collect();
    if !tag_part.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let after_tag = &trimmed[2..];
    // Pola standar: "XX  - isi" atau "XX - isi".
    if let Some(pos) = after_tag.find('-') {
        // Pastikan hanya spasi di antara tag dan '-' (maksimal beberapa spasi/tab).
        let between = &after_tag[..pos];
        if between.len() > 6 || !between.chars().all(|c| c == ' ' || c == '\t') {
            return None;
        }
        let val = after_tag[pos + 1..].trim();
        return Some((tag_part.to_ascii_uppercase(), val.to_string()));
    }
    None
}

fn ris_type_to_item_type(code: &str) -> ItemType {
    match code.trim().to_ascii_uppercase().as_str() {
        "JOUR" | "JFULL" | "ABST" => ItemType::ArticleJournal,
        "MGZN" => ItemType::ArticleMagazine,
        "NEWS" => ItemType::ArticleNewspaper,
        "BOOK" | "WHOLE" => ItemType::Book,
        "CHAP" | "CHAPTER" => ItemType::Chapter,
        "CONF" | "CPAPER" => ItemType::PaperConference,
        "THES" => ItemType::Thesis,
        "RPRT" | "STAN" => {
            if code.eq_ignore_ascii_case("STAN") {
                ItemType::Standard
            } else {
                ItemType::Report
            }
        }
        "ELEC" | "WEB" | "ICOMM" => ItemType::Webpage,
        "UNPB" | "WORK" | "GEN" => {
            if code.eq_ignore_ascii_case("UNPB") {
                ItemType::Preprint
            } else {
                ItemType::Document
            }
        }
        "PAT" => ItemType::Patent,
        "COMP" => ItemType::Software,
        "DATA" => ItemType::Dataset,
        "MAP" => ItemType::Map,
        "SOUND" => ItemType::Song,
        "MPCT" | "VIDEO" => ItemType::MotionPicture,
        "ART" => ItemType::Graphic,
        "CASE" => ItemType::LegalCase,
        "BILL" | "STAT" => ItemType::Legislation,
        _ => ItemType::from_str_opt(code).unwrap_or(ItemType::Document),
    }
}

fn item_type_to_ris(t: ItemType, r: &Reference) -> &'static str {
    if let Some(orig) = r.extra_str("ris_ty") {
        match orig.as_str() {
            "JOUR" => return "JOUR",
            "BOOK" => return "BOOK",
            "CHAP" => return "CHAP",
            "CONF" => return "CONF",
            "THES" => return "THES",
            "RPRT" => return "RPRT",
            "ELEC" => return "ELEC",
            "MGZN" => return "MGZN",
            "NEWS" => return "NEWS",
            _ => {}
        }
    }
    match t {
        ItemType::ArticleJournal | ItemType::Article => "JOUR",
        ItemType::ArticleMagazine => "MGZN",
        ItemType::ArticleNewspaper => "NEWS",
        ItemType::Book | ItemType::Collection => "BOOK",
        ItemType::Chapter
        | ItemType::Entry
        | ItemType::EntryEncyclopedia
        | ItemType::EntryDictionary => "CHAP",
        ItemType::PaperConference => "CONF",
        ItemType::Thesis => "THES",
        ItemType::Report => "RPRT",
        ItemType::Standard => "STAN",
        ItemType::Preprint | ItemType::Manuscript => "UNPB",
        ItemType::Webpage | ItemType::Post | ItemType::PostWeblog => "ELEC",
        ItemType::Patent => "PAT",
        ItemType::Software => "COMP",
        ItemType::Dataset => "DATA",
        ItemType::Map => "MAP",
        ItemType::Song => "SOUND",
        ItemType::MotionPicture => "MPCT",
        ItemType::Graphic => "ART",
        ItemType::LegalCase => "CASE",
        ItemType::Legislation => "STAT",
        _ => "GEN",
    }
}

fn parse_ris_date(val: &str) -> (Option<i32>, Option<u32>, Option<u32>) {
    let s = val.trim();
    let parts: Vec<&str> = s.split(['/', '-', '.']).collect();
    if !parts.is_empty() && parts[0].len() == 4 {
        let y = parts[0].parse::<i32>().ok();
        let m = parts
            .get(1)
            .and_then(|m| m.trim().parse::<u32>().ok())
            .filter(|m| (1..=12).contains(m));
        let d = parts
            .get(2)
            .and_then(|d| d.trim().parse::<u32>().ok())
            .filter(|d| (1..=31).contains(d));
        return (y, m, d);
    }
    // Format Zotero kadang "2024///" atau "12/05/2024".
    let mut year = None;
    let mut month = None;
    let mut day = None;
    for tok in s
        .split_whitespace()
        .flat_map(|w| w.split(['/', '-', ',', '.']))
    {
        let digits: String = tok.chars().filter(char::is_ascii_digit).collect();
        if digits.len() == 4 {
            year = digits.parse::<i32>().ok();
        } else if digits.len() <= 2 && !digits.is_empty() {
            let n = digits.parse::<u32>().ok().filter(|x| (1..=31).contains(x));
            if n.is_some_and(|v| v <= 12) && month.is_none() {
                month = n;
            } else if day.is_none() {
                day = n;
            }
        }
    }
    (year, month, day)
}

fn record_to_ref(rec: &[(String, String)]) -> Reference {
    let mut ty = "GEN".to_string();
    if let Some((_, v)) = rec.iter().find(|(t, _)| t == "TY") {
        ty = v.trim().to_ascii_uppercase();
    }
    let mut r = Reference {
        item_type: ris_type_to_item_type(&ty),
        metadata_source: MetadataSource::Ris,
        verification_status: VerificationStatus::NeedsReview,
        confidence_score: 68,
        verification_reason: "Diimpor dari berkas RIS".to_string(),
        ..Reference::default()
    };
    let mut extra = serde_json::Map::new();
    extra.insert("ris_ty".to_string(), Value::String(ty));
    let mut ris_notes: Vec<String> = Vec::new();
    let mut ris_urls_pdf: Vec<String> = Vec::new();
    let mut pmcid: Option<String> = None;
    let mut csl_type_hint: Option<String> = None;

    for (tag, val) in rec {
        let v = val.trim();
        if v.is_empty() {
            continue;
        }
        match tag.as_str() {
            "TY" | "ER" => {}
            "TI" | "T1" | "CT" => {
                if r.title.is_empty() {
                    r.title = v.to_string();
                }
            }
            "ST" => {
                r.short_title = Some(v.to_string());
            }
            "T2" | "JO" | "JF" | "JA" | "J2" | "BT" => {
                if r.container_title.is_empty() {
                    r.container_title = v.to_string();
                }
            }
            "AU" | "A1" => {
                push_person(&mut r.authors, v, AuthorRole::Author);
            }
            "A2" | "ED" => {
                push_person(&mut r.authors, v, AuthorRole::Editor);
            }
            "VL" => r.volume = v.to_string(),
            "IS" => r.issue = v.to_string(),
            "SP" => {
                if r.pages.is_empty() {
                    r.pages = v.to_string();
                } else {
                    r.pages = format!("{v}-{}", r.pages);
                }
            }
            "EP" => {
                if r.pages.is_empty() {
                    r.pages = v.to_string();
                } else if let Some(start) = r.pages.split('-').next().map(str::to_string) {
                    r.pages = format!("{start}-{v}");
                }
            }
            "PY" | "Y1" | "Y2" | "DA" => {
                let (y, m, d) = parse_ris_date(v);
                if r.year.is_none() {
                    r.year = y;
                }
                if r.month.is_none() {
                    r.month = m;
                }
                if r.day.is_none() && r.month.is_some() {
                    r.day = d;
                }
            }
            "PB" => {
                if r.publisher.is_empty() {
                    r.publisher = v.to_string();
                }
            }
            "CY" => {
                if r.publisher_place.is_empty() {
                    r.publisher_place = v.to_string();
                }
            }
            "DO" => {
                let clean = v.strip_prefix("https://doi.org/").unwrap_or(v);
                r.doi = normalize_doi(clean).unwrap_or_else(|| clean.trim().to_ascii_lowercase());
            }
            "SN" => {
                if let Some(issn) = normalize_issn(v).or_else(|| crate::normalize_issn_shape(v)) {
                    if r.issn.is_empty() {
                        r.issn = issn;
                    } else if r.eissn.is_empty() {
                        r.eissn = issn;
                    }
                } else if let Some(isbn) = normalize_isbn(v) {
                    r.isbn = isbn;
                }
            }
            "UR" => {
                if r.url.is_empty() {
                    r.url = v.to_string();
                }
            }
            "AB" => {
                if !r.abstract_text.is_empty() {
                    r.abstract_text.push('\n');
                }
                r.abstract_text.push_str(v);
            }
            "KW" => {
                for tag_str in v.split([',', ';']) {
                    let t = tag_str.trim();
                    if !t.is_empty() && !r.tags.iter().any(|x| x == t) {
                        r.tags.push(t.to_string());
                    }
                }
            }
            "LA" => {
                if r.language.is_empty() {
                    r.language = v.to_string();
                }
            }
            "CN" => r.set_extra_str("call_number", v),
            "ID" => {
                if r.citekey.is_empty() {
                    r.citekey = v.to_string();
                }
            }
            "N1" | "N2" => ris_notes.push(v.to_string()),
            "L1" | "L4" | "L3" => {
                ris_urls_pdf.push(v.to_string());
            }
            "M1" | "M3" => {
                // Terkadang kode tipe CSL disimpan di sini; pertahankan di extra sebagai catatan.
                csl_type_hint = Some(v.to_string());
            }
            "C7" => {
                if v.starts_with("PMC") {
                    pmcid = Some(v.to_string());
                }
            }
            _ => {}
        }
    }

    // Ekstrak PMMC/ISBN/ISSN dari daftar pustaka/nomor tambahan bila belum ada.
    for n in &ris_notes {
        if r.issn.is_empty() {
            if let Some(issn) = extract_issns(n).into_iter().next() {
                r.issn = issn;
            }
        }
        if r.isbn.is_empty() {
            if let Some(isbn) = extract_isbns(n).into_iter().next() {
                r.isbn = isbn;
            }
        }
    }
    if let Some(id) = pmcid {
        extra.insert("pmcid".to_string(), Value::String(id));
    }

    extra.insert(
        "ris_extra".to_string(),
        Value::Object(serde_json::Map::from_iter([
            (
                "n1".to_string(),
                Value::Array(ris_notes.into_iter().map(Value::String).collect()),
            ),
            (
                "l1".to_string(),
                Value::Array(ris_urls_pdf.into_iter().map(Value::String).collect()),
            ),
        ])),
    );
    if let Some(t) = csl_type_hint {
        extra.insert("ris_m3".to_string(), Value::String(t));
    }
    r.extra_json = Value::Object(extra).to_string();
    r
}

fn push_person(out: &mut Vec<Author>, raw: &str, role: AuthorRole) {
    // RIS memisahkan satu penulis per baris AU, tapi beberapa exporter menggabungkan dengan `;`.
    for seg in raw.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let candidates = if seg.contains(',') {
            vec![seg.to_string()]
        } else {
            split_plain_authors(seg)
        };
        for c in candidates {
            let p = parse_person(&c);
            let mut fam = p.family_name;
            let mut lit = p.literal_name;
            let is_single = p.is_single_name;
            if is_single && lit.is_none() && !fam.is_empty() {
                // `Masroni` dari parser sudah menangani literal_name; fallback ini aman.
                lit = Some(fam.clone());
            }
            if fam.is_empty() {
                if let Some(l) = &lit {
                    fam = l.clone();
                }
            }
            if fam.is_empty() {
                continue;
            }
            let mut a = Author::person(&fam, &p.given_name);
            a.suffix = p.suffix;
            a.literal_name = lit;
            a.is_single_name = is_single;
            a.role = role;
            // Hindari duplikasi persis.
            let dup = out.iter().any(|ex| ex.role == role && ex == &a);
            if !dup {
                out.push(a);
            }
        }
    }
}

pub fn export_ris(refs: &[Reference]) -> String {
    let mut out = String::new();
    for r in refs {
        out.push_str(&format!("TY  - {}\n", item_type_to_ris(r.item_type, r)));
        for a in r.authors_only() {
            push_ris_author_line(&mut out, "AU", a);
        }
        for e in r.editors_only() {
            push_ris_author_line(&mut out, "A2", e);
        }
        if !r.title.trim().is_empty() {
            push_wrapped_ris(&mut out, "TI", &r.title);
        }
        if !r.container_title.trim().is_empty() {
            out.push_str(&format!("JO  - {}\n", clean_oneline(&r.container_title)));
        }
        if !r.volume.trim().is_empty() {
            out.push_str(&format!("VL  - {}\n", clean_oneline(&r.volume)));
        }
        if !r.issue.trim().is_empty() {
            out.push_str(&format!("IS  - {}\n", clean_oneline(&r.issue)));
        }
        let pages: Vec<&str> = r.pages.split(['-', '–']).collect();
        if !r.pages.trim().is_empty() {
            let p0 = pages.first().copied().unwrap_or("").trim();
            out.push_str(&format!("SP  - {p0}\n"));
            if pages.len() >= 2 {
                let p1 = pages[1].trim();
                out.push_str(&format!("EP  - {p1}\n"));
            }
        }
        if let Some(y) = r.year {
            let ds = match (r.month, r.day) {
                (Some(m), Some(d)) if (1..=12).contains(&m) => format!("{y:04}/{m:02}/{d:02}"),
                (Some(m), None) if (1..=12).contains(&m) => format!("{y:04}/{m:02}"),
                _ => format!("{y:04}"),
            };
            out.push_str(&format!("PY  - {y:04}\n"));
            out.push_str(&format!("DA  - {ds}\n"));
        }
        if !r.publisher.trim().is_empty() {
            out.push_str(&format!("PB  - {}\n", clean_oneline(&r.publisher)));
        }
        if !r.publisher_place.trim().is_empty() {
            out.push_str(&format!("CY  - {}\n", clean_oneline(&r.publisher_place)));
        }
        if !r.doi.trim().is_empty() {
            out.push_str(&format!("DO  - {}\n", clean_oneline(&r.doi)));
        }
        if !r.isbn.trim().is_empty() {
            out.push_str(&format!("SN  - {}\n", clean_oneline(&r.isbn)));
        }
        if !r.issn.trim().is_empty() {
            out.push_str(&format!("SN  - {}\n", clean_oneline(&r.issn)));
        }
        if !r.eissn.trim().is_empty() {
            out.push_str(&format!("SN  - {}\n", clean_oneline(&r.eissn)));
        }
        if !r.url.trim().is_empty() {
            out.push_str(&format!("UR  - {}\n", clean_oneline(&r.url)));
        }
        if !r.language.trim().is_empty() {
            out.push_str(&format!("LA  - {}\n", clean_oneline(&r.language)));
        }
        for tag in &r.tags {
            if !tag.trim().is_empty() {
                out.push_str(&format!("KW  - {}\n", clean_oneline(tag)));
            }
        }
        if !r.abstract_text.trim().is_empty() {
            push_wrapped_ris(&mut out, "AB", &r.abstract_text);
        }
        if let Some(cn) = r.extra_str("call_number") {
            if !cn.trim().is_empty() {
                out.push_str(&format!("CN  - {}\n", clean_oneline(&cn)));
            }
        }
        out.push_str("ER  - \n\n");
    }
    out
}

fn clean_oneline(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn push_ris_author_line(out: &mut String, tag: &str, a: &Author) {
    if a.is_single_name || a.literal_name.is_some() {
        let name = a.literal_name.as_deref().unwrap_or(&a.family_name).trim();
        if !name.is_empty() {
            out.push_str(&format!("{tag}  - {name}\n"));
        }
    } else if !a.family_name.trim().is_empty() {
        if a.given_name.trim().is_empty() {
            out.push_str(&format!("{tag}  - {}\n", clean_oneline(&a.family_name)));
        } else if a.suffix.trim().is_empty() {
            out.push_str(&format!(
                "{tag}  - {}, {}\n",
                clean_oneline(&a.family_name),
                clean_oneline(&a.given_name)
            ));
        } else {
            out.push_str(&format!(
                "{tag}  - {}, {}, {}\n",
                clean_oneline(&a.family_name),
                clean_oneline(&a.given_name),
                clean_oneline(&a.suffix)
            ));
        }
    }
}

fn push_wrapped_ris(out: &mut String, tag: &str, val: &str) {
    // RIS memungkinkan wrap multi-baris dengan indentasi 6 spasi untuk baris lanjutan.
    let clean = val.replace(['\r', '\n'], " ");
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    out.push_str(&format!("{tag}  - {clean}\n"));
}
