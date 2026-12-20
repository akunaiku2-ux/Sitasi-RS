//! Parser respons JSON/XML API resmi menjadi `Reference` model SitasiRS (`core-model`).

use serde_json::Value;
use sitasirs_core_model::{
    Author, AuthorRole, ItemType, MetadataSource, Reference, RetractionStatus, VerificationStatus,
};
use sitasirs_id_norm::{
    clean_author_name, extract_isbns, generate_citekey, normalize_arxiv_id, normalize_doi,
    normalize_isbn, normalize_issn, normalize_pmid, parse_person, title_similarity,
};

use crate::LookupError;
use crate::ojs::{clean_html_text, decode_html_entities};
use crate::xml_util::{SimpleNode, month_name_to_number, parse_xml_tree, parse_ymd_string};

fn fill_citekey(r: &mut Reference) {
    if !r.citekey.trim().is_empty() {
        return;
    }
    let fams: Vec<String> = r
        .authors_only()
        .iter()
        .map(|a| a.display_family())
        .filter(|s| !s.is_empty())
        .collect();
    r.citekey = generate_citekey("{author}{year}{firstword}", &fams, r.year, &r.title);
    if r.citekey.is_empty() {
        r.citekey = "sitasi".to_string();
    }
}

fn crossref_type_to_item_type(t: &str) -> ItemType {
    match t {
        "journal-article" => ItemType::ArticleJournal,
        "proceedings-article" => ItemType::PaperConference,
        "proceedings" => ItemType::Periodical,
        "journal-volume" | "journal-issue" => ItemType::Periodical,
        "book" | "monograph" | "edited-book" | "reference-book" => ItemType::Book,
        "book-chapter" | "book-section" | "book-part" => ItemType::Chapter,
        "book-set" => ItemType::Collection,
        "dataset" => ItemType::Dataset,
        "dissertation" => ItemType::Thesis,
        "report" | "report-series" => ItemType::Report,
        "posted-content" => ItemType::Preprint,
        "standard" => ItemType::Standard,
        _ => ItemType::ArticleJournal,
    }
}

fn author_from_json_entry(v: &Value, role: AuthorRole) -> Option<Author> {
    if let Some(lit) = v
        .get("literal")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let mut a = Author::literal(lit);
        a.role = role;
        return Some(a);
    }
    let name_field = v
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let family = v
        .get("family")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let given = v
        .get("given")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if family.is_empty() && given.is_empty() {
        if let Some(n) = name_field {
            let c = clean_author_name(n);
            let mut a = if c.person.is_single_name {
                Author::literal(&c.cleaned)
            } else {
                Author::person(&c.person.family_name, &c.person.given_name)
            };
            a.role = role;
            return Some(a);
        }
        return None;
    }
    let mut a = if family.is_empty() && !given.is_empty() {
        let clean = clean_author_name(given);
        Author::literal(&clean.cleaned)
    } else {
        Author::person(family, given)
    };
    if let Some(sfx) = v
        .get("suffix")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        a.suffix = sfx.trim().to_string();
    }
    a.role = role;
    Some(a)
}

fn first_string_array(val: Option<&Value>) -> Option<&str> {
    val.and_then(Value::as_array)
        .and_then(|arr| arr.iter().find_map(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn date_from_crossref_map(v: &Value) -> (Option<i32>, Option<u32>, Option<u32>) {
    for key in [
        "published-print",
        "published",
        "issued",
        "published-online",
        "created",
    ] {
        if let Some(obj) = v.get(key) {
            if let Some((y, m, d)) = obj
                .get("date-parts")
                .and_then(Value::as_array)
                .and_then(|outer| outer.first())
                .map(|arr| {
                    let parts = arr.as_array();
                    let y = parts
                        .and_then(|p| p.first())
                        .and_then(Value::as_i64)
                        .map(|n| n as i32);
                    let m = parts
                        .and_then(|p| p.get(1))
                        .and_then(Value::as_u64)
                        .map(|n| n as u32)
                        .filter(|m| (1..=12).contains(m));
                    let d = parts
                        .and_then(|p| p.get(2))
                        .and_then(Value::as_u64)
                        .map(|n| n as u32)
                        .filter(|d| (1..=31).contains(d));
                    (y, m, d)
                })
            {
                if y.is_some() {
                    return (y, m, d);
                }
            }
        }
    }
    (None, None, None)
}

/// Mengurai satu objek `message` dari Crossref REST API (`/works/{doi}` atau elemen `message.items[]`).
pub fn parse_crossref_work(v: &Value) -> Result<Reference, LookupError> {
    let mut r = Reference {
        metadata_source: MetadataSource::Crossref,
        verification_status: VerificationStatus::Verified,
        confidence_score: 95,
        verification_reason: "Metadata diverifikasi dari API resmi Crossref.".to_string(),
        ..Reference::default()
    };

    let raw_type = v
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("journal-article");
    r.item_type = crossref_type_to_item_type(raw_type);

    r.title = first_string_array(v.get("title"))
        .map(clean_html_text)
        .unwrap_or_default();
    if r.title.is_empty() {
        return Err(LookupError::Parse {
            message: "Entri Crossref tidak memiliki judul (title kosong)".to_string(),
        });
    }

    if let Some(auths) = v.get("author").and_then(Value::as_array) {
        for a in auths {
            if let Some(au) = author_from_json_entry(a, AuthorRole::Author) {
                r.authors.push(au);
            }
        }
    }
    if let Some(eds) = v.get("editor").and_then(Value::as_array) {
        for e in eds {
            if let Some(ed) = author_from_json_entry(e, AuthorRole::Editor) {
                r.authors.push(ed);
            }
        }
    }

    r.container_title = first_string_array(v.get("container-title"))
        .unwrap_or("")
        .trim()
        .to_string();
    if r.container_title.is_empty() && raw_type == "proceedings-article" {
        r.container_title = first_string_array(v.get("event")).unwrap_or("").to_string();
    }
    r.publisher = v
        .get("publisher")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.publisher_place = v
        .get("publisher-location")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.volume = v
        .get("volume")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.issue = v
        .get("issue")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.pages = v
        .get("page")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.edition = v
        .get("edition-number")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.language = v
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();

    if let Some(abs) = v.get("abstract").and_then(Value::as_str) {
        r.abstract_text = clean_html_text(abs);
    }

    if let Some(raw_doi) = v.get("DOI").and_then(Value::as_str) {
        r.doi = normalize_doi(raw_doi).unwrap_or_else(|| raw_doi.trim().to_ascii_lowercase());
    }
    r.url = v
        .get("URL")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            if !r.doi.is_empty() {
                format!("https://doi.org/{}", r.doi)
            } else {
                String::new()
            }
        });

    // ISSN (pilih print ISSN ke r.issn dan electronic ke r.eissn berdasarkan `issn-type`, jika ada).
    if let Some(issns) = v.get("ISSN").and_then(Value::as_array) {
        let mut fallback_issn: Option<String> = None;
        for s in issns.iter().filter_map(Value::as_str) {
            let Some(norm) = normalize_issn(s) else {
                continue;
            };
            if r.issn.is_empty() {
                r.issn = norm.clone();
            }
            if fallback_issn.is_none() {
                fallback_issn = Some(norm);
            }
        }
        if let Some(types_arr) = v.get("issn-type").and_then(Value::as_array) {
            for it in types_arr {
                if let Some(issn_val) = it
                    .get("value")
                    .and_then(Value::as_str)
                    .and_then(normalize_issn)
                {
                    match it.get("type").and_then(Value::as_str).unwrap_or("") {
                        "electronic" => r.eissn = issn_val,
                        "print" => r.issn = issn_val,
                        _ => {}
                    }
                }
            }
        }
        let _ = fallback_issn;
    }

    if let Some(isbns) = v.get("ISBN").and_then(Value::as_array) {
        for s in isbns.iter().filter_map(Value::as_str) {
            if let Some(n) = normalize_isbn(s) {
                r.isbn = n;
                break;
            }
        }
    }

    let (y, m, d) = date_from_crossref_map(v);
    r.year = y;
    r.month = m;
    r.day = d;

    if let Some(subj) = v.get("subject").and_then(Value::as_array) {
        r.tags = subj
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .take(20)
            .map(str::to_string)
            .collect();
    }

    fill_citekey(&mut r);
    Ok(r)
}

fn datacite_type_to_item_type(type_general: &str, type_raw: &str) -> ItemType {
    let tg = type_general.to_ascii_lowercase();
    let tr = type_raw.to_ascii_lowercase();
    match tg.as_str() {
        "dataset" => ItemType::Dataset,
        "software" => ItemType::Software,
        "text" => {
            if tr.contains("thesis") || tr.contains("disertasi") {
                ItemType::Thesis
            } else {
                ItemType::ArticleJournal
            }
        }
        "report" => ItemType::Report,
        "preprint" => ItemType::Preprint,
        "collection" => ItemType::Collection,
        "book" => ItemType::Book,
        "standard" => ItemType::Standard,
        _ => {
            if tr.contains("thesis") {
                ItemType::Thesis
            } else if tr.contains("dataset") {
                ItemType::Dataset
            } else if tr.contains("book") {
                ItemType::Book
            } else {
                ItemType::ArticleJournal
            }
        }
    }
}

/// Mengurai objek `data` (yang membungkus `attributes`) atau langsung `attributes` dari DataCite REST API.
pub fn parse_datacite_item(v: &Value) -> Result<Reference, LookupError> {
    let obj = v.get("attributes").unwrap_or(v);
    let raw_type = obj
        .get("types")
        .and_then(|t| t.get("resourceTypeGeneral"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let type_str = obj
        .get("types")
        .and_then(|t| t.get("resourceType"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let title = obj
        .get("titles")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .find(|t| t.get("titleType").and_then(Value::as_str).is_none())
                .or_else(|| arr.first())
        })
        .and_then(|t| t.get("title"))
        .and_then(Value::as_str)
        .map(clean_html_text)
        .unwrap_or_default();
    if title.is_empty() {
        return Err(LookupError::Parse {
            message: "Entri DataCite tidak memiliki judul".to_string(),
        });
    }

    let mut r = Reference {
        item_type: datacite_type_to_item_type(raw_type, type_str),
        title,
        metadata_source: MetadataSource::Datacite,
        verification_status: VerificationStatus::Verified,
        confidence_score: 92,
        verification_reason: "Metadata diverifikasi dari API resmi DataCite.".to_string(),
        ..Reference::default()
    };

    if let Some(d) = obj.get("doi").and_then(Value::as_str) {
        r.doi = normalize_doi(d).unwrap_or_else(|| d.to_ascii_lowercase());
    }
    if let Some(y) = obj.get("publicationYear").and_then(Value::as_i64) {
        r.year = i32::try_from(y).ok();
    }
    r.publisher = obj
        .get("publisher")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.url = obj
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if r.url.is_empty() && !r.doi.is_empty() {
        r.url = format!("https://doi.org/{}", r.doi);
    }

    if let Some(creators) = obj.get("creators").and_then(Value::as_array) {
        for c in creators {
            if c.get("nameType").and_then(Value::as_str) == Some("Organizational") {
                if let Some(name) = c
                    .get("name")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                {
                    r.authors.push(Author::literal(name.trim()));
                }
                continue;
            }
            let fam = c
                .get("familyName")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let given = c
                .get("givenName")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let name = c.get("name").and_then(Value::as_str).unwrap_or("").trim();
            if !fam.is_empty() {
                r.authors.push(Author::person(fam, given));
            } else if !name.is_empty() {
                let pn = parse_person(name);
                if pn.is_single_name {
                    r.authors.push(Author::literal(name));
                } else {
                    r.authors
                        .push(Author::person(&pn.family_name, &pn.given_name));
                }
            }
        }
    }

    if let Some(descs) = obj.get("descriptions").and_then(Value::as_array) {
        let chosen = descs
            .iter()
            .find(|d| d.get("descriptionType").and_then(Value::as_str) == Some("Abstract"))
            .or_else(|| descs.first());
        if let Some(txt) = chosen
            .and_then(|d| d.get("description"))
            .and_then(Value::as_str)
        {
            r.abstract_text = clean_html_text(txt);
        }
    }

    if let Some(subjects) = obj.get("subjects").and_then(Value::as_array) {
        r.tags = subjects
            .iter()
            .filter_map(|s| {
                s.get("subject")
                    .and_then(Value::as_str)
                    .or_else(|| s.as_str())
            })
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .take(20)
            .map(str::to_string)
            .collect();
    }

    fill_citekey(&mut r);
    Ok(r)
}

fn openalex_type_to_item_type(t: &str) -> ItemType {
    match t {
        "article" => ItemType::ArticleJournal,
        "book" => ItemType::Book,
        "book-chapter" => ItemType::Chapter,
        "preprint" => ItemType::Preprint,
        "dataset" => ItemType::Dataset,
        "dissertation" => ItemType::Thesis,
        "report" => ItemType::Report,
        "posted-content" => ItemType::Preprint,
        "review" => ItemType::Review,
        _ => ItemType::ArticleJournal,
    }
}

fn abstract_from_inverted_index(val: Option<&Value>) -> String {
    let Some(obj) = val.and_then(Value::as_object) else {
        return String::new();
    };
    let mut positions: Vec<(usize, String)> = Vec::new();
    for (word, idx_arr) in obj {
        if let Some(arr) = idx_arr.as_array() {
            for idx in arr.iter().filter_map(Value::as_u64).take(16) {
                if idx < 200_000 {
                    positions.push((idx as usize, word.clone()));
                }
            }
        }
    }
    if positions.is_empty() {
        return String::new();
    }
    positions.sort_by_key(|(idx, _)| *idx);
    let words: Vec<&str> = positions.iter().map(|(_, w)| w.as_str()).collect();
    words.join(" ")
}

/// Mengurai objek Work dari OpenAlex (`https://api.openalex.org/works/...`).
pub fn parse_openalex_work(v: &Value) -> Result<Reference, LookupError> {
    let title = v
        .get("title")
        .and_then(Value::as_str)
        .or_else(|| v.get("display_name").and_then(Value::as_str))
        .map(clean_html_text)
        .unwrap_or_default();
    if title.is_empty() {
        return Err(LookupError::Parse {
            message: "OpenAlex work tidak memiliki display_name/title".to_string(),
        });
    }

    let raw_type = v.get("type").and_then(Value::as_str).unwrap_or("article");
    let mut r = Reference {
        item_type: openalex_type_to_item_type(raw_type),
        title,
        metadata_source: MetadataSource::Openalex,
        verification_status: VerificationStatus::Verified,
        confidence_score: 88,
        verification_reason: "Metadata diverifikasi dari API OpenAlex.".to_string(),
        ..Reference::default()
    };

    if let Some(d) = v.get("doi").and_then(Value::as_str) {
        r.doi = normalize_doi(d).unwrap_or_else(|| d.trim().to_ascii_lowercase());
    }
    if let Some(y) = v.get("publication_year").and_then(Value::as_i64) {
        r.year = i32::try_from(y).ok();
    }
    if let Some(pd) = v.get("publication_date").and_then(Value::as_str) {
        let (y, m, d) = parse_ymd_string(pd);
        if r.year.is_none() {
            r.year = y;
        }
        r.month = m;
        r.day = d;
    }

    if let Some(auths) = v.get("authorships").and_then(Value::as_array) {
        for a in auths {
            if let Some(name) = a
                .get("author")
                .and_then(|au| au.get("display_name"))
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
            {
                let c = clean_author_name(name);
                if c.person.is_single_name || c.person.literal_name.is_some() {
                    r.authors.push(Author::literal(&c.cleaned));
                } else {
                    r.authors
                        .push(Author::person(&c.person.family_name, &c.person.given_name));
                }
            }
        }
    }

    let source = v
        .get("primary_location")
        .and_then(|pl| pl.get("source"))
        .or_else(|| {
            v.get("locations")
                .and_then(Value::as_array)
                .and_then(|locs| locs.iter().find_map(|l| l.get("source")))
        });
    r.container_title = source
        .and_then(|s| s.get("display_name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.issn = source
        .and_then(|s| s.get("issn_l"))
        .and_then(Value::as_str)
        .and_then(normalize_issn)
        .unwrap_or_default();
    if r.issn.is_empty() {
        if let Some(issn_arr) = source.and_then(|s| s.get("issn")).and_then(Value::as_array) {
            r.issn = issn_arr
                .iter()
                .filter_map(Value::as_str)
                .find_map(normalize_issn)
                .unwrap_or_default();
        }
    }

    if let Some(bib) = v.get("biblio") {
        r.volume = bib
            .get("volume")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        r.issue = bib
            .get("issue")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let fp = bib
            .get("first_page")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let lp = bib
            .get("last_page")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        r.pages = if !fp.is_empty() && !lp.is_empty() && fp != lp {
            format!("{fp}-{lp}")
        } else if !fp.is_empty() {
            fp.to_string()
        } else {
            lp.to_string()
        };
    }

    r.abstract_text = abstract_from_inverted_index(v.get("abstract_inverted_index"));

    if let Some(ids) = v.get("ids") {
        if let Some(pmid_url) = ids.get("pmid").and_then(Value::as_str) {
            if let Some(p) = normalize_pmid(pmid_url) {
                r.pmid = p;
            }
        }
        if let Some(pmcid) = ids
            .get("pmcid")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            r.set_extra_str("pmcid", pmcid.trim());
        }
    }

    // Posisi PDF Open Access resmi (dari best_oa_location.pdf_url atau locations[].pdf_url).
    let oa_pdf_url = v
        .get("best_oa_location")
        .and_then(|b| b.get("pdf_url"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            v.get("open_access")
                .and_then(|oa| oa.get("oa_url"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .or_else(|| {
            v.get("locations")
                .and_then(Value::as_array)
                .and_then(|locs| {
                    locs.iter()
                        .filter(|l| l.get("is_oa").and_then(Value::as_bool).unwrap_or(false))
                        .find_map(|l| l.get("pdf_url").and_then(Value::as_str))
                        .map(str::to_string)
                })
        });
    if let Some(u) = oa_pdf_url.filter(|u| !u.trim().is_empty()) {
        r.set_extra_str("oa_pdf_url", &u);
    }
    if !r.container_title.is_empty() {
        let url = v.get("id").and_then(Value::as_str).unwrap_or("");
        r.url = if !r.doi.is_empty() {
            format!("https://doi.org/{}", r.doi)
        } else {
            url.to_string()
        };
    } else if !r.doi.is_empty() {
        r.url = format!("https://doi.org/{}", r.doi);
    }

    if v.get("is_retracted")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        r.retraction_status = RetractionStatus::Retracted;
        r.retraction_note = "Ditarik (Retracted) menurut metadata OpenAlex.".to_string();
    }

    fill_citekey(&mut r);
    Ok(r)
}

pub fn extract_year_and_pages_from_openalex_date(
    raw: &str,
) -> (Option<i32>, Option<u32>, Option<u32>) {
    parse_ymd_string(raw)
}

fn semantic_item_type(v: &Value) -> ItemType {
    if let Some(arr) = v.get("publicationTypes").and_then(Value::as_array) {
        let joined = arr
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase();
        if joined.contains("review") {
            return ItemType::Review;
        }
        if joined.contains("journalarticle") || joined.contains("article") {
            return ItemType::ArticleJournal;
        }
        if joined.contains("conference") {
            return ItemType::PaperConference;
        }
        if joined.contains("book") {
            return ItemType::Book;
        }
    }
    ItemType::ArticleJournal
}

pub fn parse_semantic_scholar_paper(v: &Value) -> Result<Reference, LookupError> {
    let title = v
        .get("title")
        .and_then(Value::as_str)
        .map(clean_html_text)
        .unwrap_or_default();
    if title.is_empty() {
        return Err(LookupError::Parse {
            message: "Semantic Scholar paper tidak memiliki judul".to_string(),
        });
    }
    let mut r = Reference {
        item_type: semantic_item_type(v),
        title,
        metadata_source: MetadataSource::SemanticScholar,
        verification_status: VerificationStatus::NeedsReview,
        confidence_score: 86,
        verification_reason: "Metadata dari Semantic Scholar Graph API.".to_string(),
        ..Reference::default()
    };
    r.container_title = v
        .get("venue")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.year = v
        .get("year")
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok());
    r.abstract_text = v
        .get("abstract")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if let Some(authors) = v.get("authors").and_then(Value::as_array) {
        for a in authors {
            if let Some(name) = a
                .get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
            {
                let c = clean_author_name(name);
                if c.person.is_single_name {
                    r.authors.push(Author::literal(&c.cleaned));
                } else {
                    r.authors
                        .push(Author::person(&c.person.family_name, &c.person.given_name));
                }
            }
        }
    }
    if let Some(ext) = v.get("externalIds") {
        if let Some(d) = ext.get("DOI").and_then(Value::as_str) {
            r.doi = normalize_doi(d).unwrap_or_else(|| d.to_ascii_lowercase());
        }
        if let Some(p) = ext.get("PubMed").and_then(|x| {
            x.as_str()
                .map(str::to_string)
                .or_else(|| x.as_u64().map(|n| n.to_string()))
        }) {
            if let Some(pmid) = normalize_pmid(&p) {
                r.pmid = pmid;
            }
        }
        if let Some(a) = ext
            .get("ArXiv")
            .and_then(Value::as_str)
            .and_then(normalize_arxiv_id)
        {
            r.arxiv_id = a;
        }
    }
    if let Some(u) = v
        .get("openAccessPdf")
        .and_then(|o| o.get("url"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        r.set_extra_str("oa_pdf_url", u.trim());
    }
    if !r.doi.is_empty() {
        r.url = format!("https://doi.org/{}", r.doi);
    }
    fill_citekey(&mut r);
    Ok(r)
}

pub fn parse_openlibrary_isbn(v: &Value) -> Result<Reference, LookupError> {
    let doc = v
        .get("docs")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .ok_or_else(|| LookupError::NotFound("ISBN tidak ditemukan di Open Library".to_string()))?;
    let title = doc
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if title.is_empty() {
        return Err(LookupError::NotFound(
            "Dokumen Open Library tanpa judul".to_string(),
        ));
    }

    let mut r = Reference {
        item_type: ItemType::Book,
        title,
        metadata_source: MetadataSource::OpenLibrary,
        verification_status: VerificationStatus::Verified,
        confidence_score: 90,
        verification_reason: "Metadata buku diverifikasi dari Open Library ISBN API.".to_string(),
        ..Reference::default()
    };
    r.year = doc
        .get("first_publish_year")
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok());
    if let Some(pubs) = doc.get("publisher").and_then(Value::as_array) {
        r.publisher = pubs
            .iter()
            .filter_map(Value::as_str)
            .next()
            .unwrap_or("")
            .to_string();
    }
    if let Some(np) = doc.get("number_of_pages_median").and_then(Value::as_i64) {
        r.set_extra_str("num_pages", &np.to_string());
    }
    if let Some(isbn_arr) = doc.get("isbn").and_then(Value::as_array) {
        for s in isbn_arr.iter().filter_map(Value::as_str) {
            if let Some(isbn) = normalize_isbn(s) {
                r.isbn = isbn;
                break;
            }
        }
    }
    if r.isbn.is_empty() {
        if let Some(ids) = doc
            .get("isbn")
            .and_then(Value::as_str)
            .and_then(normalize_isbn)
        {
            r.isbn = ids;
        }
    }
    if let Some(auths) = doc.get("author_name").and_then(Value::as_array) {
        for a in auths.iter().filter_map(Value::as_str) {
            let pn = parse_person(a);
            if pn.is_single_name {
                r.authors.push(Author::literal(a));
            } else {
                r.authors
                    .push(Author::person(&pn.family_name, &pn.given_name));
            }
        }
    }
    r.url = doc
        .get("key")
        .and_then(Value::as_str)
        .map(|k| {
            if k.starts_with("http") {
                k.to_string()
            } else {
                format!("https://openlibrary.org{k}")
            }
        })
        .unwrap_or_default();
    fill_citekey(&mut r);
    Ok(r)
}

pub fn parse_google_books_isbn(v: &Value) -> Result<Reference, LookupError> {
    let item = v
        .get("items")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .ok_or_else(|| LookupError::NotFound("ISBN tidak ditemukan di Google Books".to_string()))?;
    let vi = item.get("volumeInfo").unwrap_or(item);
    let title = vi
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if title.is_empty() {
        return Err(LookupError::Parse {
            message: "volumeInfo Google Books tidak memiliki title".to_string(),
        });
    }
    let mut r = Reference {
        item_type: if vi.get("printType").and_then(Value::as_str) == Some("MAGAZINE") {
            ItemType::Periodical
        } else {
            ItemType::Book
        },
        title,
        metadata_source: MetadataSource::GoogleBooks,
        verification_status: VerificationStatus::Verified,
        confidence_score: 90,
        verification_reason: "Metadata buku diverifikasi dari Google Books API.".to_string(),
        ..Reference::default()
    };
    let sub = vi
        .get("subtitle")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if !sub.is_empty() && !r.title.contains(sub) {
        r.title = format!("{}: {sub}", r.title);
    }
    r.publisher = vi
        .get("publisher")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    r.abstract_text = vi
        .get("description")
        .and_then(Value::as_str)
        .map(clean_html_text)
        .unwrap_or_default();
    r.language = vi
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if let Some(np) = vi.get("pageCount").and_then(Value::as_i64) {
        r.set_extra_str("num_pages", &np.to_string());
    }
    let (y, m, d) = parse_ymd_string(
        vi.get("publishedDate")
            .and_then(Value::as_str)
            .unwrap_or(""),
    );
    r.year = y;
    r.month = m;
    r.day = d;
    r.url = vi
        .get("infoLink")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    if let Some(ids) = vi.get("industryIdentifiers").and_then(Value::as_array) {
        for id in ids {
            let typ = id.get("type").and_then(Value::as_str).unwrap_or("");
            if typ == "ISBN_13" || typ == "ISBN_10" {
                if let Some(val) = id
                    .get("identifier")
                    .and_then(Value::as_str)
                    .and_then(normalize_isbn)
                {
                    r.isbn = val;
                    if typ == "ISBN_13" {
                        break;
                    }
                }
            }
        }
    }
    if r.isbn.is_empty() {
        if let Some(first_isbn) = vi
            .get("industryIdentifiers")
            .and_then(Value::as_array)
            .and_then(|arr| {
                arr.iter()
                    .find_map(|x| x.get("identifier").and_then(Value::as_str))
            })
            .and_then(normalize_isbn)
        {
            r.isbn = first_isbn;
        }
    }

    if let Some(auths) = vi.get("authors").and_then(Value::as_array) {
        for a in auths.iter().filter_map(Value::as_str) {
            let pn = parse_person(a);
            if pn.is_single_name {
                r.authors.push(Author::literal(a));
            } else {
                r.authors
                    .push(Author::person(&pn.family_name, &pn.given_name));
            }
        }
    }
    fill_citekey(&mut r);
    Ok(r)
}

fn expand_medline_pages(raw: &str) -> String {
    let t = raw.trim();
    let Some((first, last)) = t.split_once('-') else {
        return t.to_string();
    };
    if first.chars().all(|c| c.is_ascii_digit())
        && last.chars().all(|c| c.is_ascii_digit())
        && !first.is_empty()
    {
        if first.len() > last.len() {
            let need = first.len() - last.len();
            let prefix = &first[..first.len() - need];
            let candidate = format!("{prefix}{last}");
            return format!("{first}-{candidate}");
        }
    }
    t.to_string()
}

fn pubmed_pubdate(node: &SimpleNode) -> (Option<i32>, Option<u32>, Option<u32>) {
    if let Some(pd) = node.child("pubdate") {
        let y_str = pd.child_text("year").unwrap_or_default();
        if let Ok(y) = y_str.parse::<i32>() {
            let m = pd
                .child_text("month")
                .and_then(|s| month_name_to_number(&s));
            let d = pd
                .child_text("day")
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|d| (1..=31).contains(d));
            return (Some(y), m, d);
        }
        if let Some(md) = pd.child_text("medlinedate") {
            return parse_ymd_string(&md);
        }
    }
    (None, None, None)
}

/// Mengurai XML respons PubMed E-utilities `efetch.fcgi?db=pubmed&retmode=xml`.
pub fn parse_pubmed_xml(xml: &str) -> Result<Vec<Reference>, LookupError> {
    let tree = parse_xml_tree(xml)?;
    let articles = tree.find_all("pubmedarticle");
    let mut out = Vec::with_capacity(articles.len());

    for pa in articles {
        let mc = pa.child("medlinecitation").unwrap_or(pa);
        let pmid = mc
            .child_text("pmid")
            .and_then(|s| normalize_pmid(&s))
            .unwrap_or_default();
        let Some(article) = mc.child("article") else {
            continue;
        };

        let title = article
            .child("articletitle")
            .map(SimpleNode::norm_text)
            .map(|s| decode_html_entities(&clean_html_text(&s)))
            .unwrap_or_default();
        if title.is_empty() {
            continue;
        }

        let mut r = Reference {
            item_type: ItemType::ArticleJournal,
            title,
            pmid: pmid.clone(),
            metadata_source: MetadataSource::Pubmed,
            verification_status: VerificationStatus::Verified,
            confidence_score: 96,
            verification_reason:
                "Metadata diverifikasi langsung dari database PubMed (NCBI E-utilities)."
                    .to_string(),
            ..Reference::default()
        };

        if let Some(al) = article.child("authorlist") {
            for a in al.children_named("author") {
                if let Some(coll) = a.child_text("collectivename") {
                    r.authors.push(Author::literal(&coll));
                    continue;
                }
                let last = a.child_text("lastname").unwrap_or_default();
                let fore = a
                    .child_text("forename")
                    .or_else(|| a.child_text("initials"))
                    .unwrap_or_default();
                if !last.is_empty() {
                    r.authors.push(Author::person(&last, &fore));
                } else if !fore.is_empty() {
                    r.authors.push(Author::literal(&fore));
                }
            }
        }

        if let Some(abs) = article.child("abstract") {
            let mut parts: Vec<String> = Vec::new();
            for at in abs.children_named("abstracttext") {
                let txt = at.norm_text();
                if txt.is_empty() {
                    continue;
                }
                if let Some(label) = at
                    .attr("label")
                    .map(str::trim)
                    .filter(|l| !l.is_empty() && *l != "UNLABELLED")
                {
                    parts.push(format!("{label}: {txt}"));
                } else {
                    parts.push(txt);
                }
            }
            r.abstract_text = parts.join("\n");
        }

        if let Some(j) = article.child("journal") {
            r.container_title = j.child_text("title").unwrap_or_default();
            let ji = j.child("journalissue");
            if let Some(ji) = ji {
                r.volume = ji.child_text("volume").unwrap_or_default();
                r.issue = ji.child_text("issue").unwrap_or_default();
                let (y, m, d) = pubmed_pubdate(ji);
                r.year = y;
                r.month = m;
                r.day = d;
            }
            if let Some(issn_node) = j.child("issn") {
                let val = normalize_issn(&issn_node.norm_text());
                if issn_node.attr("issntype") == Some("electronic") {
                    r.eissn = val.unwrap_or_default();
                } else if let Some(v) = val {
                    r.issn = v;
                }
            }
        }

        r.pages = article
            .child("pagination")
            .and_then(|p| p.child_text("medlinepgn"))
            .map(|s| expand_medline_pages(&s))
            .unwrap_or_default();

        if r.month.is_none() {
            if let Some(artd) = article.child("articledate") {
                let y = artd.child_text("year").and_then(|s| s.parse::<i32>().ok());
                let m = artd
                    .child_text("month")
                    .and_then(|s| month_name_to_number(&s));
                let d = artd.child_text("day").and_then(|s| s.parse::<u32>().ok());
                if r.year.is_none() {
                    r.year = y;
                }
                r.month = m;
                r.day = d;
            }
        }

        if let Some(lang) = article.child_text("language") {
            r.language = lang;
        }

        // DOI & PMCID ada di PubmedData/ArticleIdList/ArticleId dengan IdType="doi" / "pmc".
        for idn in pa.find_all("articleid") {
            match idn.attr("idtype").unwrap_or("") {
                "doi" => {
                    if let Some(d) = normalize_doi(&idn.norm_text()) {
                        r.doi = d;
                    }
                }
                "pmc" => {
                    let pmcid = idn.norm_text();
                    if !pmcid.is_empty() {
                        r.set_extra_str("pmcid", &pmcid);
                    }
                }
                _ => {}
            }
        }
        if r.doi.is_empty() {
            // Beberapa XML mengirim DOI di ELocationID.
            if let Some(el) = article.child("elocationid") {
                if el.attr("eidtype") == Some("doi") {
                    if let Some(d) = normalize_doi(&el.norm_text()) {
                        r.doi = d;
                    }
                }
            }
        }

        if r.isbn.is_empty() {
            r.isbn = extract_isbns(&pa.text)
                .into_iter()
                .next()
                .unwrap_or_default();
        }
        r.url = if !r.pmid.is_empty() {
            format!("https://pubmed.ncbi.nlm.nih.gov/{}/", r.pmid)
        } else if !r.doi.is_empty() {
            format!("https://doi.org/{}", r.doi)
        } else {
            String::new()
        };

        fill_citekey(&mut r);
        out.push(r);
    }

    Ok(out)
}

/// Mengurai feed ATOM dari arXiv (`export.arxiv.org/api/query?id_list=...`).
pub fn parse_arxiv_atom(xml: &str) -> Result<Vec<Reference>, LookupError> {
    let tree = parse_xml_tree(xml)?;
    let mut out = Vec::new();

    for entry in tree.find_all("entry") {
        let raw_id = entry.child_text("id").unwrap_or_default();
        let arxiv_id = normalize_arxiv_id(&raw_id)
            .or_else(|| {
                entry
                    .children_named("id")
                    .iter()
                    .find_map(|n| normalize_arxiv_id(&n.norm_text()))
            })
            .or_else(|| normalize_arxiv_id(xml_arxiv_fallback(&raw_id)));
        let Some(arx) = arxiv_id else { continue };

        let title = entry
            .child_text("title")
            .map(|s| {
                s.replace('\n', " ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        if title.is_empty() {
            continue;
        }

        let mut r = Reference {
            item_type: ItemType::Preprint,
            title,
            arxiv_id: arx.clone(),
            metadata_source: MetadataSource::Arxiv,
            verification_status: VerificationStatus::Verified,
            confidence_score: 92,
            verification_reason: "Metadata diverifikasi dari API resmi arXiv (ATOM).".to_string(),
            ..Reference::default()
        };
        r.url = format!("https://arxiv.org/abs/{arx}");
        r.abstract_text = entry.child_text("summary").unwrap_or_default();
        r.set_extra_str("oa_pdf_url", &format!("https://arxiv.org/pdf/{arx}"));

        if let Some(published) = entry.child_text("published") {
            let short_date = published.get(..10).unwrap_or(&published);
            let (y, m, d) = parse_ymd_string(short_date);
            r.year = y;
            r.month = m;
            r.day = d;
        }
        for a in entry.children_named("author") {
            if let Some(n) = a.child_text("name") {
                // Format arXiv: `Nama Depan ... Nama Belakang` (bukan `Last, First`).
                let clean = sitasirs_id_norm::strip_degrees(&n).0;
                let pn = parse_person(&clean);
                if pn.is_single_name {
                    r.authors.push(Author::literal(&n));
                } else {
                    r.authors
                        .push(Author::person(&pn.family_name, &pn.given_name));
                }
            }
        }
        if let Some(doi_s) = entry.child_text("doi") {
            if let Some(d) = normalize_doi(&doi_s) {
                r.doi = d;
            }
        }
        if let Some(jr) = entry.child_text("journal_ref") {
            r.container_title = jr;
        }
        fill_citekey(&mut r);
        out.push(r);
    }
    Ok(out)
}

fn xml_arxiv_fallback(s: &str) -> &str {
    s.trim()
}

/// Menggabungkan field yang masih kosong di `dst` dari `src` (tidak pernah menimpa field yang sudah terisi
/// di `dst` kecuali `dst` kosong!). Berguna untuk menggabungkan hasil Crossref + OpenAlex atau
/// kandidat PDF lokal dengan metadata resmi DOI.
pub fn merge_missing_fields(dst: &mut Reference, src: &Reference) {
    macro_rules! fill_str {
        ($dst:ident, $src:ident, $field:ident) => {
            if $dst.$field.trim().is_empty() && !$src.$field.trim().is_empty() {
                $dst.$field = $src.$field.clone();
            }
        };
    }
    fill_str!(dst, src, title);
    fill_str!(dst, src, container_title);
    fill_str!(dst, src, publisher);
    fill_str!(dst, src, publisher_place);
    fill_str!(dst, src, volume);
    fill_str!(dst, src, issue);
    fill_str!(dst, src, pages);
    fill_str!(dst, src, edition);
    fill_str!(dst, src, language);
    fill_str!(dst, src, abstract_text);
    fill_str!(dst, src, url);
    fill_str!(dst, src, accessed_date);
    fill_str!(dst, src, doi);
    fill_str!(dst, src, isbn);
    fill_str!(dst, src, issn);
    fill_str!(dst, src, eissn);
    fill_str!(dst, src, pmid);
    fill_str!(dst, src, arxiv_id);
    fill_str!(dst, src, citekey);

    if dst.year.is_none() {
        dst.year = src.year;
        if dst.month.is_none() {
            dst.month = src.month;
        }
        if dst.day.is_none() {
            dst.day = src.day;
        }
    }
    if dst.authors.is_empty() && !src.authors.is_empty() {
        dst.authors = src.authors.clone();
    }
    if dst.tags.is_empty() && !src.tags.is_empty() {
        dst.tags = src.tags.clone();
    }
    for k in ["oa_pdf_url", "pmcid", "ojs_pdf_url"] {
        if dst.extra_str(k).is_none() {
            if let Some(val) = src.extra_str(k) {
                dst.set_extra_str(k, &val);
            }
        }
    }
}

/// Memilih kandidat pencarian judul terbaik (`threshold` miripnya, mis. `0.72`) dari daftar hasil pencarian.
pub fn best_title_match(
    target_title: &str,
    candidates: &[Reference],
    threshold: f64,
) -> Option<Reference> {
    candidates
        .iter()
        .filter(|c| title_similarity(&c.title, target_title) >= threshold)
        .max_by(|a, b| {
            title_similarity(&a.title, target_title)
                .partial_cmp(&title_similarity(&b.title, target_title))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .cloned()
}
