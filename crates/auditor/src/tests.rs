use std::path::PathBuf;

use sitasirs_core_model::{
    Author, DataLayout, ItemType, Reference, RetractionStatus, generate_short_id,
};
use sitasirs_csl_engine::RichSpan;
use sitasirs_formats::{ReferenceFormat, parse_references};
use sitasirs_storage::{LibraryDb, ListScope};
use sitasirs_word_protocol::{
    CitationClusterData, CitationItemData, MockDocument, WordDocumentPort, build_csl_citation_code,
    insert_citation_field_only, inspect_docx,
};

use crate::{
    RetractionWatchIndex, audit_docx_file, execute_merge, find_uncited_references,
    missing_metadata_fields, parse_csv_rfc4180, preview_duplicate_merges, render_audit_report_docx,
    sync_bib_and_yml,
};

fn temp_root(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "sitasirs_aud_{tag}_{}_{}",
        std::process::id(),
        generate_short_id()
    ));
    std::fs::create_dir_all(&d).expect("create temp dir");
    d
}

fn make_journal(id: &str, title: &str, doi: &str, vol: &str, pages: &str) -> Reference {
    Reference {
        id: id.to_string(),
        item_type: ItemType::ArticleJournal,
        title: title.to_string(),
        authors: vec![Author::person("Rahman", "Fikri")],
        year: Some(2024),
        container_title: "Jurnal Kedokteran Aceh".to_string(),
        volume: vol.to_string(),
        issue: "1".to_string(),
        pages: pages.to_string(),
        doi: doi.to_string(),
        citekey: format!("rahman2024{}", id),
        ..Reference::default()
    }
}

#[test]
fn rfc4180_handles_quotes_commas_and_multiline_cells() {
    let csv = r#"OriginalPaperDOI,Title,RetractionNature,Reason
"10.1234/ABC.1","Studi ""Risiko"" A, B",Retraction,"Kesalahan analisis,
ditemukan berulang"
10.1234/second.2,Studi Kedua,Expression of concern,"Ada kekhawatiran"
,Judul tanpa DOI,Retraction,dilewati
"#;
    let rows = parse_csv_rfc4180(csv);
    assert_eq!(rows.len(), 4, "1 header + 3 data baris");
    assert_eq!(rows[1][0], "10.1234/ABC.1");
    assert_eq!(rows[1][1], "Studi \"Risiko\" A, B");
    assert_eq!(rows[1][3], "Kesalahan analisis,\nditemukan berulang");

    let idx = RetractionWatchIndex::from_csv_str(csv, "uji.csv").expect("parse index");
    assert_eq!(idx.len(), 2);
    assert!(idx.skipped_rows_without_doi >= 1);
    assert_eq!(
        idx.lookup_doi("https://doi.org/10.1234/abc.1")
            .map(|r| r.status),
        Some(RetractionStatus::Retracted)
    );
    assert_eq!(
        idx.lookup_doi("10.1234/SECOND.2").map(|r| r.status),
        Some(RetractionStatus::ExpressionOfConcern)
    );

    let mut refs = vec![
        make_journal("a", "A", "10.1234/abc.1", "1", "1-5"),
        make_journal("b", "B", "10.9999/aman", "1", "1-5"),
    ];
    let hit = idx.apply_to_slice(&mut refs);
    assert_eq!(hit, 1);
    assert_eq!(refs[0].retraction_status, RetractionStatus::Retracted);
    assert!(refs[0].retraction_note.contains("Kesalahan analisis"));
    assert_eq!(refs[1].retraction_status, RetractionStatus::None);
}

#[test]
fn metadata_and_uncited_pure_rules() {
    let full = make_journal(
        "1",
        "Judul Lengkap Penelitian",
        "10.1000/full.1",
        "5",
        "10-20",
    );
    assert!(missing_metadata_fields(&full).is_empty());

    let poor = make_journal("2", "", "", "", "");
    let mf = missing_metadata_fields(&poor);
    assert!(mf.contains(&"Judul".to_string()));
    assert!(mf.contains(&"Volume".to_string()));
    assert!(mf.contains(&"Halaman".to_string()));
    assert!(mf.contains(&"DOI".to_string()));

    let r1 = full.clone();
    let r2 = poor.clone();
    let cited_ids = std::collections::HashSet::from([r1.id.clone()]);
    let cited_dois = std::collections::HashSet::new();
    let un = find_uncited_references(&[r1, r2.clone()], &cited_ids, &cited_dois);
    assert_eq!(un.len(), 1);
    assert_eq!(un[0].id, r2.id);
}

#[test]
fn docx_audit_four_sections_and_docx_report_roundtrip() {
    let dir = temp_root("audit4");
    let layout = DataLayout::new(&dir);
    layout.ensure_initialized().expect("init layout");

    let r_cited_retracted = make_journal(
        "rc1",
        "Kepatuhan Minum Obat Hipertensi Nelayan",
        "10.1000/retracted.one",
        "",
        "",
    );
    let r_uncited = make_journal(
        "ru2",
        "Metode Riset Kualitatif Terpencil",
        "10.1000/uncited.two",
        "3",
        "20-30",
    );
    let lib_refs = vec![r_cited_retracted.clone(), r_uncited.clone()];

    let mut doc = MockDocument::new(
        "Manuskrip_Jurnal.docx",
        &["Naskah penelitian mengutip risiko obat hipertensi."],
    );
    insert_citation_field_only(
        &mut doc,
        build_csl_citation_code(
            &CitationClusterData::new(vec![CitationItemData::from_reference(&r_cited_retracted)]),
            "(Rahman, 2024)",
        ),
        &[RichSpan::plain("(Rahman, 2024)")],
    )
    .expect("insert field to mock");
    doc.set_bibliography_paragraphs(
        "ADDIN CSL_BIBLIOGRAPHY",
        &[vec![RichSpan::plain(&r_cited_retracted.title)]],
        &sitasirs_csl_engine::ParagraphFormatSpec::apa(),
    )
    .unwrap();
    // Tulis MockDocument ber-field ke file `.docx` di temp agar `audit_docx_file` membaca field asli.
    let docx_path = dir.join("Manuskrip_Jurnal.docx");
    doc.save_snapshot_docx(&docx_path)
        .expect("save snapshot docx");

    let rw = RetractionWatchIndex::from_csv_str(
        "OriginalPaperDOI,Title,RetractionNature,Reason\n10.1000/retracted.one,Study,Retraction,Fabricated data\n",
        "rw_test.csv",
    )
    .unwrap();

    let report = audit_docx_file(&docx_path, &lib_refs, Some(&rw)).expect("audit docx");
    assert_eq!(
        report.retracted_cited.len(),
        1,
        "1 referensi retracted terdeteksi dikutip"
    );
    assert_eq!(report.retracted_cited[0].doi, "10.1000/retracted.one");
    assert_eq!(
        report.retracted_cited[0].status,
        RetractionStatus::Retracted
    );
    assert!(
        report
            .uncited_references
            .iter()
            .any(|u| u.reference_id == r_uncited.id)
    );
    assert!(
        !report
            .uncited_references
            .iter()
            .any(|u| u.reference_id == r_cited_retracted.id)
    );
    assert!(
        report
            .missing_metadata
            .iter()
            .any(|m| m.missing_fields.contains(&"Volume".to_string()))
    );
    // Field milik SitasiRS -> tidak masuk daftar Zotero/Mendeley.
    assert!(report.legacy_zotero_mendeley_fields.is_empty());

    // Uji juga fixture Zotero/Mendeley di laporan Bagian 4!
    let zbytes: &[u8] = include_bytes!("../../../tests/fixtures/zotero_sample.docx");
    let mbytes: &[u8] = include_bytes!("../../../tests/fixtures/mendeley_sample.docx");
    let zrep = audit_docx_file_bytes_helper(zbytes, "zotero.docx", &lib_refs, None);
    assert!(
        zrep.legacy_zotero_mendeley_fields
            .iter()
            .any(|l| l.tool_name == "Zotero")
    );
    let mrep = audit_docx_file_bytes_helper(mbytes, "mendeley.docx", &lib_refs, None);
    assert!(
        mrep.legacy_zotero_mendeley_fields
            .iter()
            .any(|l| l.tool_name == "Mendeley Desktop")
    );

    let plain = report.to_plain_text();
    assert!(plain.contains("Bagian 1"));
    assert!(plain.contains("Bagian 4"));

    // Render ke file `.docx` dan baca ulang dengan pembaca OOXML `word-protocol`.
    let rep_path = dir.join("exports").join("Laporan_Audit.docx");
    let saved = render_audit_report_docx(&report, &rep_path).expect("render audit docx");
    assert!(saved.exists());
    let check = inspect_docx(&saved).expect("inspect generated report docx");
    assert!(check.is_clean());
    assert!(check.plain_text().contains("Manuskrip_Jurnal.docx"));

    let _ = std::fs::remove_dir_all(dir);
}

fn audit_docx_file_bytes_helper(
    bytes: &[u8],
    name: &str,
    lib: &[Reference],
    rw: Option<&RetractionWatchIndex>,
) -> crate::CitationAuditReport {
    crate::audit_docx_bytes(bytes, name, lib, rw).expect("audit bytes")
}

#[test]
fn duplicate_merge_non_destructive_and_undoable_via_db() {
    let dir = temp_root("dedup");
    let layout = DataLayout::new(&dir);
    layout.ensure_initialized().unwrap();
    let mut db = LibraryDb::open(&dir).expect("open db");

    let mut a = make_journal(
        "dup1",
        "Analisis Jaringan Komputer Dasar",
        "10.5555/dup.doi",
        "",
        "",
    );
    let mut b = make_journal(
        "dup2",
        "Analisis Jaringan Komputer Dasar",
        "https://doi.org/10.5555/DUP.DOI",
        "4",
        "40-50",
    );
    a.abstract_text = String::new();
    b.abstract_text = "Abstrak lengkap dari salinan preprint.".to_string();
    a.tags = vec!["jaringan".to_string()];
    b.tags = vec!["komputer".to_string()];
    db.save_reference(&mut a).unwrap();
    db.save_reference(&mut b).unwrap();

    let sugs = preview_duplicate_merges(&db).expect("preview merges");
    assert!(!sugs.is_empty(), "harus mendeteksi pasangan duplikat DOI");

    execute_merge(&mut db, &a.id, &b.id).expect("merge non-destructive");
    let merged = db.get_reference(&a.id).unwrap().expect("kept exists");
    assert_eq!(merged.volume, "4");
    assert_eq!(merged.pages, "40-50");
    assert!(
        merged.tags.contains(&"jaringan".to_string())
            && merged.tags.contains(&"komputer".to_string())
    );

    // Item merge dipindahkan ke Trash (tidak dihapus permanen!).
    let trash = db.list_references(ListScope::Trash).unwrap();
    assert!(
        trash.iter().any(|r| r.id == b.id),
        "merge_id masuk Trash (non-destruktif)"
    );

    // Undo mengembalikan kedua item menjadi aktif!
    assert!(db.can_undo());
    db.undo().expect("undo merge");
    let active = db.list_references(ListScope::All).unwrap();
    assert_eq!(
        active.len(),
        2,
        "Undo mengembalikan referensi dari Trash ke aktif"
    );

    let _ = db.close_clean();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn auto_sync_bib_and_yml_writes_atomic_and_roundtrips() {
    let dir = temp_root("sync");
    let layout = DataLayout::new(&dir);
    layout.ensure_initialized().unwrap();
    let mut db = LibraryDb::open(&dir).expect("open db");

    let mut r1 = make_journal(
        "s1",
        "Sistem Informasi Kearsipan Aceh",
        "10.8888/aceh.2024",
        "7",
        "1-14",
    );
    r1.publisher = "Unsyiah Press".to_string();
    db.save_reference(&mut r1).unwrap();
    let mut r2 = make_journal(
        "s2",
        "Manajemen Data Penelitian Biologi",
        "10.8888/bio.2024",
        "2",
        "15-25",
    );
    db.save_reference(&mut r2).unwrap();

    let paths = sync_bib_and_yml(&db, &layout, true, true).expect("sync");
    assert_eq!(paths.exported_count, 2);
    assert_eq!(
        paths.bib_path.file_name().unwrap().to_str(),
        Some("references.bib")
    );
    assert_eq!(
        paths.yml_path.file_name().unwrap().to_str(),
        Some("references.yml")
    );
    assert_eq!(paths.bib_path.parent().unwrap(), layout.exports_dir());
    assert!(paths.bib_path.exists() && paths.yml_path.exists());

    let bib_text = std::fs::read_to_string(&paths.bib_path).unwrap();
    let bib_back = parse_references(&bib_text, ReferenceFormat::Bibtex).expect("parse bib back");
    assert_eq!(bib_back.len(), 2, "BibTeX roundtrip menghasilkan 2 entri");

    let yml_text = std::fs::read_to_string(&paths.yml_path).unwrap();
    assert!(yml_text.contains("type:") || yml_text.contains("title:"));
    let yml_back =
        parse_references(&yml_text, ReferenceFormat::HayagrivaYaml).expect("parse yml back");
    assert_eq!(
        yml_back.len(),
        2,
        "Hayagriva YAML roundtrip menghasilkan 2 entri"
    );

    let _ = db.close_clean();
    let _ = std::fs::remove_dir_all(dir);
}
