//! Impor & ekspor **Hayagriva YAML** (`.yml`/`.yaml`) untuk kompatibilitas Typst (`MASTER_PROMPT.md` §5.2).
//!
//! Menggunakan `hayagriva::io::from_yaml_str` / `to_yaml_str` sebagai jalur utama (tipe entri Hayagriva standar,
//! `parent` berisi jurnal/buku induk, `serial-number` berisi `doi`/`isbn`/`issn`/`pmid`/`arxiv`), ditambah
//! serialisasi `serde_yaml` agar tag dan bahasa (`x-sitasi-language`) ikut dibulatkan lossless.

use hayagriva::Library;
use hayagriva::types::{Date, EntryType, MaybeTyped, PageRanges, Person, Publisher};
use serde_yaml::{Mapping, Value as YValue};
use sitasirs_core_model::{
    Author, AuthorRole, ItemType, MetadataSource, Reference, VerificationStatus,
};
use sitasirs_id_norm::{normalize_doi, normalize_isbn, normalize_issn};

use crate::{FormatError, ensure_citekey_nonempty};

fn item_type_to_entry_type(t: ItemType) -> EntryType {
    match t {
        ItemType::ArticleJournal
        | ItemType::Article
        | ItemType::ArticleMagazine
        | ItemType::Review => EntryType::Article,
        ItemType::ArticleNewspaper => EntryType::Article,
        ItemType::Chapter => EntryType::Chapter,
        ItemType::Entry | ItemType::EntryDictionary | ItemType::EntryEncyclopedia => {
            EntryType::Entry
        }
        ItemType::PaperConference => EntryType::Article,
        ItemType::Report | ItemType::Standard => EntryType::Report,
        ItemType::Thesis => EntryType::Thesis,
        ItemType::Webpage => EntryType::Web,
        ItemType::Patent => EntryType::Patent,
        ItemType::LegalCase => EntryType::Case,
        ItemType::Legislation | ItemType::Bill => EntryType::Legislation,
        ItemType::Manuscript | ItemType::Preprint => EntryType::Manuscript,
        ItemType::Post | ItemType::PostWeblog => EntryType::Post,
        ItemType::Book => EntryType::Book,
        ItemType::Collection => EntryType::Anthology,
        ItemType::Periodical => EntryType::Periodical,
        ItemType::Dataset | ItemType::Software => EntryType::Misc,
        ItemType::Song | ItemType::MotionPicture | ItemType::Broadcast | ItemType::MusicalScore => {
            EntryType::Scene
        }
        _ => EntryType::Misc,
    }
}

fn entry_type_to_item_type(e: &hayagriva::Entry) -> ItemType {
    let et = e.entry_type();
    let parent_types: Vec<&EntryType> = e
        .parents()
        .iter()
        .map(hayagriva::Entry::entry_type)
        .collect();
    match et {
        EntryType::Article => {
            if parent_types.iter().any(|t| **t == EntryType::Newspaper) {
                ItemType::ArticleNewspaper
            } else if parent_types.iter().any(|t| **t == EntryType::Proceedings) {
                ItemType::PaperConference
            } else if parent_types.iter().any(|t| **t == EntryType::Book) {
                ItemType::Chapter
            } else {
                ItemType::ArticleJournal
            }
        }
        EntryType::Chapter => ItemType::Chapter,
        EntryType::Entry => ItemType::EntryEncyclopedia,
        EntryType::Report => ItemType::Report,
        EntryType::Thesis => ItemType::Thesis,
        EntryType::Web => ItemType::Webpage,
        EntryType::Patent => ItemType::Patent,
        EntryType::Case => ItemType::LegalCase,
        EntryType::Newspaper => ItemType::ArticleNewspaper,
        EntryType::Legislation => ItemType::Legislation,
        EntryType::Manuscript => ItemType::Manuscript,
        EntryType::Post => ItemType::Post,
        EntryType::Periodical => ItemType::Periodical,
        EntryType::Proceedings | EntryType::Conference => ItemType::Collection,
        EntryType::Book => ItemType::Book,
        EntryType::Anthology => ItemType::Collection,
        _ => ItemType::Document,
    }
}

pub fn parse_hayagriva_yaml(text: &str) -> Result<Vec<Reference>, FormatError> {
    let yaml_val: YValue = serde_yaml::from_str(text)
        .map_err(|e| FormatError::parse("Hayagriva YAML", e.to_string()))?;
    let mut refs = Vec::new();

    match hayagriva::io::from_yaml_str(text) {
        Ok(lib) => {
            let side_map = extract_side_map(&yaml_val);
            for e in lib.iter() {
                let key = e.key().to_string();
                let side = side_map
                    .get(&YValue::String(key.clone()))
                    .and_then(YValue::as_mapping)
                    .cloned()
                    .unwrap_or_default();
                refs.push(ref_from_hayagriva_entry(&key, e, &side));
            }
        }
        Err(primary_err) => {
            // Jalur toleran via `serde_yaml` bila parser ketat Hayagriva gagal karena bentuk field non-standar.
            let entries = match &yaml_val {
                YValue::Mapping(m) => m
                    .iter()
                    .map(|(k, v)| (yaml_key_str(k), v.clone()))
                    .collect(),
                YValue::Sequence(seq) => seq
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let k = v
                            .get("key")
                            .or_else(|| v.get("id"))
                            .and_then(YValue::as_str)
                            .map(str::to_string)
                            .unwrap_or_else(|| format!("entry{}", i + 1));
                        (k, v.clone())
                    })
                    .collect(),
                _ => {
                    return Err(FormatError::parse(
                        "Hayagriva YAML",
                        format!(
                            "{primary_err} (akar YAML harus mapping citekey -> entri atau sequence)"
                        ),
                    ));
                }
            };
            for (key, val) in entries {
                if !val.is_mapping() {
                    continue;
                }
                if let Ok(r) = ref_from_loose_yaml(&key, &val) {
                    refs.push(r);
                }
            }
            if refs.is_empty() {
                return Err(FormatError::parse(
                    "Hayagriva YAML",
                    primary_err.to_string(),
                ));
            }
        }
    }

    for r in &mut refs {
        ensure_citekey_nonempty(r);
    }
    Ok(refs)
}

fn yaml_key_str(k: &YValue) -> String {
    match k {
        YValue::String(s) => s.clone(),
        YValue::Number(n) => n.to_string(),
        other => serde_yaml::to_string(other)
            .unwrap_or_default()
            .trim()
            .to_string(),
    }
}

fn extract_side_map(v: &YValue) -> Mapping {
    match v {
        YValue::Mapping(m) => m.clone(),
        YValue::Sequence(seq) => seq
            .iter()
            .enumerate()
            .filter_map(|(i, val)| {
                val.as_mapping().map(|m| {
                    let k = m
                        .get(&YValue::String("key".to_string()))
                        .and_then(YValue::as_str)
                        .map(str::to_string)
                        .unwrap_or_else(|| format!("entry{}", i + 1));
                    (YValue::String(k), val.clone())
                })
            })
            .collect(),
        _ => Mapping::new(),
    }
}

fn map_get<'a>(m: &'a Mapping, key: &str) -> Option<&'a YValue> {
    m.get(&YValue::String(key.to_string()))
}

fn mstr(m: &Mapping, key: &str) -> Option<String> {
    map_get(m, key).and_then(|v| match v {
        YValue::String(s) => Some(s.clone()),
        YValue::Number(n) => Some(n.to_string()),
        _ => None,
    })
}

fn ref_from_hayagriva_entry(key: &str, e: &hayagriva::Entry, side: &Mapping) -> Reference {
    let mut r = Reference {
        item_type: entry_type_to_item_type(e),
        citekey: key.to_string(),
        metadata_source: MetadataSource::Hayagriva,
        verification_status: VerificationStatus::NeedsReview,
        confidence_score: 76,
        verification_reason: "Diimpor dari berkas Hayagriva YAML".to_string(),
        ..Reference::default()
    };

    r.title = e.title().map(ToString::to_string).unwrap_or_default();
    for p in e.authors().map(Vec::as_slice).unwrap_or(&[]) {
        r.authors.push(author_from_person(p, AuthorRole::Author));
    }
    for ed in e.editors().map(Vec::as_slice).unwrap_or(&[]) {
        r.authors.push(author_from_person(ed, AuthorRole::Editor));
    }
    if let Some(d) = e.date().or_else(|| e.date_any()) {
        r.year = Some(d.year);
        r.month = d
            .month
            .map(|m| u32::from(m) + 1)
            .filter(|m| (1..=12).contains(m));
        r.day = match (r.month, d.day) {
            (Some(_), Some(day0)) if day0 < 31 => Some(u32::from(day0) + 1),
            _ => None,
        };
    }
    if let Some(dt) = e.date_any() {
        if let Some(doc_date) = side_str(side, "date") {
            if dt.month.is_none() {
                let (_, m, d) = parse_loose_date_str(&doc_date);
                r.month = m;
                r.day = d;
            }
        }
    }

    // Kontainer / induk (jurnal, buku induk, prosiding).
    for p in e.parents() {
        if let Some(t) = p.title() {
            let ts = t.to_string();
            if !ts.is_empty() {
                r.container_title = ts;
                break;
            }
        }
    }
    // Volume/issue/page-range dapat berada di entri maupun parent (`map` menjelajah parents via BFS).
    r.volume = e
        .map(|x| x.volume())
        .map(|v| v.to_str().into_owned())
        .unwrap_or_default();
    r.issue = e
        .map(|x| x.issue())
        .map(|v| v.to_str().into_owned())
        .unwrap_or_default();
    r.pages = e
        .map(|x| x.page_range())
        .map(|p| p.to_str().replace('–', "-"))
        .unwrap_or_default();

    // Jika volume/issue berada di parent (contoh khas Hayagriva), baca dari parent pertama bila self kosong.
    if r.volume.is_empty() {
        for p in e.parents() {
            if let Some(v) = p.volume() {
                r.volume = v.to_str().into_owned();
                break;
            }
        }
    }
    if r.issue.is_empty() {
        for p in e.parents() {
            if let Some(i) = p.issue() {
                r.issue = i.to_str().into_owned();
                break;
            }
        }
    }

    if let Some(pub_) = e.publisher() {
        if let Some(n) = pub_.name() {
            r.publisher = n.to_string();
        }
        if let Some(loc) = pub_.location() {
            r.publisher_place = loc.to_string();
        }
    }
    if r.publisher_place.is_empty() {
        if let Some(loc) = e.location() {
            r.publisher_place = loc.to_string();
        }
    }
    r.edition = e
        .map(|x| x.edition())
        .map(|ed| ed.to_str().into_owned())
        .unwrap_or_default();
    r.abstract_text = e.abstract_().map(ToString::to_string).unwrap_or_default();
    r.language = e.language().map(ToString::to_string).unwrap_or_default();
    if r.language.is_empty() {
        r.language = mstr(side, "x-sitasi-language")
            .or_else(|| mstr(side, "language"))
            .unwrap_or_default();
    }

    if let Some(u) = e.url() {
        r.url = u.value.to_string();
        if let Some(vd) = &u.visit_date {
            r.accessed_date = format_ymd(
                Some(vd.year),
                vd.month.map(|m| u32::from(m) + 1),
                vd.day.map(|d| u32::from(d) + 1),
            );
        }
    }
    r.doi = e.doi().and_then(normalize_doi).unwrap_or_default();
    r.isbn = e
        .isbn()
        .and_then(normalize_isbn)
        .unwrap_or_else(|| e.isbn().unwrap_or("").to_string());
    r.issn = e
        .issn()
        .and_then(normalize_issn)
        .unwrap_or_else(|| e.issn().unwrap_or("").to_string());
    r.pmid = e.pmid().unwrap_or("").to_string();
    r.arxiv_id = e.arxiv().unwrap_or("").to_string();

    // Isian `serial-number` map lainnya (mis. eissn) dan field pendamping.
    if let Some(sn) = map_get(side, "serial-number").and_then(YValue::as_mapping) {
        if let Some(eissn) = mstr(sn, "eissn") {
            r.eissn = eissn;
        }
    }
    if let Some(tags) = map_get(side, "tags").and_then(YValue::as_sequence) {
        for t in tags.iter().filter_map(YValue::as_str) {
            if !t.trim().is_empty() {
                r.tags.push(t.trim().to_string());
            }
        }
    }
    if r.accessed_date.is_empty() {
        r.accessed_date = mstr(side, "accessed-date").unwrap_or_default();
    }
    r
}

fn side_str(m: &Mapping, k: &str) -> Option<String> {
    mstr(m, k)
}

fn format_ymd(y: Option<i32>, m: Option<u32>, d: Option<u32>) -> String {
    match (y, m, d) {
        (Some(y), Some(m), Some(d)) => format!("{y:04}-{m:02}-{d:02}"),
        (Some(y), Some(m), None) => format!("{y:04}-{m:02}"),
        (Some(y), None, _) => y.to_string(),
        _ => String::new(),
    }
}

fn author_from_person(p: &Person, role: AuthorRole) -> Author {
    let mut a = if let Some(g) = p.given_name.as_deref().filter(|s| !s.trim().is_empty()) {
        let mut fam = String::new();
        if let Some(pfx) = &p.prefix {
            fam.push_str(pfx);
            fam.push(' ');
        }
        fam.push_str(&p.name);
        Author::person(&fam, g)
    } else {
        Author::literal(&p.name)
    };
    if let Some(s) = p.suffix.as_deref() {
        a.suffix = s.to_string();
    }
    a.role = role;
    a
}

fn person_from_author(a: &Author) -> Person {
    if a.is_single_name || a.literal_name.is_some() {
        let lit = a
            .literal_name
            .as_deref()
            .unwrap_or(&a.family_name)
            .trim()
            .to_string();
        Person {
            name: lit,
            given_name: None,
            prefix: None,
            suffix: if a.suffix.trim().is_empty() {
                None
            } else {
                Some(a.suffix.clone())
            },
            comma_suffix: true,
            alias: None,
        }
    } else {
        Person {
            name: a.family_name.clone(),
            given_name: if a.given_name.trim().is_empty() {
                None
            } else {
                Some(a.given_name.clone())
            },
            prefix: None,
            suffix: if a.suffix.trim().is_empty() {
                None
            } else {
                Some(a.suffix.clone())
            },
            comma_suffix: !a.suffix.trim().is_empty(),
            alias: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Parser YAML toleran (fallback bila struktur field sedikit berbeda dari skema ketat Hayagriva)
// ---------------------------------------------------------------------------

fn ref_from_loose_yaml(key: &str, val: &YValue) -> Result<Reference, FormatError> {
    let map = val
        .as_mapping()
        .ok_or_else(|| FormatError::parse("Hayagriva YAML", "Entri bukan mapping"))?;
    let typ = mstr(map, "type").unwrap_or_else(|| "document".to_string());
    let mut r = Reference {
        item_type: loose_type_to_item_type(&typ),
        citekey: key.to_string(),
        metadata_source: MetadataSource::Hayagriva,
        verification_status: VerificationStatus::NeedsReview,
        confidence_score: 70,
        verification_reason: "Diimpor dari Hayagriva YAML (parser toleran)".to_string(),
        ..Reference::default()
    };
    r.title = mstr(map, "title").unwrap_or_default();
    if let Some(auth_val) = map.get(&YValue::String("author".to_string())) {
        push_loose_persons(auth_val, &mut r.authors, AuthorRole::Author);
    }
    if let Some(ed_val) = map.get(&YValue::String("editor".to_string())) {
        push_loose_persons(ed_val, &mut r.authors, AuthorRole::Editor);
    }
    let date_str = map
        .get(&YValue::String("date".to_string()))
        .map(yaml_scalar_text)
        .unwrap_or_default();
    let (yr, mon, dy) = parse_loose_date_str(&date_str);
    r.year = yr.or_else(|| mstr(map, "year").and_then(|s| s.parse::<i32>().ok()));
    r.month = mon;
    r.day = dy;

    r.doi = mstr(map, "doi")
        .or_else(|| {
            map_get(map, "serial-number")
                .and_then(YValue::as_mapping)
                .and_then(|sn| mstr(sn, "doi"))
        })
        .and_then(|d| normalize_doi(&d))
        .unwrap_or_default();
    r.isbn = mstr(map, "isbn")
        .or_else(|| {
            map_get(map, "serial-number")
                .and_then(YValue::as_mapping)
                .and_then(|sn| mstr(sn, "isbn"))
        })
        .and_then(|s| normalize_isbn(&s))
        .unwrap_or_default();
    r.issn = mstr(map, "issn")
        .or_else(|| {
            map_get(map, "serial-number")
                .and_then(YValue::as_mapping)
                .and_then(|sn| mstr(sn, "issn"))
        })
        .and_then(|s| normalize_issn(&s))
        .unwrap_or_default();
    r.volume = mstr(map, "volume").unwrap_or_default();
    r.issue = mstr(map, "issue").unwrap_or_default();
    r.pages = mstr(map, "page-range")
        .unwrap_or_default()
        .replace('–', "-");
    r.abstract_text = mstr(map, "abstract").unwrap_or_default();
    r.language = mstr(map, "x-sitasi-language")
        .or_else(|| mstr(map, "language"))
        .unwrap_or_default();

    if let Some(url_v) = map.get(&YValue::String("url".to_string())) {
        match url_v {
            YValue::Mapping(um) => r.url = mstr(um, "value").unwrap_or_default(),
            other => r.url = yaml_scalar_text(other),
        }
    }
    if let Some(pval) = map_get(map, "parent") {
        let pm = match pval {
            YValue::Sequence(seq) => seq.first().and_then(YValue::as_mapping),
            YValue::Mapping(pm) => Some(pm),
            _ => None,
        };
        if let Some(pm) = pm {
            r.container_title = mstr(pm, "title").unwrap_or_default();
            if r.volume.is_empty() {
                r.volume = mstr(pm, "volume").unwrap_or_default();
            }
            if r.issue.is_empty() {
                r.issue = mstr(pm, "issue").unwrap_or_default();
            }
        }
    }
    if let Some(pub_v) = map_get(map, "publisher") {
        match pub_v {
            YValue::Mapping(pm) => {
                r.publisher = mstr(pm, "name").unwrap_or_default();
                r.publisher_place = mstr(pm, "location").unwrap_or_default();
            }
            other => r.publisher = yaml_scalar_text(other),
        }
    }
    if r.publisher_place.is_empty() {
        r.publisher_place = mstr(map, "location").unwrap_or_default();
    }
    if let Some(tags) = map
        .get(&YValue::String("tags".to_string()))
        .and_then(YValue::as_sequence)
    {
        for t in tags.iter().filter_map(YValue::as_str) {
            r.tags.push(t.to_string());
        }
    }
    Ok(r)
}

fn yaml_scalar_text(v: &YValue) -> String {
    match v {
        YValue::String(s) => s.clone(),
        YValue::Number(n) => n.to_string(),
        YValue::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn loose_type_to_item_type(s: &str) -> ItemType {
    match s.trim().to_ascii_lowercase().replace('_', "-").as_str() {
        "article" | "article-journal" => ItemType::ArticleJournal,
        "chapter" => ItemType::Chapter,
        "report" => ItemType::Report,
        "thesis" => ItemType::Thesis,
        "web" | "webpage" => ItemType::Webpage,
        "book" => ItemType::Book,
        "manuscript" | "preprint" => ItemType::Preprint,
        "entry" | "entry-encyclopedia" => ItemType::EntryEncyclopedia,
        "conference" | "paper-conference" | "proceedings" => ItemType::PaperConference,
        "periodical" => ItemType::Periodical,
        other => ItemType::from_str_opt(other).unwrap_or(ItemType::Document),
    }
}

fn parse_loose_date_str(s: &str) -> (Option<i32>, Option<u32>, Option<u32>) {
    let clean = s.trim().trim_start_matches('~').trim_matches('"');
    let parts: Vec<&str> = clean.split('-').collect();
    if parts.is_empty() {
        return (None, None, None);
    }
    let y = parts[0]
        .trim()
        .parse::<i32>()
        .ok()
        .filter(|y| parts[0].trim().len() == 4);
    let m = parts
        .get(1)
        .and_then(|m| m.trim().parse::<u32>().ok())
        .filter(|m| (1..=12).contains(m));
    let d = if m.is_some() {
        parts
            .get(2)
            .and_then(|d| d.trim().parse::<u32>().ok())
            .filter(|d| (1..=31).contains(d))
    } else {
        None
    };
    (y, m, d)
}

fn push_loose_persons(v: &YValue, out: &mut Vec<Author>, role: AuthorRole) {
    let items: Vec<&YValue> = match v {
        YValue::Sequence(seq) => seq.iter().collect(),
        other => vec![other],
    };
    for item in items {
        let a = match item {
            YValue::String(s) => person_from_name_str(s, role),
            YValue::Mapping(pm) => {
                let fam_or_name = mstr(pm, "name")
                    .or_else(|| mstr(pm, "family"))
                    .unwrap_or_default();
                let given = mstr(pm, "given-name").or_else(|| mstr(pm, "given"));
                match given {
                    Some(g) if !g.trim().is_empty() => {
                        let mut a = Author::person(&fam_or_name, &g);
                        if let Some(sfx) = mstr(pm, "suffix") {
                            a.suffix = sfx;
                        }
                        a.role = role;
                        a
                    }
                    _ => {
                        let mut a = Author::literal(&fam_or_name);
                        a.role = role;
                        a
                    }
                }
            }
            _ => continue,
        };
        if !a.family_name.is_empty()
            && !out.iter().any(|ex| {
                ex.role == role && ex.family_name == a.family_name && ex.given_name == a.given_name
            })
        {
            out.push(a);
        }
    }
}

fn person_from_name_str(s: &str, role: AuthorRole) -> Author {
    if let Some((first, second)) = s.split_once(',') {
        let mut a = Author::person(first.trim(), second.trim());
        a.role = role;
        a
    } else {
        let p = sitasirs_id_norm::parse_person(s);
        let mut a = if p.is_single_name {
            Author::literal(&p.family_name)
        } else {
            Author::person(&p.family_name, &p.given_name)
        };
        a.suffix = p.suffix;
        a.role = role;
        a
    }
}

// ---------------------------------------------------------------------------
// Serializer Hayagriva YAML
// ---------------------------------------------------------------------------

pub fn export_hayagriva_yaml(refs: &[Reference]) -> Result<String, FormatError> {
    let mut lib = Library::new();
    let mut side_extras: Vec<(String, Mapping)> = Vec::new();

    for (i, r) in refs.iter().enumerate() {
        let mut key = r.citekey.trim().to_string();
        if key.is_empty() {
            key = sitasirs_id_norm::generate_citekey(
                "{author}{year}{firstword}",
                &r.first_author_family().into_iter().collect::<Vec<_>>(),
                r.year,
                &r.title,
            );
        }
        if key.is_empty() {
            key = format!("sitasi{}", i + 1);
        }
        // Pastikan kunci tidak ganda di map YAML.
        let mut k = key.clone();
        let mut n = 2_u32;
        while lib.get(&k).is_some() {
            k = format!("{key}-{n}");
            n += 1;
        }
        let htype = item_type_to_entry_type(r.item_type);
        let mut e = hayagriva::Entry::new(&k, htype);
        e.set_title(r.title.clone().into());

        let auths: Vec<Person> = r
            .authors_only()
            .into_iter()
            .map(person_from_author)
            .collect();
        if !auths.is_empty() {
            e.set_authors(auths);
        }
        let eds: Vec<Person> = r
            .editors_only()
            .into_iter()
            .map(person_from_author)
            .collect();
        if !eds.is_empty() {
            e.set_editors(eds);
        }

        if let Some(y) = r.year {
            e.set_date(Date {
                year: y,
                month: r
                    .month
                    .filter(|m| (1..=12).contains(m))
                    .map(|m| (m - 1) as u8),
                day: match (r.month, r.day) {
                    (Some(m), Some(d)) if (1..=12).contains(&m) && (1..=31).contains(&d) => {
                        Some((d - 1) as u8)
                    }
                    _ => None,
                },
                approximate: false,
                season: None,
            });
        }

        if !r.doi.trim().is_empty() {
            e.set_doi(r.doi.trim().to_string());
        }
        if !r.isbn.trim().is_empty() {
            e.set_isbn(r.isbn.trim().to_string());
        }
        if !r.issn.trim().is_empty() {
            e.set_issn(r.issn.trim().to_string());
        }
        if !r.pmid.trim().is_empty() {
            e.set_pmid(r.pmid.trim().to_string());
        }
        if !r.arxiv_id.trim().is_empty() {
            e.set_arxiv(r.arxiv_id.trim().to_string());
        }
        if !r.publisher.trim().is_empty() {
            let name = hayagriva::types::FormatString::from(r.publisher.clone());
            let loc = if r.publisher_place.trim().is_empty() {
                None
            } else {
                Some(hayagriva::types::FormatString::from(
                    r.publisher_place.clone(),
                ))
            };
            e.set_publisher(Publisher::new(Some(name), loc));
        } else if !r.publisher_place.trim().is_empty() {
            e.set_publisher(Publisher::new(
                None,
                Some(hayagriva::types::FormatString::from(
                    r.publisher_place.clone(),
                )),
            ));
        }
        if !r.edition.trim().is_empty() {
            e.set_edition(MaybeTyped::String(r.edition.trim().to_string()));
        }
        if !r.pages.trim().is_empty() {
            let mt: MaybeTyped<PageRanges> = MaybeTyped::String(r.pages.trim().to_string());
            e.set_page_range(mt);
        }
        if !r.abstract_text.trim().is_empty() {
            e.set_abstract_(r.abstract_text.clone().into());
        }
        if !r.url.trim().is_empty() {
            if let Ok(parsed) = url::Url::parse(r.url.trim()) {
                let vd = parse_visit_date(&r.accessed_date);
                e.set_url(hayagriva::types::QualifiedUrl::new(parsed, vd));
            }
        }

        // Induk / kontainer untuk jurnal, bab, dan paper konferensi.
        if !r.container_title.trim().is_empty() {
            let ptype = match r.item_type {
                ItemType::Chapter
                | ItemType::Entry
                | ItemType::EntryDictionary
                | ItemType::EntryEncyclopedia => EntryType::Book,
                ItemType::PaperConference => EntryType::Proceedings,
                ItemType::ArticleNewspaper => EntryType::Newspaper,
                _ => EntryType::Periodical,
            };
            let mut parent = hayagriva::Entry::new(&k, ptype);
            parent.set_title(r.container_title.clone().into());
            if !r.volume.trim().is_empty() {
                parent.set_volume(MaybeTyped::String(r.volume.trim().to_string()));
            }
            if !r.issue.trim().is_empty() {
                parent.set_issue(MaybeTyped::String(r.issue.trim().to_string()));
            }
            e.set_parents(vec![parent]);
        } else {
            if !r.volume.trim().is_empty() {
                e.set_volume(MaybeTyped::String(r.volume.trim().to_string()));
            }
            if !r.issue.trim().is_empty() {
                e.set_issue(MaybeTyped::String(r.issue.trim().to_string()));
            }
        }

        // Field pendamping YAML (`tags`, `x-sitasi-language`, `eissn`) untuk lossless SitasiRS tanpa melanggar BCP-47 Hayagriva.
        // (`x-sitasi-language` dipakai karena `language` bawaan Hayagriva mewajibkan tag BCP-47 seperti `id`/`en`,
        // sedangkan pengguna sering menulis "Bahasa Indonesia" yang akan membuat `from_yaml_str` gagal parse.)
        let mut sm = Mapping::new();
        if !r.tags.is_empty() {
            sm.insert(
                YValue::String("tags".to_string()),
                YValue::Sequence(r.tags.iter().map(|t| YValue::String(t.clone())).collect()),
            );
        }
        if !r.language.trim().is_empty() {
            sm.insert(
                YValue::String("x-sitasi-language".to_string()),
                YValue::String(r.language.trim().to_string()),
            );
        }
        if !r.eissn.trim().is_empty() {
            sm.insert(
                YValue::String("eissn".to_string()),
                YValue::String(r.eissn.trim().to_string()),
            );
        }
        side_extras.push((k.clone(), sm));

        lib.push(&e);
    }

    let raw_yaml = hayagriva::io::to_yaml_str(&lib).map_err(|e| {
        FormatError::parse(
            "Hayagriva YAML",
            format!("Gagal serialisasi Hayagriva: {e}"),
        )
    })?;
    let mut root: YValue = serde_yaml::from_str(&raw_yaml).map_err(|e| {
        FormatError::parse("Hayagriva YAML", format!("Gagal membaca ulang YAML: {e}"))
    })?;

    if let YValue::Mapping(root_map) = &mut root {
        for (k, sm) in side_extras {
            if let Some(entry_v) = root_map.get_mut(&YValue::String(k)) {
                if let YValue::Mapping(em) = entry_v {
                    for (sk, sv) in sm {
                        if sk == YValue::String("eissn".to_string()) {
                            // Simpan eissn di dalam serial-number map agar tidak mengotori level atas.
                            let serial_key = YValue::String("serial-number".to_string());
                            if !em.contains_key(&serial_key) {
                                em.insert(serial_key.clone(), YValue::Mapping(Mapping::new()));
                            }
                            if let Some(YValue::Mapping(sn)) = em.get_mut(&serial_key) {
                                sn.insert(YValue::String("eissn".to_string()), sv);
                            }
                            continue;
                        }
                        em.insert(sk, sv);
                    }
                }
            }
        }
    }

    serde_yaml::to_string(&root)
        .map_err(|e| FormatError::parse("Hayagriva YAML", format!("Gagal menulis YAML: {e}")))
}

fn parse_visit_date(raw: &str) -> Option<Date> {
    let (y, m, d) = parse_loose_date_str(raw);
    y.map(|year| Date {
        year,
        month: m.map(|mm| (mm - 1) as u8),
        day: match (m, d) {
            (Some(_), Some(dd)) if dd >= 1 => Some((dd - 1) as u8),
            _ => None,
        },
        approximate: false,
        season: None,
    })
}

/// Mengubah daftar [`Reference`] menjadi [`hayagriva::Entry`] dengan `key` unik dan stabil
/// (dipakai oleh `csl-engine` agar pemetaan field CSL identik dengan impor/ekspor Hayagriva YAML).
pub fn reference_to_hayagriva_entries(refs: &[Reference]) -> Vec<hayagriva::Entry> {
    let mut out = Vec::with_capacity(refs.len());
    let mut used_keys = std::collections::HashSet::new();
    for (i, r) in refs.iter().enumerate() {
        let base_clean: String = r
            .citekey
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':' | '.'))
            .collect();
        let mut key = if base_clean.is_empty() {
            format!("item{}", i + 1)
        } else {
            base_clean
        };
        let orig = key.clone();
        let mut n = 2_u32;
        while used_keys.contains(&key) {
            key = format!("{orig}-{n}");
            n += 1;
        }
        used_keys.insert(key.clone());

        let htype = item_type_to_entry_type(r.item_type);
        let mut e = hayagriva::Entry::new(&key, htype);
        if !r.title.trim().is_empty() {
            e.set_title(hayagriva::types::FormatString::from(
                r.title.trim().to_string(),
            ));
        }
        let auths: Vec<Person> = r
            .authors_only()
            .into_iter()
            .map(person_from_author)
            .collect();
        if !auths.is_empty() {
            e.set_authors(auths);
        }
        let eds: Vec<Person> = r
            .editors_only()
            .into_iter()
            .map(person_from_author)
            .collect();
        if !eds.is_empty() {
            e.set_editors(eds);
        }
        if let Some(y) = r.year {
            e.set_date(Date {
                year: y,
                month: r
                    .month
                    .filter(|m| (1..=12).contains(m))
                    .map(|m| (m - 1) as u8),
                day: match (r.month, r.day) {
                    (Some(m), Some(d)) if (1..=12).contains(&m) && (1..=31).contains(&d) => {
                        Some((d - 1) as u8)
                    }
                    _ => None,
                },
                approximate: false,
                season: None,
            });
        }
        if !r.doi.trim().is_empty() {
            if let Some(nd) = normalize_doi(&r.doi) {
                e.set_doi(nd);
            } else {
                e.set_doi(r.doi.trim().to_string());
            }
        }
        if !r.isbn.trim().is_empty() {
            e.set_isbn(r.isbn.trim().to_string());
        }
        if !r.pmid.trim().is_empty() {
            e.set_pmid(r.pmid.trim().to_string());
        }
        if !r.arxiv_id.trim().is_empty() {
            e.set_arxiv(r.arxiv_id.trim().to_string());
        }
        if !r.publisher.trim().is_empty() || !r.publisher_place.trim().is_empty() {
            let name = if r.publisher.trim().is_empty() {
                None
            } else {
                Some(hayagriva::types::FormatString::from(
                    r.publisher.trim().to_string(),
                ))
            };
            let loc = if r.publisher_place.trim().is_empty() {
                None
            } else {
                Some(hayagriva::types::FormatString::from(
                    r.publisher_place.trim().to_string(),
                ))
            };
            e.set_publisher(Publisher::new(name, loc));
        }
        if !r.edition.trim().is_empty() {
            e.set_edition(MaybeTyped::String(r.edition.trim().to_string()));
        }
        if !r.pages.trim().is_empty() {
            e.set_page_range(MaybeTyped::String(r.pages.trim().replace('–', "-")));
        }
        if !r.abstract_text.trim().is_empty() {
            e.set_abstract_(hayagriva::types::FormatString::from(
                r.abstract_text.trim().to_string(),
            ));
        }
        if !r.url.trim().is_empty() {
            if let Ok(u) = url::Url::parse(r.url.trim()) {
                let vd = parse_visit_date(&r.accessed_date);
                e.set_url(hayagriva::types::QualifiedUrl::new(u, vd));
            }
        }

        let issn_val = if !r.issn.trim().is_empty() {
            Some(r.issn.trim().to_string())
        } else {
            normalize_issn(&r.eissn)
        };
        if !r.container_title.trim().is_empty() {
            let ptype = match r.item_type {
                ItemType::Chapter
                | ItemType::Entry
                | ItemType::EntryDictionary
                | ItemType::EntryEncyclopedia => EntryType::Book,
                ItemType::PaperConference => EntryType::Proceedings,
                ItemType::ArticleNewspaper => EntryType::Newspaper,
                _ => EntryType::Periodical,
            };
            let mut parent = hayagriva::Entry::new(&format!("{key}-parent"), ptype);
            parent.set_title(hayagriva::types::FormatString::from(
                r.container_title.trim().to_string(),
            ));
            if !r.volume.trim().is_empty() {
                parent.set_volume(MaybeTyped::String(r.volume.trim().to_string()));
            }
            if !r.issue.trim().is_empty() {
                parent.set_issue(MaybeTyped::String(r.issue.trim().to_string()));
            }
            if let Some(iv) = &issn_val {
                parent.set_issn(iv.clone());
            }
            e.set_parents(vec![parent]);
        } else {
            if !r.volume.trim().is_empty() {
                e.set_volume(MaybeTyped::String(r.volume.trim().to_string()));
            }
            if !r.issue.trim().is_empty() {
                e.set_issue(MaybeTyped::String(r.issue.trim().to_string()));
            }
            if let Some(iv) = &issn_val {
                e.set_issn(iv.clone());
            }
        }
        out.push(e);
    }
    out
}
