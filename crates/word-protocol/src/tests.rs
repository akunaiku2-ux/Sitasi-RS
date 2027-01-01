use std::path::PathBuf;

use sitasirs_core_model::{Author, MetadataSource, Reference};
use sitasirs_csl_engine::{CitationInput, CslEngine, RichSpan};

use crate::{
    BodyBlock, CitationClusterData, CitationItemData, FieldInsertionSpec, FieldOrigin,
    MockDocument, MockItem, UndoRecordGuard, WD_FIELD_ADDIN, WordDocumentPort,
    build_csl_bibliography_code, build_csl_citation_code, classify_field_code,
    export_clean_copy_to_dir, extract_balanced_json_object, import_traveling_library,
    insert_citation_and_refresh, insert_citation_field_only, inspect_docx, inspect_docx_bytes,
    refresh_document,
};

fn sample_refs() -> Vec<Reference> {
    let mut r1 = Reference {
        item_type: sitasirs_core_model::ItemType::ArticleJournal,
        title: "Deep Learning pada Diagnosis Citra Medis di Daerah Terpencil".to_string(),
        container_title: "Jurnal Informatika Kesehatan Indonesia".to_string(),
        year: Some(2023),
        volume: "12".to_string(),
        issue: "2".to_string(),
        pages: "101-115".to_string(),
        doi: "10.1234/jiki.12.2.101".to_string(),
        citekey: "putra2023deep".to_string(),
        ..Reference::default()
    };
    r1.authors = vec![
        Author::person("Putra", "Bima"),
        Author::person("Sari", "Dewi"),
    ];

    let mut r2 = Reference {
        item_type: sitasirs_core_model::ItemType::ArticleJournal,
        title: "Sistem Informasi Manajemen Arsip Rumah Sakit".to_string(),
        container_title: "Jurnal Rekam Medis Nusantara".to_string(),
        year: Some(2021),
        volume: "7".to_string(),
        issue: "1".to_string(),
        pages: "12-28".to_string(),
        doi: "10.5678/jrmn.7.1.12".to_string(),
        citekey: "mahmud2021sistem".to_string(),
        ..Reference::default()
    };
    r2.authors = vec![Author::person("Mahmud", "Rizal")];
    vec![r1, r2]
}

fn byte_fingerprint(b: &[u8]) -> (usize, u64) {
    b.iter().fold((b.len(), 0_u64), |(l, h), x| {
        (l, h.wrapping_mul(31) ^ u64::from(*x))
    })
}

fn temp_dir_for(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "sitasirs_wp_{name}_{}_{}",
        std::process::id(),
        sitasirs_core_model::generate_short_id()
    ));
    std::fs::create_dir_all(&dir).expect("mkdir temp");
    dir
}

#[test]
fn balanced_json_handles_zotero_suffix_and_quotes() {
    let code = " ADDIN ZOTERO_ITEM CSL_CITATION {\"citationID\":\"a1\",\"citationItems\":[{\"id\":10,\"itemData\":{\"title\":\"Simbol } kurung dan \\\"kutipan\\\"\",\"id\":10}}],\"properties\":{}}RND98371 ";
    let js = extract_balanced_json_object(code).expect("json found");
    assert!(js.ends_with('}'));
    assert!(!js.contains("RND98371"));
    assert!(js.contains("Simbol } kurung"));

    assert_eq!(classify_field_code(code), FieldOrigin::ZoteroCitation);
    assert_eq!(
        classify_field_code(" ADDIN ZOTERO_BIBL {\"custom\":[]} CSL_BIBLIOGRAPHY "),
        FieldOrigin::ZoteroBibliography
    );
    assert_eq!(
        classify_field_code(" ADDIN Mendeley Bibliography CSL_BIBLIOGRAPHY "),
        FieldOrigin::MendeleyBibliography
    );
    assert_eq!(
        classify_field_code(" ADDIN CSL_CITATION {\"citationItems\":[]} "),
        FieldOrigin::SitasiCitation
    );
}

#[test]
fn undo_record_single_ctrl_z_reverts_citations_and_bibliography() {
    let refs = sample_refs();
    let engine = CslEngine::load("apa", None, "id-ID").expect("load apa");
    let mut doc = MockDocument::new(
        "Draft_Manuskrip.docx",
        &["Bab 1 Pendahuluan.", "Teks sebelumnya."],
    );
    let before = doc.items.clone();

    {
        let mut guard =
            UndoRecordGuard::start(&mut doc, "SitasiRS: Sisip Sitasi").expect("start undo");
        insert_citation_field_only(
            &mut *guard,
            "ADDIN CSL_CITATION {\"citationItems\":[]}".to_string(),
            &[RichSpan::plain("(dummy)")],
        )
        .expect("insert dummy");
    }
    // Satu operasi insert_citation_and_refresh utuh juga 1 undo record.
    let mut doc2 = MockDocument::new(
        "Draft_Manuskrip.docx",
        &["Bab 1 Pendahuluan.", "Teks sebelumnya."],
    );
    let before2 = doc2.items.clone();
    let inputs = vec![CitationInput::new(&refs[0])];
    insert_citation_and_refresh(&mut doc2, &engine, &inputs).expect("insert & refresh");
    assert!(doc2.plain_body_text().contains("Putra"));
    assert!(doc2.bibliography_texts().unwrap().len() == 1);
    assert!(doc2.can_undo());
    assert!(doc2.undo_once());
    assert_eq!(
        doc2.items, before2,
        "Satu kali Ctrl+Z harus mengembalikan seluruh state dokumen"
    );

    assert_ne!(doc.items, before);
    assert!(doc.undo_once());
    assert_eq!(doc.items, before);
}

#[test]
fn ieee_refresh_preserves_first_appearance_order_across_fields() {
    let refs = sample_refs();
    let engine = CslEngine::load("ieee", None, "en-US").expect("load ieee");
    let mut doc = MockDocument::new("IEEE_Draft.docx", &["Hasil penelitian"]);

    // Urutan kemunculan pertama: refs[1] (Mahmud) muncul lebih dulu -> [1], refs[0] (Putra) kedua -> [2].
    // Grup 1: [refs[1]] -> harus [1] (bukan [1] dari render satu-satu yang kebetulan sama, jadi balik grup 2).
    // Grup 2: [refs[0]] -> harus [2]!
    // Untuk menguji multi-cite: Grup 1 = [refs[1]] -> [1], Grup 2 = [refs[0], refs[1]] -> [2], [1].
    let groups = vec![
        vec![CitationInput::new(&refs[1])],
        vec![CitationInput::new(&refs[0]), CitationInput::new(&refs[1])],
    ];
    let f_first = engine
        .format_citations_in_order(&groups, &[None, None])
        .expect("format in order");
    let combined_second = format!("{} {}", f_first[0].plain, f_first[1].plain);
    assert!(
        combined_second.contains("[1]") && combined_second.contains("[2]"),
        "Harus punya [1] dan [2]: {combined_second}"
    );
    // Tanpa format_citations_in_order terpadu, render terpisah bisa menomori ulang [1],[2] → [1],[1].
    let naive_0 = engine.format_citation(&groups[0]).unwrap().plain;
    assert!(naive_0.contains("[1]"));

    // Bangun dokumen dengan field SitasiRS dari grup tersebut dan jalankan refresh_document.
    for (gi, grp) in groups.iter().enumerate() {
        let items: Vec<CitationItemData> = grp
            .iter()
            .map(|i| CitationItemData::from_reference(&i.reference))
            .collect();
        let cl = CitationClusterData::new(items);
        let code = build_csl_citation_code(&cl, &f_first[gi].plain);
        doc.insert_field(&FieldInsertionSpec {
            code,
            display_spans: f_first[gi].spans.clone(),
            paragraph_format: None,
        })
        .unwrap();
    }

    let sum = refresh_document(&mut doc, &engine).expect("refresh doc");
    assert_eq!(sum.citations_updated, 2);
    assert_eq!(sum.bibliography_entries, 2);

    let fields = doc.list_fields().unwrap();
    let sit_cits: Vec<_> = fields
        .iter()
        .filter(|f| classify_field_code(&f.code) == FieldOrigin::SitasiCitation)
        .collect();
    assert_eq!(sit_cits.len(), 2);
    assert!(
        sit_cits[0].result_text.contains("[1]"),
        "sitasi pertama = [1]: {}",
        sit_cits[0].result_text
    );
    assert!(
        sit_cits[1].result_text.contains("[2]"),
        "sitasi kedua memuat referensi [2]: {}",
        sit_cits[1].result_text
    );

    // Daftar pustaka punya 2 paragraf italic-aware (dari `format_bibliography`).
    let bib_texts = doc.bibliography_texts().unwrap();
    assert_eq!(bib_texts.len(), 2, "daftar pustaka = 2 entri");
}

#[test]
fn export_clean_copy_strips_fields_preserves_italic_and_hanging_and_original_file() {
    let refs = sample_refs();
    let engine = CslEngine::load("apa", None, "id-ID").unwrap();
    let mut doc = MockDocument::new("Naskah_Akhir.docx", &["Teks narasi pendahuluan."]);
    insert_citation_and_refresh(&mut doc, &engine, &[CitationInput::new(&refs[0])]).unwrap();
    insert_citation_and_refresh(&mut doc, &engine, &[CitationInput::new(&refs[1])]).unwrap();

    // Pastikan ada span italic di daftar pustaka mock (nama jurnal).
    let has_italic_in_mock = doc.items.iter().any(|it| match it {
        MockItem::Field(f) if classify_field_code(&f.code).is_bibliography() => f
            .result_paragraphs
            .iter()
            .flat_map(|p| p.iter())
            .any(|sp| sp.italic && sp.text.contains("Jurnal")),
        _ => false,
    });
    assert!(
        has_italic_in_mock,
        "Daftar pustaka harus menyimpan RichSpan italic nama jurnal"
    );

    let dir = temp_dir_for("clean_mock");
    let orig_path = dir.join("Naskah_Akhir.docx");
    doc.save_snapshot_docx(&orig_path).unwrap();
    let orig_bytes_before = std::fs::read(&orig_path).unwrap();

    let res = export_clean_copy_to_dir(&doc, &dir).unwrap();
    assert_eq!(
        res.path.file_name().unwrap().to_string_lossy(),
        "Naskah_Akhir_clean.docx"
    );
    assert!(
        res.fields_unlinked >= 3,
        "2 sitasi + 1 field bibliografi = >=3 field di-unlink"
    );

    // File asli identik byte-per-byte!
    assert_eq!(std::fs::read(&orig_path).unwrap(), orig_bytes_before);

    // Clean copy valid, tanpa field tersisa, teks sitasi & daftar pustaka + italic + hanging tetap ada.
    let insp = inspect_docx(&res.path).expect("inspect clean");
    assert!(
        insp.is_clean(),
        "clean docx tidak boleh punya field ADDIN/CSL lagi"
    );
    let zip_raw = String::from_utf8_lossy(&std::fs::read(&res.path).unwrap()).into_owned();
    let zip_bytes = std::fs::read(&res.path).unwrap();
    let mut za = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).unwrap();
    let mut xml_s = String::new();
    std::io::Read::read_to_string(&mut za.by_name("word/document.xml").unwrap(), &mut xml_s)
        .unwrap();
    assert!(
        !xml_s.contains("fldChar")
            && !xml_s.contains("instrText")
            && !xml_s.contains("CSL_CITATION")
    );
    assert!(
        xml_s.contains("<w:i/>"),
        "tag italic <w:i/> harus dipertahankan"
    );
    assert!(
        xml_s.contains("w:hanging=\"720\""),
        "hanging indent 36pt = 720 twip dipertahankan"
    );
    let _ = zip_raw;
    assert!(insp.plain_text().contains("Deep Learning pada Diagnosis"));
    assert!(
        insp.plain_text().contains("Jurnal Rekam Medis Nusantara")
            || insp.plain_text().contains("Rekam Medis")
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn parses_real_zotero_fixture_and_imports_traveling_library_and_cleans_copy() {
    let fixture_bytes: &[u8] = include_bytes!("../../../tests/fixtures/zotero_sample.docx");
    let hash_before = byte_fingerprint(fixture_bytes);

    let insp = inspect_docx_bytes(fixture_bytes, "zotero_sample.docx").expect("inspect zotero");
    assert!(
        !insp.fields.is_empty(),
        "fixture Zotero harus terbaca memiliki field"
    );

    let zot_cits: Vec<_> = insp
        .fields
        .iter()
        .filter(|f| classify_field_code(&f.code) == FieldOrigin::ZoteroCitation)
        .collect();
    assert!(
        !zot_cits.is_empty(),
        "harus mendeteksi field ZOTERO_ITEM CSL_CITATION"
    );
    assert!(
        insp.fields
            .iter()
            .any(|f| classify_field_code(&f.code) == FieldOrigin::ZoteroBibliography),
        "harus mendeteksi field ZOTERO_BIBL CSL_BIBLIOGRAPHY"
    );

    let imported = import_traveling_library(&insp.fields, &[]);
    assert!(
        !imported.new_references.is_empty(),
        "Traveling library dari itemData Zotero harus menghasilkan referensi non-kosong!"
    );
    assert!(
        imported
            .new_references
            .iter()
            .all(|r| !r.title.trim().is_empty()),
        "Semua referensi traveling library punya judul"
    );
    assert!(
        imported
            .new_references
            .iter()
            .all(|r| r.metadata_source == MetadataSource::ZoteroMigration),
        "metadata_source harus ZoteroMigration"
    );
    assert!(
        imported
            .new_references
            .iter()
            .any(|r| !r.authors.is_empty()),
        "Penulis ikut terbawa"
    );

    // Uji deduplikasi terhadap library yang sudah berisi referensi yang sama.
    let imported_second = import_traveling_library(&insp.fields, &imported.new_references);
    assert_eq!(imported_second.new_references.len(), 0);
    assert!(imported_second.duplicates_skipped >= imported.new_references.len());

    // Export Clean Copy pada MockDocument yang dimuat dari fixture Zotero — tidak mengubah file fixture di disk!
    let dir = temp_dir_for("zotero_clean");
    let orig_file = dir.join("zotero_sample.docx");
    std::fs::write(&orig_file, fixture_bytes).unwrap();
    let doc = MockDocument::from_docx_bytes(fixture_bytes, "zotero_sample.docx")
        .expect("mock from fixture");
    let plain_before = doc.plain_body_text();
    let clean_path = dir.join("zotero_sample_clean.docx");
    let removed = doc.export_clean_copy_to(&clean_path).unwrap();
    assert!(removed >= 1);
    assert_eq!(std::fs::read(&orig_file).unwrap(), fixture_bytes);
    assert_eq!(byte_fingerprint(fixture_bytes), hash_before);

    let after_insp = inspect_docx(&clean_path).unwrap();
    assert!(after_insp.is_clean());
    assert!(!after_insp.plain_text().trim().is_empty());
    let _ = plain_before;

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn parses_real_mendeley_fixture_and_detects_mendeley_origin() {
    let fixture_bytes: &[u8] = include_bytes!("../../../tests/fixtures/mendeley_sample.docx");
    let insp = inspect_docx_bytes(fixture_bytes, "mendeley_sample.docx").expect("inspect mendeley");

    let mendeley_cits: Vec<_> = insp
        .fields
        .iter()
        .filter(|f| classify_field_code(&f.code) == FieldOrigin::MendeleyCitation)
        .collect();
    assert!(
        !mendeley_cits.is_empty(),
        "Harus mendeteksi field CSL_CITATION milik Mendeley Desktop (URI mendeley.com/documents/?uuid=...)"
    );

    let imported = import_traveling_library(&insp.fields, &[]);
    assert!(
        !imported.new_references.is_empty(),
        "Traveling library Mendeley harus menghasilkan referensi"
    );
    assert!(
        imported
            .new_references
            .iter()
            .all(|r| r.metadata_source == MetadataSource::MendeleyMigration),
        "metadata_source harus MendeleyMigration"
    );
    assert!(
        imported.new_references.iter().any(|r| r.title.len() > 5),
        "Minimal ada satu judul referensi yang utuh dari Mendeley"
    );

    // Clean copy juga mengenali ZOTERO/Mendeley ADDIN fields.
    let dir = temp_dir_for("mendeley_clean");
    let clean_path = dir.join("mendeley_clean.docx");
    let doc = MockDocument::from_docx_bytes(fixture_bytes, "mendeley_sample.docx").unwrap();
    doc.export_clean_copy_to(&clean_path).unwrap();
    let after = inspect_docx(&clean_path).unwrap();
    assert!(after.is_clean());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn sitasirs_field_code_roundtrips_all_data_and_lock_is_respected() {
    let refs = sample_refs();
    let item_a = CitationItemData {
        reference: refs[0].clone(),
        external_item_id: refs[0].id.clone(),
        local_reference_id: Some(refs[0].id.clone()),
        locator: Some("112".to_string()),
        label: Some("page".to_string()),
        prefix: Some("Lihat ".to_string()),
        suffix: None,
        suppress_author: false,
        uris: vec!["https://doi.org/10.1234/jiki.12.2.101".to_string()],
    };
    let cl = CitationClusterData::new(vec![item_a]);
    let code = build_csl_citation_code(&cl, "(Putra & Sari, 2023, hlm. 112)");
    let parsed = crate::extract_citation_data(&code).expect("parse own CSL_CITATION");
    assert_eq!(parsed.items.len(), 1);
    assert_eq!(parsed.items[0].reference.doi, refs[0].doi);
    assert_eq!(parsed.items[0].reference.title, refs[0].title);
    assert_eq!(parsed.items[0].reference.authors.len(), 2);
    assert_eq!(parsed.items[0].locator.as_deref(), Some("112"));

    let bib_code = build_csl_bibliography_code("apa", "id-ID");
    assert_eq!(
        classify_field_code(&bib_code),
        FieldOrigin::SitasiBibliography
    );
    assert!(crate::is_bibliography_code(&bib_code));

    // Bila field dikunci (locked), refresh_document melewatinya tanpa panic.
    let mut doc = MockDocument::new("Locked.docx", &["Judul"]);
    doc.fields_locked = true;
    doc.insert_field(&FieldInsertionSpec {
        code: format!("ADDIN {code}"),
        display_spans: vec![RichSpan::plain("(Asli)")],
        paragraph_format: None,
    })
    .unwrap();
    let sum = refresh_document(&mut doc, &CslEngine::load("apa", None, "id-ID").unwrap()).unwrap();
    assert_eq!(sum.skipped_locked, 1);
    assert_eq!(sum.citations_updated, 0);

    // BodyBlock::Field dibangun dengan field_type 81 di write_clean_docx.
    let blk_bytes = crate::write_clean_docx(
        &[BodyBlock::Field(crate::ParsedDocxField {
            field_type: WD_FIELD_ADDIN,
            code: "ADDIN CSL_CITATION {}".to_string(),
            result_text: "(X)".to_string(),
            paragraph_spans: vec![vec![RichSpan::plain("(X)")]],
            paragraph_format: None,
            is_locked: false,
        })],
        &[],
    )
    .expect("paket .docx bersih harus terbentuk");
    let bi = inspect_docx_bytes(&blk_bytes, "t.docx").unwrap();
    assert_eq!(bi.fields.len(), 1);
    assert_eq!(bi.fields[0].field_type, WD_FIELD_ADDIN);
}

#[test]
fn file_level_clean_copy_unlinks_zotero_and_mendeley_fields_in_place_copy_only() {
    let zbytes: &[u8] = include_bytes!("../../../tests/fixtures/zotero_sample.docx");
    let mbytes: &[u8] = include_bytes!("../../../tests/fixtures/mendeley_sample.docx");

    let dir = temp_dir_for("file_clean");
    for (nm, raw) in [("zotero.docx", zbytes), ("mendeley.docx", mbytes)] {
        let src = dir.join(nm);
        std::fs::write(&src, raw).unwrap();
        let orig_digest = byte_fingerprint(&std::fs::read(&src).unwrap());
        let dst = dir.join(format!("{}_clean.docx", nm.trim_end_matches(".docx")));

        let count = crate::export_clean_docx_file(&src, &dst).expect("export_clean_docx_file");
        assert!(
            count >= 1,
            "harus ada field ADDIN yang dibersihkan dari {nm}"
        );
        assert_eq!(
            byte_fingerprint(&std::fs::read(&src).unwrap()),
            orig_digest,
            "file asli tidak boleh berubah!"
        );

        let after = inspect_docx(&dst).expect("inspect clean docx");
        assert!(
            after.is_clean(),
            "clean docx {nm} tidak boleh memiliki field ADDIN lagi"
        );
        // Pastikan tidak ada instrText maupun fldChar di word/document.xml
        let mut za =
            zip::ZipArchive::new(std::io::Cursor::new(std::fs::read(&dst).unwrap())).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut za.by_name("word/document.xml").unwrap(), &mut xml)
            .unwrap();
        assert!(!xml.contains("<w:instrText"), "masih ada instrText di {nm}");
        assert!(!xml.contains("fldChar"), "masih ada fldChar di {nm}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn write_clean_docx_menghasilkan_paket_zip_valid_atau_galat() {
    // Hasil harus selalu berupa paket zip lengkap yang bisa dibuka ulang (audit A-P0-05):
    // dulu galat zip ditelan dan fungsi mengembalikan Vec<u8> rusak tanpa tanda apa pun.
    let bytes = crate::write_clean_docx(&[], &[]).expect("paket kosong tetap valid");
    let mut ar = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("zip terbaca");
    assert!(ar.by_name("[Content_Types].xml").is_ok());
    assert!(ar.by_name("word/document.xml").is_ok());
}
