//! Klasifikasi kode field (`ADDIN CSL_CITATION`, Zotero, Mendeley Desktop) dan konversi *traveling library*
//! `itemData` di dalam `CSL_CITATION` menjadi referensi `core-model::Reference` untuk diimpor ke library.

use serde_json::{Map, Value, json};
use sitasirs_core_model::{MetadataSource, Reference, VerificationStatus, generate_short_id};
use sitasirs_id_norm::{generate_citekey, normalize_doi, title_similarity};

use crate::ooxml::ParsedDocxField;

/// Asal-usul field ADDIN sitasi/daftar pustaka.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldOrigin {
    SitasiCitation,
    SitasiBibliography,
    ZoteroCitation,
    ZoteroBibliography,
    MendeleyCitation,
    MendeleyBibliography,
    OtherAddin,
    NonAddin,
}

impl FieldOrigin {
    pub fn is_citation(self) -> bool {
        matches!(
            self,
            Self::SitasiCitation | Self::ZoteroCitation | Self::MendeleyCitation
        )
    }

    pub fn is_bibliography(self) -> bool {
        matches!(
            self,
            Self::SitasiBibliography | Self::ZoteroBibliography | Self::MendeleyBibliography
        )
    }

    pub fn is_sitasirs(self) -> bool {
        matches!(self, Self::SitasiCitation | Self::SitasiBibliography)
    }

    pub fn is_any_citation_or_bibliography(self) -> bool {
        self.is_citation() || self.is_bibliography()
    }
}

/// Mencari objek JSON seimbang pertama `{ ... }` di dalam instruksi field (tahan instruksi Zotero yang
/// tidak punya spasi sebelum `{` dan suffix acak `"RND98371"` sesudah `}` maupun tanda kutip `"` di dalam string).
pub fn extract_balanced_json_object(s: &str) -> Option<&str> {
    let bytes = s.as_bytes();
    let start = bytes.iter().position(|b| *b == b'{')?;
    let mut depth: i32 = 0;
    let mut in_string = false;
    let mut escaped = false;
    let mut i = start;
    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
        } else {
            match b {
                b'"' => in_string = true,
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return s.get(start..=i);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

pub fn classify_field_code(code: &str) -> FieldOrigin {
    let t = code.trim();
    let u = t.to_ascii_uppercase();

    if u.contains("ZOTERO_ITEM") || (u.contains("ZOTERO") && u.contains("CSL_CITATION")) {
        return FieldOrigin::ZoteroCitation;
    }
    if u.contains("ZOTERO_BIBL") || u.contains("ZOTERO") && u.contains("CSL_BIBLIOGRAPHY") {
        return FieldOrigin::ZoteroBibliography;
    }

    // Deteksi Mendeley: instruksi `ADDIN Mendeley Bibliography ...` atau CSL_CITATION dengan `properties.mendeley`.
    let before_json = match t.find('{') {
        Some(p) => t.get(..p).unwrap_or(""),
        None => t,
    };
    let prefix_has_mendeley = before_json.to_ascii_lowercase().contains("mendeley");
    let lower_all = t.to_ascii_lowercase();

    if u.contains("CSL_BIBLIOGRAPHY") {
        if prefix_has_mendeley || lower_all.contains("mendeley") {
            return FieldOrigin::MendeleyBibliography;
        }
        return FieldOrigin::SitasiBibliography;
    }

    if u.contains("CSL_CITATION") {
        if prefix_has_mendeley || lower_all.contains("mendeley.com/documents") {
            return FieldOrigin::MendeleyCitation;
        }
        if let Some(js) = extract_balanced_json_object(t) {
            if let Ok(v) = serde_json::from_str::<Value>(js) {
                if v.get("properties")
                    .and_then(|p| p.get("mendeley"))
                    .is_some()
                {
                    return FieldOrigin::MendeleyCitation;
                }
                // Juga cek URI mendeley bila pengguna menghapus properties lama namun mempertahankan uris.
                let s = v.to_string().to_ascii_lowercase();
                if s.contains("mendeley.com/documents") {
                    return FieldOrigin::MendeleyCitation;
                }
            }
        }
        return FieldOrigin::SitasiCitation;
    }

    if u.starts_with("ADDIN") {
        return FieldOrigin::OtherAddin;
    }
    FieldOrigin::NonAddin
}

pub fn is_bibliography_code(code: &str) -> bool {
    classify_field_code(code).is_bibliography()
}

pub fn is_sitasirs_citation_code(code: &str) -> bool {
    classify_field_code(code) == FieldOrigin::SitasiCitation
}

/// Satu item referensi dalam satu klaster sitasi `CSL_CITATION`.
#[derive(Debug, Clone)]
pub struct CitationItemData {
    pub reference: Reference,
    /// ID `citationItems[i].id` asli di JSON (bisa berupa angka/string milik Zotero/Mendeley atau ID SitasiRS).
    pub external_item_id: String,
    /// `reference_id` internal SitasiRS bila field ini dibuat SitasiRS (agar penggantian ref tetap tepat).
    pub local_reference_id: Option<String>,
    pub locator: Option<String>,
    pub label: Option<String>,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub suppress_author: bool,
    pub uris: Vec<String>,
}

impl CitationItemData {
    pub fn from_reference(r: &Reference) -> Self {
        let item_id = r.extra_str("csl_item_id").unwrap_or_else(|| {
            if r.citekey.trim().is_empty() {
                r.id.clone()
            } else {
                r.citekey.clone()
            }
        });
        let mut uris = Vec::new();
        if !r.doi.trim().is_empty() {
            let d = normalize_doi(&r.doi).unwrap_or_else(|| r.doi.trim().to_ascii_lowercase());
            uris.push(format!("https://doi.org/{d}"));
        } else if !r.id.trim().is_empty() {
            uris.push(format!("https://sitasirs.local/items/{}", r.id.trim()));
        }
        Self {
            reference: r.clone(),
            external_item_id: item_id,
            local_reference_id: if r.id.trim().is_empty() {
                None
            } else {
                Some(r.id.clone())
            },
            locator: None,
            label: None,
            prefix: None,
            suffix: None,
            suppress_author: false,
            uris,
        }
    }
}

/// Klaster sitasi CSL (`citationItems` + `properties`) di dalam satu field `ADDIN CSL_CITATION`.
#[derive(Debug, Clone)]
pub struct CitationClusterData {
    pub citation_id: String,
    pub items: Vec<CitationItemData>,
    pub is_note: bool,
}

impl CitationClusterData {
    pub fn new(items: Vec<CitationItemData>) -> Self {
        Self {
            citation_id: format!("csit_{}", generate_short_id()),
            items,
            is_note: false,
        }
    }

    pub fn references(&self) -> Vec<Reference> {
        self.items.iter().map(|it| it.reference.clone()).collect()
    }
}

/// JSON kanonis CSL-Citation 1.0 yang valid untuk dibaca SitasiRS maupun add-in CSL lain (itemData lengkap!).
pub fn citation_cluster_to_json(cluster: &CitationClusterData, formatted_plain: &str) -> Value {
    let mut cit_items: Vec<Value> = Vec::with_capacity(cluster.items.len());
    let mut meta_items: Vec<Value> = Vec::with_capacity(cluster.items.len());

    for it in &cluster.items {
        let mut item_data = it.reference.to_csl_json();
        if let Some(obj) = item_data.as_object_mut() {
            obj.insert("id".to_string(), Value::String(it.external_item_id.clone()));
        }

        let mut ci = Map::new();
        ci.insert("id".to_string(), Value::String(it.external_item_id.clone()));
        if !it.uris.is_empty() {
            ci.insert(
                "uris".to_string(),
                Value::Array(it.uris.iter().cloned().map(Value::String).collect()),
            );
        }
        ci.insert("itemData".to_string(), item_data);
        if let Some(loc) = it
            .locator
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            ci.insert("locator".to_string(), Value::String(loc.to_string()));
        }
        if let Some(lbl) = it.label.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            ci.insert("label".to_string(), Value::String(lbl.to_string()));
        }
        if let Some(pfx) = it.prefix.as_deref().filter(|s| !s.is_empty()) {
            ci.insert("prefix".to_string(), Value::String(pfx.to_string()));
        }
        if let Some(sfx) = it.suffix.as_deref().filter(|s| !s.is_empty()) {
            ci.insert("suffix".to_string(), Value::String(sfx.to_string()));
        }
        if it.suppress_author {
            ci.insert("suppress-author".to_string(), Value::Bool(true));
        }
        cit_items.push(Value::Object(ci));

        meta_items.push(json!({
            "reference_id": it.local_reference_id.clone().or(Some(it.reference.id.clone())),
            "suppress_author": it.suppress_author,
        }));
    }

    json!({
        "citationID": cluster.citation_id,
        "properties": {
            "formattedCitation": formatted_plain,
            "plainTextFormattedCitation": formatted_plain,
            "noteIndex": i32::from(cluster.is_note),
            "sitasirs": {
                "version": env!("CARGO_PKG_VERSION"),
                "items": meta_items
            }
        },
        "citationItems": cit_items,
        "schema": "https://github.com/citation-style-language/schema/raw/master/csl-citation.json"
    })
}

/// Mengubah `cluster` menjadi string kode field lengkap dimulai dengan `ADDIN CSL_CITATION {...}`.
pub fn build_csl_citation_code(cluster: &CitationClusterData, formatted_plain: &str) -> String {
    let val = citation_cluster_to_json(cluster, formatted_plain);
    let js = serde_json::to_string(&val).unwrap_or_else(|_| "{}".to_string());
    format!("ADDIN CSL_CITATION {js}")
}

/// Fallback parser teks bila diperlukan judul sitasi polos (ringkas).
pub fn build_sitasis_citation_plain_fallback(ref_items: &[Reference]) -> String {
    let names: Vec<String> = ref_items
        .iter()
        .map(|r| {
            let first = r
                .authors_only()
                .first()
                .map(|a| a.display_family())
                .unwrap_or_else(|| "Anonim".to_string());
            let year = r
                .year
                .map(|y| y.to_string())
                .unwrap_or_else(|| "t.t.".to_string());
            format!("{first}, {year}")
        })
        .collect();
    format!("({})", names.join("; "))
}

/// Instruksi daftar pustaka SitasiRS (`ADDIN CSL_BIBLIOGRAPHY` yang di dalamnya kita sisipkan identitas gaya
/// sebagai komentar JSON opsional dalam kode field? Word menampilkan `Field.Code` apa adanya; standar SitasiRS
/// menggunakan `ADDIN CSL_BIBLIOGRAPHY {"style": "..."}` — tetap dianggap valid ADDIN oleh Word).
pub fn build_csl_bibliography_code(style_id: &str, locale_tag: &str) -> String {
    let obj = json!({
        "style": style_id,
        "locale": locale_tag,
        "sitasirs": true,
    });
    let js = serde_json::to_string(&obj).unwrap_or_else(|_| "{}".to_string());
    format!("ADDIN CSL_BIBLIOGRAPHY {js}")
}

fn s_opt(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub fn parse_citation_json(val: &Value) -> Option<CitationClusterData> {
    let citation_id = s_opt(val.get("citationID"))
        .or_else(|| s_opt(val.get("citationId")))
        .unwrap_or_else(|| format!("parsed_{}", generate_short_id()));
    let is_note = val
        .get("properties")
        .and_then(|p| p.get("noteIndex"))
        .and_then(Value::as_u64)
        .map(|n| n > 0)
        .unwrap_or(false);

    let mut items: Vec<CitationItemData> = Vec::new();
    let arr = val.get("citationItems").and_then(Value::as_array)?;
    for (idx, ci) in arr.iter().enumerate() {
        // Beberapa CSL_CITATION hanya menyertakan `id` + `itemData` opsional.
        let ref_item = if let Some(idata) = ci.get("itemData").filter(|d| d.is_object()) {
            Reference::from_csl_json(idata)
        } else {
            Reference {
                title: format!(
                    "Referensi (tanpa itemData tertanam: {})",
                    ci.get("id").and_then(Value::as_str).unwrap_or("item")
                ),
                citekey: ci
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                metadata_source: MetadataSource::CslJson,
                verification_status: VerificationStatus::NeedsReview,
                ..Reference::default()
            }
        };

        let external_id = match ci.get("id") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            _ => ref_item.citekey.clone(),
        };
        let uris: Vec<String> = ci
            .get("uris")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();

        items.push(CitationItemData {
            reference: ref_item,
            external_item_id: external_id,
            local_reference_id: None,
            locator: s_opt(ci.get("locator")),
            label: s_opt(ci.get("label")),
            prefix: s_opt(ci.get("prefix")),
            suffix: s_opt(ci.get("suffix")),
            suppress_author: ci
                .get("suppress-author")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            uris,
        });

        let _ = idx;
    }

    // Ambil metadata SitasiRS internal (reference_id lokal & suppress-author terpisah dari CSL klasik).
    if let Some(meta_items) = val
        .get("properties")
        .and_then(|p| p.get("sitasirs"))
        .and_then(|s| s.get("items"))
        .and_then(Value::as_array)
    {
        for (i, m) in meta_items.iter().enumerate() {
            if let Some(ci) = items.get_mut(i) {
                ci.local_reference_id = s_opt(m.get("reference_id"));
                if m.get("suppress_author")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    ci.suppress_author = true;
                }
            }
        }
    }

    if items.is_empty() {
        return None;
    }
    Some(CitationClusterData {
        citation_id,
        items,
        is_note,
    })
}

pub fn extract_citation_data(code: &str) -> Option<CitationClusterData> {
    let u = code.to_ascii_uppercase();
    if !u.contains("CSL_CITATION") {
        return None;
    }
    let js_str = extract_balanced_json_object(code)?;
    let val: Value = serde_json::from_str(js_str).ok()?;
    parse_citation_json(&val)
}

pub fn extract_citations_from_fields(fields: &[ParsedDocxField]) -> Vec<CitationClusterData> {
    fields
        .iter()
        .filter(|f| classify_field_code(&f.code).is_citation())
        .filter_map(|f| extract_citation_data(&f.code))
        .collect()
}

#[derive(Debug, Clone, Default)]
pub struct ImportTravelingResult {
    /// Referensi baru (belum ada di library pengguna) yang dapat diimpor ke `LibraryDb` (`import_references_batch`).
    pub new_references: Vec<Reference>,
    /// Daftar `(reference_id_lama_di_itemData, id_di_library)` untuk memetakan ulang field setelah impor.
    pub mapped_existing: Vec<(String, String)>,
    /// Jumlah item `itemData` yang dilewati karena sudah ada di library (berdasarkan DOI atau judul mirip ≥ 92%).
    pub duplicates_skipped: usize,
}

fn has_matching_reference(cand: &Reference, existing: &[Reference]) -> Option<String> {
    let cand_doi = normalize_doi(&cand.doi);
    if let Some(cd) = &cand_doi {
        if !cd.is_empty() {
            for r in existing {
                if normalize_doi(&r.doi).as_ref() == Some(cd) {
                    return Some(r.id.clone());
                }
            }
        }
    }
    let cand_title = cand.title.trim().to_lowercase();
    if !cand_title.is_empty() {
        for r in existing {
            if r.title.trim().to_lowercase() == cand_title {
                return Some(r.id.clone());
            }
            let sim = title_similarity(&cand.title, &r.title);
            if sim >= 0.92 {
                let year_close = match (cand.year, r.year) {
                    (Some(a), Some(b)) => (a - b).abs() <= 1,
                    _ => true,
                };
                if year_close {
                    return Some(r.id.clone());
                }
            }
        }
    }
    None
}

/// Mengumpulkan seluruh `itemData` dari field sitasi (Zotero `ZOTERO_ITEM`, Mendeley `CSL_CITATION` klasik,
/// dan `CSL_CITATION` standar), menghapus duplikat terhadap `existing_library` (`id` unik digenerate ulang
/// bila kosong/bentrok) dan menandai `MetadataSource` sesuai asal dokumen.
pub fn import_traveling_library(
    fields: &[ParsedDocxField],
    existing_library: &[Reference],
) -> ImportTravelingResult {
    let mut res = ImportTravelingResult::default();
    let mut all_known: Vec<Reference> = existing_library.to_vec();

    for f in fields {
        let origin = classify_field_code(&f.code);
        if !origin.is_citation() {
            continue;
        }
        let Some(cluster) = extract_citation_data(&f.code) else {
            continue;
        };

        for item in cluster.items {
            let mut r = item.reference;
            if let Some(found_id) = has_matching_reference(&r, &all_known) {
                res.mapped_existing.push((item.external_item_id, found_id));
                res.duplicates_skipped += 1;
                continue;
            }

            let fallback_id = sitasirs_core_model::generate_id();
            r.id = fallback_id.clone();
            match origin {
                FieldOrigin::ZoteroCitation => r.metadata_source = MetadataSource::ZoteroMigration,
                FieldOrigin::MendeleyCitation => {
                    r.metadata_source = MetadataSource::MendeleyMigration
                }
                _ => {}
            }
            r.verification_status = VerificationStatus::NeedsReview;
            r.verification_reason = format!(
                "Diimpor dari traveling library {} di field dokumen Word — metadata dikonfirmasi dari itemData tertanam.",
                match origin {
                    FieldOrigin::ZoteroCitation => "Zotero",
                    FieldOrigin::MendeleyCitation => "Mendeley Desktop",
                    _ => "CSL_CITATION",
                }
            );
            r.confidence_score = 80;
            if r.title.trim().is_empty() {
                r.title = "Referensi tanpa judul dari traveling library".to_string();
            }
            {
                let fams: Vec<String> = r
                    .authors_only()
                    .iter()
                    .map(|a| a.display_family())
                    .collect();
                let ck = generate_citekey("{author}{year}{firstword}", &fams, r.year, &r.title);
                if !ck.trim().is_empty() {
                    r.citekey = ck;
                }
            }
            if let Some(u) = item.uris.iter().find(|u| !u.trim().is_empty()) {
                r.set_extra_str("traveling_uri", u);
            }

            all_known.push(r.clone());
            res.mapped_existing
                .push((item.external_item_id, r.id.clone()));
            res.new_references.push(r);
        }
    }

    res
}
