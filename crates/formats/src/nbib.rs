//! Impor & ekspor format PubMed / MEDLINE (`.nbib`) — tag `AB  -`, `FAU -`, `LID -`, continuation 6 spasi.

use serde_json::Value;
use sitasirs_core_model::{
    Author, AuthorRole, ItemType, MetadataSource, Reference, VerificationStatus,
};
use sitasirs_id_norm::{normalize_doi, normalize_issn};

use crate::{FormatError, ensure_citekey_nonempty};

pub fn parse_nbib(text: &str) -> Result<Vec<Reference>, FormatError> {
    let normalized = text.replace("\r\n", "\n");
    let mut records: Vec<Vec<(String, String)>> = Vec::new();
    let mut cur: Vec<(String, String)> = Vec::new();

    for line in normalized.lines() {
        if line.trim().is_empty() {
            if cur.iter().any(|(t, _)| t == "PMID" || t == "TI") {
                records.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
            continue;
        }
        if line.starts_with("      ") {
            if let Some((_, v)) = cur.last_mut() {
                let part = line.trim();
                // Tidak menambah spasi bila perlu (PubMed wrap selalu per kata).
                if !v.is_empty() {
                    v.push(' ');
                }
                v.push_str(part);
            }
            continue;
        }
        if let Some(prefix) = line.get(..4) {
            let tag_trim = prefix.trim();
            if !tag_trim.is_empty()
                && tag_trim
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            {
                let val = line
                    .get(4..)
                    .unwrap_or("")
                    .trim_start_matches([' ', '-'])
                    .trim()
                    .to_string();
                cur.push((tag_trim.to_string(), val));
            }
        }
    }
    if !cur.is_empty() {
        records.push(cur);
    }

    let mut out = Vec::with_capacity(records.len());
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

fn record_to_ref(rec: &[(String, String)]) -> Reference {
    let mut r = Reference {
        item_type: ItemType::ArticleJournal,
        metadata_source: MetadataSource::Nbib,
        verification_status: VerificationStatus::NeedsReview,
        confidence_score: 82,
        verification_reason: "Diimpor dari rekaman PubMed (.nbib)".to_string(),
        ..Reference::default()
    };
    let mut pmid = String::new();
    let mut pmcid = String::new();
    let mut mesh: Vec<String> = Vec::new();
    let mut ptype: Vec<String> = Vec::new();
    let mut has_fau = false;

    for (tag, v) in rec {
        match tag.as_str() {
            "PMID" => {
                pmid = v.trim().to_string();
                if r.pmid.is_empty() {
                    r.pmid = pmid.clone();
                }
            }
            "TI" => r.title = v.trim_end_matches('.').trim().to_string(),
            "JT" => {
                if r.container_title.is_empty() {
                    r.container_title = v.trim_end_matches('.').to_string();
                }
            }
            "TA" => {
                if r.container_title.is_empty() {
                    r.container_title = v.trim_end_matches('.').to_string();
                }
            }
            "VI" => r.volume = v.trim().to_string(),
            "IP" => r.issue = v.trim().to_string(),
            "PG" => r.pages = v.trim().replace('–', "-"),
            "AB" => {
                if !r.abstract_text.is_empty() {
                    r.abstract_text.push('\n');
                }
                r.abstract_text.push_str(v);
            }
            "DP" => {
                let parts: Vec<&str> = v.split_whitespace().collect();
                if let Some(y) = parts.first().and_then(|y| y.parse::<i32>().ok()) {
                    r.year = Some(y);
                }
                if let Some(mtok) = parts.get(1) {
                    let first_m = mtok.split('-').next().unwrap_or(mtok);
                    r.month = parse_month_name(first_m);
                }
                if let Some(dtok) = parts.get(2) {
                    r.day = dtok
                        .trim_matches(|c: char| !c.is_ascii_digit())
                        .parse::<u32>()
                        .ok()
                        .filter(|d| (1..=31).contains(d));
                }
            }
            "IS" => {
                if let Some(issn) = normalize_issn(v) {
                    if r.issn.is_empty() {
                        r.issn = issn;
                    }
                }
            }
            "FAU" => {
                has_fau = true;
                // Format FAU PubMed selalu `Last, First Middle`
                let mut a = author_from_pubmed_name(v);
                a.role = AuthorRole::Author;
                if !r
                    .authors
                    .iter()
                    .any(|ex| ex.family_name == a.family_name && ex.given_name == a.given_name)
                {
                    r.authors.push(a);
                }
            }
            "AU" => {
                if !has_fau {
                    // Fallback bila FAU tidak tersedia: gunakan AU, hindari duplikat yang sudah dipush.
                    let a = author_from_pubmed_name(v);
                    if !r
                        .authors
                        .iter()
                        .any(|ex| ex.family_name.eq_ignore_ascii_case(&a.family_name))
                    {
                        r.authors.push(a);
                    }
                }
            }
            "ED" => {
                let mut a = author_from_pubmed_name(v);
                a.role = AuthorRole::Editor;
                r.authors.push(a);
            }
            "LID" | "AID" => {
                if v.contains("[doi]") || v.to_ascii_lowercase().starts_with("10.") {
                    if let Some(d) = normalize_doi(v) {
                        if r.doi.is_empty() {
                            r.doi = d;
                        }
                    }
                } else if v.starts_with("PMC") {
                    pmcid = v.trim().to_string();
                } else if !v.contains('[') {
                    if r.url.is_empty() {
                        r.url = v.trim().to_string();
                    }
                }
            }
            "PL" => {
                if r.publisher_place.is_empty() {
                    r.publisher_place = v.trim().to_string();
                }
            }
            "LA" => {
                if r.language.is_empty() {
                    r.language = v.trim().to_string();
                }
            }
            "MH" | "OT" => {
                let clean = v.split('/').next().unwrap_or(v).trim();
                if !clean.is_empty() && !mesh.iter().any(|m| m == clean) {
                    mesh.push(clean.to_string());
                }
            }
            "PT" => ptype.push(v.trim().to_string()),
            _ => {}
        }
    }

    r.tags = mesh;
    let is_review = ptype.iter().any(|t| t.eq_ignore_ascii_case("Review"));
    if ptype
        .iter()
        .any(|t| t.contains("Book") || t.contains("Monograph"))
    {
        r.item_type = ItemType::Book;
    } else if ptype.iter().any(|t| t.contains("Preprint")) {
        r.item_type = ItemType::Preprint;
    } else {
        let _ = is_review;
        r.item_type = ItemType::ArticleJournal;
    }
    if r.url.is_empty() && !r.pmid.trim().is_empty() {
        r.url = format!("https://pubmed.ncbi.nlm.nih.gov/{}/", r.pmid.trim());
    }
    let mut extra = serde_json::Map::new();
    if !pmcid.is_empty() {
        extra.insert("pmcid".to_string(), Value::String(pmcid));
    }
    if !ptype.is_empty() {
        extra.insert(
            "publication_types".to_string(),
            Value::Array(ptype.into_iter().map(Value::String).collect()),
        );
    }
    r.extra_json = Value::Object(extra).to_string();
    r
}

fn parse_month_name(s: &str) -> Option<u32> {
    let s = s.trim().to_ascii_lowercase();
    let names = [
        ("jan", 1_u32),
        ("feb", 2),
        ("mar", 3),
        ("apr", 4),
        ("may", 5),
        ("jun", 6),
        ("jul", 7),
        ("aug", 8),
        ("sep", 9),
        ("oct", 10),
        ("nov", 11),
        ("dec", 12),
    ];
    names
        .iter()
        .find(|(n, _)| s.starts_with(n))
        .map(|(_, v)| *v)
}

fn author_from_pubmed_name(raw: &str) -> Author {
    let v = raw.trim().trim_end_matches('.').trim();
    if let Some((family, given)) = v.split_once(',') {
        let fam = family.trim().to_string();
        let giv = given.trim().to_string();
        let is_single = giv.is_empty();
        let mut a = Author::person(&fam, &giv);
        a.is_single_name = is_single;
        return a;
    }
    Author::literal(v)
}

pub fn export_nbib(refs: &[Reference]) -> String {
    let mut out = String::new();
    for (idx, r) in refs.iter().enumerate() {
        let pmid = if r.pmid.trim().is_empty() {
            format!("LOCAL{}", idx + 1)
        } else {
            r.pmid.trim().to_string()
        };
        push_nbib_line(&mut out, "PMID", &pmid);
        if !r.doi.trim().is_empty() {
            push_nbib_line(&mut out, "LID", &format!("{} [doi]", r.doi.trim()));
            push_nbib_line(&mut out, "AID", &format!("{} [doi]", r.doi.trim()));
        }
        let issn = if r.issn.trim().is_empty() {
            &r.eissn
        } else {
            &r.issn
        };
        if !issn.trim().is_empty() {
            push_nbib_line(&mut out, "IS", issn.trim());
        }
        if let Some(y) = r.year {
            let ds = match r.month {
                Some(m) if (1..=12).contains(&m) => {
                    const NAMES: [&str; 12] = [
                        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                        "Nov", "Dec",
                    ];
                    let mn = NAMES[(m - 1) as usize];
                    match r.day.filter(|d| (1..=31).contains(d)) {
                        Some(d) => format!("{y:04} {mn} {d}"),
                        None => format!("{y:04} {mn}"),
                    }
                }
                _ => format!("{y:04}"),
            };
            push_nbib_line(&mut out, "DP", &ds);
        }
        if !r.title.trim().is_empty() {
            let t = clean_one(&r.title);
            let t_final = if t.ends_with('.') { t } else { format!("{t}.") };
            push_nbib_line(&mut out, "TI", &t_final);
        }
        for a in r.authors_only() {
            if a.is_single_name || a.literal_name.is_some() {
                let lit = a.literal_name.as_deref().unwrap_or(&a.family_name);
                push_nbib_line(&mut out, "AU", lit);
                push_nbib_line(&mut out, "FAU", lit);
            } else {
                let giv_initials = initials_of(&a.given_name);
                push_nbib_line(
                    &mut out,
                    "AU",
                    &format!("{} {}", a.family_name, giv_initials).trim(),
                );
                let full = if a.given_name.trim().is_empty() {
                    a.family_name.clone()
                } else {
                    format!("{}, {}", a.family_name, a.given_name)
                };
                push_nbib_line(&mut out, "FAU", &full);
            }
        }
        if !r.abstract_text.trim().is_empty() {
            push_nbib_line(&mut out, "AB", &r.abstract_text);
        }
        if !r.volume.trim().is_empty() {
            push_nbib_line(&mut out, "VI", &r.volume);
        }
        if !r.issue.trim().is_empty() {
            push_nbib_line(&mut out, "IP", &r.issue);
        }
        if !r.pages.trim().is_empty() {
            push_nbib_line(&mut out, "PG", &r.pages);
        }
        if !r.container_title.trim().is_empty() {
            push_nbib_line(&mut out, "JT", &r.container_title);
        }
        push_nbib_line(&mut out, "PT", "Journal Article");
        if !r.language.trim().is_empty() {
            push_nbib_line(&mut out, "LA", &r.language);
        }
        for tag in &r.tags {
            push_nbib_line(&mut out, "MH", tag);
        }
        out.push('\n');
    }
    out
}

fn initials_of(given: &str) -> String {
    given
        .split_whitespace()
        .flat_map(|w| w.chars().filter(char::is_ascii_alphabetic))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn clean_one(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn push_nbib_line(out: &mut String, tag: &str, value: &str) {
    let clean = clean_one(value);
    let prefix = format!("{tag:<4}- ");
    // Wrap di sekitar lebar 76 karakter agar mirip PubMed asli, continuation 6 spasi.
    let words: Vec<&str> = clean.split(' ').collect();
    let mut line = String::from(&prefix);
    let mut col = prefix.len();
    for (i, w) in words.iter().enumerate() {
        let add_len = w.len() + usize::from(i > 0);
        if col + add_len > 76 && col > 6 {
            out.push_str(line.trim_end());
            out.push('\n');
            line = String::from("      ");
            line.push_str(w);
            col = 6 + w.len();
        } else {
            if i > 0 {
                line.push(' ');
                col += 1;
            }
            line.push_str(w);
            col += w.len();
        }
    }
    out.push_str(line.trim_end());
    out.push('\n');
}
