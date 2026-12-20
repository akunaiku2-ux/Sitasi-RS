//! Impor & ekspor EndNote Tagged (`.enw` / `.ciw`) — tag `%X`.

use serde_json::Value;
use sitasirs_core_model::{
    Author, AuthorRole, ItemType, MetadataSource, Reference, VerificationStatus,
};
use sitasirs_id_norm::{normalize_doi, normalize_isbn, normalize_issn, parse_person};

use crate::{FormatError, ensure_citekey_nonempty};

fn enw_type_to_item_type(code: &str) -> ItemType {
    match code.trim().to_ascii_lowercase().as_str() {
        "journal article" => ItemType::ArticleJournal,
        "journal article, epub ahead of print" => ItemType::ArticleJournal,
        "newspaper article" => ItemType::ArticleNewspaper,
        "magazine article" => ItemType::ArticleMagazine,
        "book" | "edited book" => ItemType::Book,
        "book section" => ItemType::Chapter,
        "conference proceedings" | "conference paper" => ItemType::PaperConference,
        "thesis" => ItemType::Thesis,
        "report" => ItemType::Report,
        "web page" | "computer program" if code.eq_ignore_ascii_case("computer program") => {
            ItemType::Software
        }
        "web page" => ItemType::Webpage,
        "online database" | "database" => ItemType::Dataset,
        "patent" => ItemType::Patent,
        "manuscript" => ItemType::Manuscript,
        "map" => ItemType::Map,
        "film or broadcast" | "motion picture" => ItemType::MotionPicture,
        "standard" => ItemType::Standard,
        other => ItemType::from_str_opt(other).unwrap_or(ItemType::Document),
    }
}

fn item_type_to_enw(t: ItemType, r: &Reference) -> &'static str {
    if let Some(orig) = r.extra_str("enw0") {
        match orig.as_str() {
            "Journal Article" => return "Journal Article",
            "Book" => return "Book",
            "Book Section" => return "Book Section",
            "Conference Proceedings" => return "Conference Proceedings",
            "Thesis" => return "Thesis",
            "Report" => return "Report",
            "Web Page" => return "Web Page",
            "Newspaper Article" => return "Newspaper Article",
            "Magazine Article" => return "Magazine Article",
            _ => {}
        }
    }
    match t {
        ItemType::ArticleJournal | ItemType::Article => "Journal Article",
        ItemType::ArticleMagazine => "Magazine Article",
        ItemType::ArticleNewspaper => "Newspaper Article",
        ItemType::Book | ItemType::Collection => "Book",
        ItemType::Chapter
        | ItemType::Entry
        | ItemType::EntryEncyclopedia
        | ItemType::EntryDictionary => "Book Section",
        ItemType::PaperConference => "Conference Proceedings",
        ItemType::Thesis => "Thesis",
        ItemType::Report | ItemType::Standard => "Report",
        ItemType::Preprint | ItemType::Manuscript => "Manuscript",
        ItemType::Webpage | ItemType::Post | ItemType::PostWeblog => "Web Page",
        ItemType::Patent => "Patent",
        ItemType::Software => "Computer Program",
        ItemType::Dataset => "Online Database",
        ItemType::Map => "Map",
        _ => "Generic",
    }
}

pub fn parse_enw(text: &str) -> Result<Vec<Reference>, FormatError> {
    let normalized = text.replace("\r\n", "\n");
    let mut groups: Vec<Vec<(char, String)>> = Vec::new();
    let mut cur: Vec<(char, String)> = Vec::new();

    for raw in normalized.lines() {
        let line = raw.trim_start_matches('\u{FEFF}');
        let trimmed = line.trim_end();
        let bytes = trimmed.as_bytes();
        if bytes.len() >= 2 && bytes[0] == b'%' && bytes[1].is_ascii() {
            let ch = bytes[1] as char;
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '@' {
                if ch == '0' {
                    if !cur.is_empty() {
                        groups.push(std::mem::take(&mut cur));
                    }
                }
                let val = trimmed[2..].trim_start().to_string();
                cur.push((ch, val));
                continue;
            }
        }
        // Baris lanjutan (indentasi spasi, umum untuk abstrak multi-paragraf).
        if !line.trim().is_empty() && !cur.is_empty() {
            if let Some((_, last)) = cur.last_mut() {
                last.push(' ');
                last.push_str(line.trim());
            }
        }
    }
    if !cur.is_empty() {
        groups.push(cur);
    }

    let mut out = Vec::with_capacity(groups.len());
    for g in groups {
        if g.iter().all(|(k, v)| *k == '0' && v.is_empty()) {
            continue;
        }
        out.push(group_to_ref(&g));
    }
    for r in &mut out {
        ensure_citekey_nonempty(r);
    }
    Ok(out)
}

fn group_to_ref(g: &[(char, String)]) -> Reference {
    let mut ty = "Generic".to_string();
    if let Some((_, v)) = g.iter().find(|(c, _)| *c == '0') {
        ty = v.clone();
    }
    let mut r = Reference {
        item_type: enw_type_to_item_type(&ty),
        metadata_source: MetadataSource::Endnote,
        verification_status: VerificationStatus::NeedsReview,
        confidence_score: 68,
        verification_reason: "Diimpor dari berkas EndNote Tagged (.enw)".to_string(),
        ..Reference::default()
    };
    let mut extra0 = String::new();
    let mut notes: Vec<String> = Vec::new();
    let mut ed_raws: Vec<String> = Vec::new();

    for (code, val) in g {
        let v = val.trim();
        match code {
            '0' => {
                extra0 = v.to_string();
            }
            'T' => {
                if r.title.is_empty() {
                    r.title = v.to_string();
                }
            }
            'A' => push_enw_person(&mut r.authors, v, AuthorRole::Author),
            'E' => ed_raws.push(v.to_string()),
            'Q' => ed_raws.push(v.to_string()),
            'J' | 'B' => {
                if r.container_title.is_empty() {
                    r.container_title = v.to_string();
                } else if *code == 'B' && r.container_title != v {
                    // Jika J adalah nama jurnal, B biasanya nama buku/prosiding.
                    if r.item_type == ItemType::Chapter || r.item_type == ItemType::PaperConference
                    {
                        r.container_title = v.to_string();
                    }
                }
            }
            'V' => r.volume = v.to_string(),
            'N' => r.issue = v.to_string(),
            'P' => r.pages = v.replace('–', "-"),
            'D' => {
                let year = v.get(..4).and_then(|s| s.parse::<i32>().ok()).or_else(|| {
                    v.split_whitespace()
                        .find_map(|t| (t.len() == 4).then(|| t.parse::<i32>().ok()).flatten())
                });
                r.year = year;
                for month_name in [
                    ("january", 1_u32),
                    ("januari", 1),
                    ("jan", 1),
                    ("february", 2),
                    ("februari", 2),
                    ("feb", 2),
                    ("march", 3),
                    ("maret", 3),
                    ("mar", 3),
                    ("april", 4),
                    ("apr", 4),
                    ("may", 5),
                    ("mei", 5),
                    ("june", 6),
                    ("juni", 6),
                    ("jun", 6),
                    ("july", 7),
                    ("juli", 7),
                    ("jul", 7),
                    ("august", 8),
                    ("agustus", 8),
                    ("aug", 8),
                    ("september", 9),
                    ("sep", 9),
                    ("october", 10),
                    ("oktober", 10),
                    ("oct", 10),
                    ("november", 11),
                    ("nov", 11),
                    ("december", 12),
                    ("desember", 12),
                    ("dec", 12),
                ] {
                    if v.to_ascii_lowercase().contains(month_name.0) {
                        r.month = Some(month_name.1);
                        break;
                    }
                }
            }
            '@' => {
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
            'R' => {
                r.doi = normalize_doi(v).unwrap_or_else(|| v.trim().to_ascii_lowercase());
            }
            'U' => {
                if r.url.is_empty() {
                    r.url = v.to_string();
                }
            }
            'X' => {
                if !r.abstract_text.is_empty() {
                    r.abstract_text.push('\n');
                }
                r.abstract_text.push_str(v);
            }
            'K' => {
                for t in v
                    .split([',', ';', '\n'])
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    if !r.tags.iter().any(|x| x == t) {
                        r.tags.push(t.to_string());
                    }
                }
            }
            'I' => r.publisher = v.to_string(),
            'C' => r.publisher_place = v.to_string(),
            'L' => r.set_extra_str("call_number", v),
            'Y' | 'G' | 'Z' => {
                // %Y = diterjemahkan, %G = bahasa (bisa juga %G di EndNote), %Z = bahasa asli
                if *code == 'G' || *code == 'Z' {
                    r.language = v.to_string();
                } else {
                    notes.push(format!("%{code}: {v}"));
                }
            }
            _ => {
                if *code != '0' {
                    notes.push(format!("%{code} {v}"));
                }
            }
        }
    }

    for er in ed_raws {
        push_enw_person(&mut r.authors, &er, AuthorRole::Editor);
    }

    let mut extra = serde_json::Map::new();
    extra.insert("enw0".to_string(), Value::String(extra0));
    extra.insert(
        "enw_extra".to_string(),
        Value::Object(serde_json::Map::from_iter([(
            "notes".to_string(),
            Value::Array(notes.into_iter().map(Value::String).collect()),
        )])),
    );
    r.extra_json = Value::Object(extra).to_string();
    r
}

fn push_enw_person(out: &mut Vec<Author>, raw: &str, role: AuthorRole) {
    for seg in raw.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        // EndNote menulis `Last, First` per baris %A.
        let p = parse_person(seg);
        let mut fam = p.family_name;
        let lit = p.literal_name;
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
        a.is_single_name = p.is_single_name;
        a.role = role;
        if !out.iter().any(|ex| ex.role == role && ex == &a) {
            out.push(a);
        }
    }
}

pub fn export_enw(refs: &[Reference]) -> String {
    let mut out = String::new();
    for r in refs {
        out.push_str(&format!("%0 {}\n", item_type_to_enw(r.item_type, r)));
        for a in r.authors_only() {
            push_enw_author_line(&mut out, 'A', a);
        }
        for e in r.editors_only() {
            push_enw_author_line(&mut out, 'E', e);
        }
        if !r.title.trim().is_empty() {
            out.push_str(&format!("%T {}\n", clean_line(&r.title)));
        }
        if !r.container_title.trim().is_empty() {
            let tag =
                if r.item_type == ItemType::Chapter || r.item_type == ItemType::PaperConference {
                    'B'
                } else {
                    'J'
                };
            out.push_str(&format!("%{tag} {}\n", clean_line(&r.container_title)));
        }
        if !r.volume.trim().is_empty() {
            out.push_str(&format!("%V {}\n", clean_line(&r.volume)));
        }
        if !r.issue.trim().is_empty() {
            out.push_str(&format!("%N {}\n", clean_line(&r.issue)));
        }
        if !r.pages.trim().is_empty() {
            out.push_str(&format!("%P {}\n", clean_line(&r.pages)));
        }
        if let Some(y) = r.year {
            out.push_str(&format!("%D {y}\n"));
        }
        if !r.issn.trim().is_empty() {
            out.push_str(&format!("%@ {}\n", clean_line(&r.issn)));
        }
        if !r.isbn.trim().is_empty() {
            out.push_str(&format!("%@ {}\n", clean_line(&r.isbn)));
        }
        if !r.doi.trim().is_empty() {
            out.push_str(&format!("%R {}\n", clean_line(&r.doi)));
        }
        if !r.url.trim().is_empty() {
            out.push_str(&format!("%U {}\n", clean_line(&r.url)));
        }
        if !r.abstract_text.trim().is_empty() {
            out.push_str(&format!("%X {}\n", clean_line(&r.abstract_text)));
        }
        if !r.tags.is_empty() {
            out.push_str(&format!("%K {}\n", clean_line(&r.tags.join(", "))));
        }
        if !r.publisher.trim().is_empty() {
            out.push_str(&format!("%I {}\n", clean_line(&r.publisher)));
        }
        if !r.publisher_place.trim().is_empty() {
            out.push_str(&format!("%C {}\n", clean_line(&r.publisher_place)));
        }
        if let Some(cn) = r.extra_str("call_number") {
            if !cn.trim().is_empty() {
                out.push_str(&format!("%L {}\n", clean_line(&cn)));
            }
        }
        out.push('\n');
    }
    out
}

fn clean_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn push_enw_author_line(out: &mut String, tag: char, a: &Author) {
    if a.is_single_name || a.literal_name.is_some() {
        let name = a.literal_name.as_deref().unwrap_or(&a.family_name).trim();
        if !name.is_empty() {
            out.push_str(&format!("%{tag} {name}\n"));
        }
    } else if !a.family_name.trim().is_empty() {
        if a.given_name.trim().is_empty() {
            out.push_str(&format!("%{tag} {}\n", clean_line(&a.family_name)));
        } else {
            out.push_str(&format!(
                "%{tag} {}, {}\n",
                clean_line(&a.family_name),
                clean_line(&a.given_name)
            ));
        }
    }
}
