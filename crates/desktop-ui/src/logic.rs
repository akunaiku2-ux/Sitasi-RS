//! Logika murni tanpa GUI untuk penyaringan referensi, navigasi seleksi, pohon koleksi,
//! dan pengenalan format berkas — diunit-test penuh dan dijalankan pada CI Windows.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use sitasirs_core_model::{Collection, Reference};

/// Membentuk representasi teks gabungan referensi untuk pencarian cepat lokal.
fn build_haystack(r: &Reference) -> String {
    let mut hay = format!(
        "{} {} {} https://doi.org/{} {} {} {} {}",
        r.title.to_lowercase(),
        r.citekey.to_lowercase(),
        r.doi.to_lowercase(),
        r.doi.to_lowercase(),
        r.container_title.to_lowercase(),
        r.publisher.to_lowercase(),
        r.pmid.to_lowercase(),
        r.isbn.to_lowercase(),
    );
    if let Some(y) = r.year {
        hay.push(' ');
        hay.push_str(&y.to_string());
    }
    if !r.url.is_empty() {
        hay.push(' ');
        hay.push_str(&r.url.to_lowercase());
    }
    if !r.issn.is_empty() {
        hay.push(' ');
        hay.push_str(&r.issn.to_lowercase());
    }
    if !r.eissn.is_empty() {
        hay.push(' ');
        hay.push_str(&r.eissn.to_lowercase());
    }
    for a in &r.authors {
        hay.push(' ');
        hay.push_str(&a.family_name.to_lowercase());
        if !a.given_name.is_empty() {
            hay.push(' ');
            hay.push_str(&a.given_name.to_lowercase());
        }
        if let Some(lit) = &a.literal_name {
            hay.push(' ');
            hay.push_str(&lit.to_lowercase());
        }
    }
    for t in &r.tags {
        hay.push(' ');
        hay.push_str(&t.to_lowercase());
    }
    hay
}

/// Filter lokal di memori dengan normalisasi DOI:
/// menangani query `https://doi.org/...`, `https://dx.doi.org/...`, `doi:10....`, atau `10....` secara benar
/// (bug v0.1.0: menempel URL DOI penuh di pencarian membuat item dengan DOI tersebut tidak pernah cocok).
pub(crate) fn filter_references_by_query(refs: &[Reference], query: &str) -> Vec<Reference> {
    let words: Vec<String> = query
        .split_whitespace()
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    if words.is_empty() {
        return refs.to_vec();
    }

    fn extract_doi_token(w: &str) -> Option<String> {
        if let Some(d) = sitasirs_id_norm::normalize_doi(w) {
            return Some(d);
        }
        let trimmed = w.trim_matches(['"', '<', '>', '(', ')', ',', ';']);
        sitasirs_id_norm::normalize_doi(trimmed)
    }

    let compiled: Vec<Option<String>> = words
        .iter()
        .map(|w| extract_doi_token(w.as_str()))
        .collect();

    refs.iter()
        .filter(|r| {
            let hay = build_haystack(r);
            words.iter().zip(&compiled).all(|(w, doi_opt)| {
                if let Some(d) = doi_opt {
                    return hay.contains(d.as_str()) || r.url.to_lowercase().contains(d.as_str());
                }
                hay.contains(w.to_lowercase().as_str())
            })
        })
        .cloned()
        .collect()
}

/// Mengubah daftar koleksi datar menjadi baris pohon yang terurut dengan `depth` indentasi.
/// `bool` ketiga menandakan apakah koleksi punya anak langsung (untuk panah expand/collapse).
/// Hanya anak dari folder yang sedang di-expand (`expanded`) yang ditampilkan.
pub(crate) fn build_collection_rows(
    cols: &[Collection],
    expanded: &BTreeSet<String>,
) -> Vec<(Collection, usize, bool)> {
    let known: BTreeSet<&str> = cols.iter().map(|c| c.id.as_str()).collect();
    let mut children_of: BTreeMap<String, Vec<&Collection>> = BTreeMap::new();
    let mut roots: Vec<&Collection> = Vec::new();

    for c in cols {
        let parent_key = c
            .parent_id
            .as_deref()
            .filter(|pid| known.contains(pid) && *pid != c.id.as_str());
        if let Some(pk) = parent_key {
            children_of.entry(pk.to_string()).or_default().push(c);
        } else {
            roots.push(c);
        }
    }

    // Koleksi yang dapat dijangkau dari `roots` secara struktural (abaikan status expand/collapse),
    // dipakai untuk membedakan "anak tersembunyi karena folder tertutup" dari "node terjebak siklus induk".
    let mut structurally_reachable: BTreeSet<String> = BTreeSet::new();
    let mut stack: Vec<&Collection> = roots.clone();
    while let Some(col) = stack.pop() {
        if !structurally_reachable.insert(col.id.clone()) {
            continue;
        }
        if let Some(kids) = children_of.get(&col.id) {
            for &k in kids {
                if !structurally_reachable.contains(&k.id) {
                    stack.push(k);
                }
            }
        }
    }

    fn walk_list(
        items: &[&Collection],
        depth: usize,
        children_of: &BTreeMap<String, Vec<&Collection>>,
        expanded: &BTreeSet<String>,
        visited: &mut BTreeSet<String>,
        out: &mut Vec<(Collection, usize, bool)>,
    ) {
        for &col in items {
            if !visited.insert(col.id.clone()) {
                continue;
            }
            let hc = children_of.get(&col.id).is_some_and(|v| !v.is_empty());
            out.push((col.clone(), depth, hc));
            if hc && expanded.contains(&col.id) {
                if let Some(kids) = children_of.get(&col.id) {
                    walk_list(kids, depth + 1, children_of, expanded, visited, out);
                }
            }
        }
    }

    let mut out = Vec::new();
    let mut visited = BTreeSet::new();
    walk_list(&roots, 0, &children_of, expanded, &mut visited, &mut out);
    // Fallback anti-siklus: hanya untuk node dalam lingkaran induk yang tidak menjangkau akar
    // (bukan anak dari folder yang sedang di-collapse), tetap tampilkan sekali di tingkat akar.
    for c in cols {
        if !structurally_reachable.contains(&c.id) && !visited.contains(&c.id) {
            walk_list(
                std::slice::from_ref(&c),
                0,
                &children_of,
                expanded,
                &mut visited,
                &mut out,
            );
        }
    }
    out
}

/// Jalur breadcrumb nama koleksi dari akar ke koleksi target (mis. `"Skripsi › Bab 1"`).
pub(crate) fn collection_breadcrumb(cols: &[Collection], id: &str) -> String {
    let mut names = Vec::new();
    let mut cur = Some(id.to_string());
    let mut seen = BTreeSet::new();
    while let Some(cid) = cur {
        if !seen.insert(cid.clone()) {
            break;
        }
        if let Some(found) = cols.iter().find(|c| c.id == cid) {
            names.push(found.name.clone());
            cur = found.parent_id.clone();
        } else {
            break;
        }
    }
    names.reverse();
    names.join(" › ")
}

/// Hasil komputasi seleksi baris klik standar aplikasi pustaka (Zotero/Mendeley/OS).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ClickSelection {
    pub checked: BTreeSet<String>,
    pub primary: Option<String>,
    pub anchor: Option<usize>,
}

/// Komputasi murni seleksi baris untuk klik biasa, Ctrl+klik, dan Shift+klik.
/// - Klik biasa: hanya baris itu terpilih.
/// - Ctrl+klik: tambah/kurangi baris dari kumpulan pilihan (multi-select).
/// - Shift+klik: pilih rentang dari baris anchor ke baris yang diklik.
pub(crate) fn compute_click_selection(
    visible_ids: &[String],
    current_checked: &BTreeSet<String>,
    clicked_id: &str,
    clicked_idx: usize,
    ctrl: bool,
    shift: bool,
    anchor: Option<usize>,
) -> ClickSelection {
    if shift && !ctrl && !visible_ids.is_empty() {
        let last = visible_ids.len() - 1;
        let a = anchor.unwrap_or(clicked_idx).min(last);
        let ci = clicked_idx.min(last);
        let lo = a.min(ci);
        let hi = a.max(ci);
        let mut set = BTreeSet::new();
        for id in &visible_ids[lo..=hi] {
            set.insert(id.clone());
        }
        return ClickSelection {
            checked: set,
            primary: Some(clicked_id.to_string()),
            anchor: Some(a),
        };
    }

    if ctrl {
        let mut set = current_checked.clone();
        if set.contains(clicked_id) {
            set.remove(clicked_id);
        } else {
            set.insert(clicked_id.to_string());
        }
        let primary = if set.contains(clicked_id) {
            Some(clicked_id.to_string())
        } else {
            visible_ids
                .iter()
                .find(|id| set.contains(*id))
                .cloned()
                .or_else(|| set.iter().next().cloned())
        };
        return ClickSelection {
            checked: set,
            primary,
            anchor: Some(clicked_idx),
        };
    }

    let mut set = BTreeSet::new();
    set.insert(clicked_id.to_string());
    ClickSelection {
        checked: set,
        primary: Some(clicked_id.to_string()),
        anchor: Some(clicked_idx),
    }
}

/// Menjaga agar seleksi selalu konsisten dengan item yang tampil pada tampilan saat ini
/// (memperbaiki bug v0.1.0 di mana panel kanan tetap menampilkan item yang tidak ada di tengah).
pub(crate) fn reconcile_checked_primary(
    visible_ids: &[String],
    checked_ids: &BTreeSet<String>,
    selected_id: Option<&str>,
) -> (BTreeSet<String>, Option<String>) {
    let visible_set: BTreeSet<&str> = visible_ids.iter().map(String::as_str).collect();
    let next_checked: BTreeSet<String> = checked_ids
        .iter()
        .filter(|id| visible_set.contains(id.as_str()))
        .cloned()
        .collect();

    // Tidak pernah memasukkan item baru ke `checked_ids` secara paksa;
    // hanya menjamin `selected_id` selalu menunjuk ke baris yang tampil (bukan hantu).
    let next_primary = selected_id
        .filter(|sid| visible_set.contains(*sid))
        .map(str::to_string)
        .or_else(|| {
            visible_ids
                .iter()
                .find(|id| next_checked.contains(*id))
                .cloned()
        })
        .or_else(|| visible_ids.first().cloned());
    (next_checked, next_primary)
}

/// Daftar ID tujuan aksi (sitasi, hapus, masukkan koleksi, ekspor) dalam urutan tampilan yang stabil.
pub(crate) fn resolve_action_ids(
    visible_ids: &[String],
    checked_ids: &BTreeSet<String>,
    selected_id: Option<&str>,
) -> Vec<String> {
    if !checked_ids.is_empty() {
        let mut out: Vec<String> = visible_ids
            .iter()
            .filter(|id| checked_ids.contains(*id))
            .cloned()
            .collect();
        for id in checked_ids {
            if !out.contains(id) {
                out.push(id.clone());
            }
        }
        out
    } else if let Some(sid) = selected_id {
        vec![sid.to_string()]
    } else {
        Vec::new()
    }
}

/// Mengubah string warna hex `#RRGGBB` (warna tag di SQLite) menjadi `Color32`.
pub(crate) fn parse_hex_color(raw: &str) -> Option<egui::Color32> {
    let clean = raw.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(clean, 16).ok()?;
    Some(egui::Color32::from_rgb(
        ((v >> 16) & 0xFF) as u8,
        ((v >> 8) & 0xFF) as u8,
        (v & 0xFF) as u8,
    ))
}

/// Ekstensi file PDF (case-insensitive).
pub(crate) fn is_pdf_path(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
}

/// Ekstensi berkas referensi yang didukung `sitasirs_formats` (sesuai alur impor).
pub(crate) fn is_biblio_path(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "bib" | "ris" | "enw" | "nbib" | "json" | "yml" | "yaml"
        )
    })
}

/// Menyesuaikan penampilan DOI pada teks pratinjau sitasi/daftar pustaka sesuai `AppConfig::doi_as_url`.
/// Saat `doi_as_url` = false, prefix URL `https://doi.org/` diganti menjadi `doi:` (tanpa mengubah
/// bentuk ` doi: ` milik gaya IEEE yang sudah tidak berbentuk URL).
pub(crate) fn format_doi_display(text: &str, doi_as_url: bool) -> String {
    if doi_as_url {
        text.to_string()
    } else {
        text.replace("https://doi.org/", "doi:")
            .replace("http://doi.org/", "doi:")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sitasirs_core_model::{Author, VerificationStatus};

    fn sample_ref() -> Reference {
        Reference {
            title:
                "\"Unseen and unheard\": recognition and its role in shaping administrative burden"
                    .to_string(),
            doi: "10.1093/jopart/muag033".to_string(),
            container_title: "Journal of Public Administration Research and Theory".to_string(),
            year: Some(2026),
            citekey: "tarshish2026unseen".to_string(),
            authors: vec![Author::person("Tarshish", "Nicole")],
            tags: vec!["birokrasi".to_string()],
            verification_status: VerificationStatus::Verified,
            ..Reference::default()
        }
    }

    fn col(id: &str, name: &str, parent: Option<&str>) -> Collection {
        Collection {
            id: id.to_string(),
            name: name.to_string(),
            parent_id: parent.map(str::to_string),
            sort_order: 0,
            created_at: "2026-12-20T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn search_accepts_full_doi_url_from_screenshot_bug() {
        let refs = vec![sample_ref()];
        assert_eq!(refs[0].doi, "10.1093/jopart/muag033");
        assert_eq!(
            filter_references_by_query(&refs, "https://doi.org/10.1093/jopart/muag033").len(),
            1,
            "URL https://doi.org/... harus menemukan referensi berdasarkan DOI!"
        );
        assert_eq!(
            filter_references_by_query(&refs, "http://dx.doi.org/10.1093/JOPART/muag033").len(),
            1
        );
        assert_eq!(
            filter_references_by_query(&refs, "doi:10.1093/jopart/muag033").len(),
            1
        );
        assert_eq!(
            filter_references_by_query(&refs, "10.1093/jopart/muag033").len(),
            1
        );
        assert_eq!(
            filter_references_by_query(&refs, "https://doi.org/10.9999/tidak-ada").len(),
            0
        );
    }

    #[test]
    fn search_matches_given_name_year_tag_and_multi_terms() {
        let refs = vec![sample_ref()];
        assert_eq!(filter_references_by_query(&refs, "nicole").len(), 1);
        assert_eq!(filter_references_by_query(&refs, "2026 tarshish").len(), 1);
        assert_eq!(filter_references_by_query(&refs, "birokrasi").len(), 1);
        assert_eq!(
            filter_references_by_query(&refs, "unseen tarshish").len(),
            1
        );
        assert_eq!(filter_references_by_query(&refs, "antartika").len(), 0);
        assert_eq!(filter_references_by_query(&refs, "   ").len(), 1);
    }

    #[test]
    fn collection_tree_respects_nesting_and_expansion() {
        let cols = vec![
            col("a", "Induk A", None),
            col("b", "Anak B", Some("a")),
            col("c", "Cucu C", Some("b")),
            col("d", "Induk D", None),
        ];
        let expanded_empty = BTreeSet::new();
        let rows = build_collection_rows(&cols, &expanded_empty);
        assert_eq!(rows.len(), 2, "Saat tertutup hanya koleksi akar tampil");
        assert_eq!(rows[0].0.id, "a");
        assert_eq!(rows[0].1, 0);
        assert!(rows[0].2, "Koleksi A punya anak");

        let mut expanded = BTreeSet::new();
        expanded.insert("a".to_string());
        let rows2 = build_collection_rows(&cols, &expanded);
        let ids: Vec<&str> = rows2.iter().map(|r| r.0.id.as_str()).collect();
        assert_eq!(ids, vec!["a", "b", "d"]);
        assert_eq!(rows2[1].1, 1, "Anak memiliki indentasi depth 1");

        expanded.insert("b".to_string());
        let rows3 = build_collection_rows(&cols, &expanded);
        assert_eq!(rows3.len(), 4);
        assert_eq!(rows3[2].0.id, "c");
        assert_eq!(rows3[2].1, 2);
        assert!(!rows3[2].2);
    }

    #[test]
    fn collection_tree_handles_orphans_and_cycles_without_infinite_loop() {
        let cols = vec![
            col("orphan", "Yatim", Some("tidak-ada")),
            col("x", "X", Some("y")),
            col("y", "Y", Some("x")),
        ];
        let mut expanded = BTreeSet::new();
        expanded.insert("x".to_string());
        expanded.insert("y".to_string());
        let rows = build_collection_rows(&cols, &expanded);
        assert_eq!(
            rows.len(),
            3,
            "Semua item tetap muncul sekali walau orphan/siklik"
        );
        assert_eq!(collection_breadcrumb(&cols, "x"), "Y › X");
        assert_eq!(collection_breadcrumb(&cols, "y"), "X › Y");
        assert_eq!(collection_breadcrumb(&cols, "orphan"), "Yatim");
    }

    #[test]
    fn click_selection_handles_plain_ctrl_and_shift() {
        let vis: Vec<String> = ["a", "b", "c", "d", "e"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let empty = BTreeSet::new();
        let s1 = compute_click_selection(&vis, &empty, "b", 1, false, false, None);
        assert_eq!(s1.checked, ["b".to_string()].into_iter().collect());
        assert_eq!(s1.primary.as_deref(), Some("b"));
        assert_eq!(s1.anchor, Some(1));

        let s2 = compute_click_selection(&vis, &s1.checked, "d", 3, true, false, s1.anchor);
        assert!(s2.checked.contains("b") && s2.checked.contains("d") && s2.checked.len() == 2);
        assert_eq!(s2.primary.as_deref(), Some("d"));

        let s3 = compute_click_selection(&vis, &s2.checked, "e", 4, false, true, Some(1));
        let want: BTreeSet<String> = ["b", "c", "d", "e"].iter().map(|s| s.to_string()).collect();
        assert_eq!(s3.checked, want);
        assert_eq!(s3.anchor, Some(1), "Anchor rentang tetap pada b");

        let s4 = compute_click_selection(&vis, &s3.checked, "e", 4, true, false, Some(4));
        assert!(!s4.checked.contains("e"));
        assert_eq!(s4.primary.as_deref(), Some("b"));
    }

    #[test]
    fn reconcile_selection_removes_ghost_item_not_in_scope() {
        let vis: Vec<String> = vec!["baru".to_string()];
        let mut checked = BTreeSet::new();
        checked.insert("lama".to_string());
        let (chk, pri) = reconcile_checked_primary(&vis, &checked, Some("lama"));
        assert_eq!(pri.as_deref(), Some("baru"));
        assert!(chk.is_empty(), "tidak memaksa centang baris pertama");

        let vis3: Vec<String> = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let chk_multi: BTreeSet<String> =
            ["b".to_string(), "ghost".to_string()].into_iter().collect();
        let (chk3, pri3) = reconcile_checked_primary(&vis3, &chk_multi, Some("ghost"));
        assert_eq!(
            chk3,
            ["b".to_string()].into_iter().collect::<BTreeSet<String>>()
        );
        assert_eq!(pri3.as_deref(), Some("b"));

        let (chk2, pri2) = reconcile_checked_primary(&[], &checked, Some("lama"));
        assert!(chk2.is_empty());
        assert!(pri2.is_none());
    }

    #[test]
    fn action_ids_preserve_display_order_and_fallback_to_primary() {
        let vis: Vec<String> = ["c", "a", "b"].iter().map(|s| s.to_string()).collect();
        let mut chk = BTreeSet::new();
        chk.insert("a".to_string());
        chk.insert("b".to_string());
        assert_eq!(resolve_action_ids(&vis, &chk, Some("c")), vec!["a", "b"]);
        assert_eq!(
            resolve_action_ids(&vis, &BTreeSet::new(), Some("c")),
            vec!["c".to_string()]
        );
        assert!(resolve_action_ids(&vis, &BTreeSet::new(), None).is_empty());
    }

    #[test]
    fn hex_color_and_extension_helpers_work() {
        assert_eq!(
            parse_hex_color("#1F5D99"),
            Some(egui::Color32::from_rgb(31, 93, 153))
        );
        assert!(parse_hex_color("salah").is_none());
        assert!(parse_hex_color("#12").is_none());
        assert!(is_pdf_path(Path::new("C:/artikel/Skripsi.PDF")));
        assert!(is_biblio_path(Path::new("/tmp/ris/RIS.RIS")));
        assert!(is_biblio_path(Path::new("pustaka.bib")));
        assert!(!is_biblio_path(Path::new("dokumen.docx")));
    }

    #[test]
    fn doi_as_url_display_toggles_only_url_prefix() {
        let apa = "Masroni (2024). Manajemen mutu. https://doi.org/10.1234/mutu.123";
        assert_eq!(format_doi_display(apa, true), apa);
        assert_eq!(
            format_doi_display(apa, false),
            "Masroni (2024). Manajemen mutu. doi:10.1234/mutu.123"
        );
        let ieee = "P. Penulis, \"Judul,\" Jurnal, vol. 1, 2024, doi: 10.5555/abc.";
        assert_eq!(format_doi_display(ieee, false), ieee);
    }
}
