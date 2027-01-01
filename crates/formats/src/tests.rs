use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use sitasirs_core_model::{Author, ItemType, Reference};

use crate::{
    FormatError, LinkedPdfCandidate, ReferenceFormat, decode_reference_bytes, export_references,
    import_from_path, import_from_zotero_sqlite_copy, import_with_linked_pdfs, parse_auto,
    parse_references, sniff_format,
};

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "sitasirs-fmt-test-{label}-{}-{}",
        std::process::id(),
        sitasirs_core_model::generate_short_id()
    ));
    fs::create_dir_all(&dir).expect("buat folder temp test");
    dir
}

fn minimal_pdf_bytes() -> &'static [u8] {
    b"%PDF-1.4\n1 0 obj\n<< /Type /Catalog >>\nendobj\ntrailer\n<< /Root 1 0 R >>\n%%EOF\n"
}

fn write_fake_pdf(path: &Path) -> PathBuf {
    fs::write(path, minimal_pdf_bytes()).expect("tulis file pdf minimal");
    path.to_path_buf()
}

#[test]
fn bibtex_lossless_parses_accents_macros_and_single_name_masroni() {
    let src = r#"
@comment{Ini komentar {berkurawal dalam} harus diabaikan}

@string{ jkm = "Jurnal Kesehatan Masyarakat" }

@article{ masroni2024,
  author = {Masroni and Lestari, Putri Ayu and {{Badan Riset dan Inovasi Nasional}} and René {\'e}mile Dubois},
  title = {Pemetaan Penyakit Menular di {Aceh} Tahun {2024} (Studi {COVID-19})},
  journal = jkm # {" Nasional"},
  year = {2024},
  volume = {12},
  number = {3},
  pages = {101--115},
  doi = {https://doi.org/10.1234/ABC.55},
  bidangKustom = {Nilai yang harus dipertahankan utuh}
}

@phdthesis{sukarno1945,
  author = {Sukarno},
  title = {Tesis {Nusantara}},
  school = {Universitas Indonesia},
  year = {1945}
}
"#;
    let refs = parse_references(src, ReferenceFormat::Bibtex).expect("parse bibtex");
    assert_eq!(refs.len(), 2);
    let r = &refs[0];
    assert_eq!(
        r.title,
        "Pemetaan Penyakit Menular di Aceh Tahun 2024 (Studi COVID-19)"
    );
    assert_eq!(r.container_title, "Jurnal Kesehatan Masyarakat Nasional");
    assert_eq!(r.pages, "101-115");
    assert_eq!(r.doi, "10.1234/abc.55");
    assert_eq!(r.authors.len(), 4);

    assert!(r.authors[0].is_single_name || r.authors[0].literal_name.is_some());
    assert_eq!(r.authors[0].family_name, "Masroni");
    assert!(
        r.authors[0].given_name.is_empty(),
        "Masroni tidak boleh dibelah menjadi given_name"
    );

    assert_eq!(r.authors[1].family_name, "Lestari");
    assert_eq!(r.authors[1].given_name, "Putri Ayu");

    // Korporat `{{Badan Riset dan Inovasi Nasional}}` harus utuh sebagai satu penulis literal, bukan dibelah Nama Belakang.
    let corp_name = r.authors[2]
        .literal_name
        .as_deref()
        .unwrap_or(&r.authors[2].family_name);
    assert!(
        corp_name.contains("Badan Riset") && corp_name.contains("Nasional"),
        "Korporat terpecah: {corp_name}"
    );

    assert_eq!(r.authors[3].family_name, "Dubois");
    assert!(
        r.authors[3].given_name.starts_with("René") && r.authors[3].given_name.contains("émile")
    );

    assert!(
        r.extra_str("bibtex_extra").is_none(),
        "bibtex_extra disimpan sebagai objek JSON"
    );

    let exported = export_references(&refs, ReferenceFormat::Bibtex).expect("export bibtex");
    let back = parse_references(&exported, ReferenceFormat::Bibtex).expect("re-parse bibtex");
    assert_eq!(back.len(), 2);
    assert_eq!(back[0].item_type, ItemType::ArticleJournal);
    assert_eq!(back[1].item_type, ItemType::Thesis);
    // `@phdthesis` harus kembali ditulis sebagai `@phdthesis` (lossless entry type).
    assert!(exported.contains("@phdthesis{sukarno1945"));
    assert!(
        !back[0].title.contains('{'),
        "judul hasil impor bersih dari kurawal"
    );
    assert!(
        exported.contains("{Aceh}"),
        "ekspor melindungi kata bermodal tertentu dengan kurawal"
    );
    assert!(
        back[0].authors[0].given_name.is_empty(),
        "roundtrip Masroni tetap literal tanpa inisial"
    );
}

#[test]
fn bibtex_unclosed_brace_returns_error_not_panic() {
    let err = parse_references(
        "@article{broken, title = {Belum ditutup... \n",
        ReferenceFormat::Bibtex,
    );
    assert!(err.is_err());
}

#[test]
fn ris_handles_ris_tags_and_linked_pdf_via_file_and_l1() {
    let dir = temp_dir("ris-l1-pdf");
    let pdf_path = write_fake_pdf(&dir.join("artikel uji.pdf"));
    let ris_text = format!(
        "TY  - JOUR\r\nTI  - Risiko Bencana di Pesisir {nama}\r\nAU  - Lestari, Sari\r\nAU  - Masroni\r\nJO  - Jurnal Ilmu Kelautan\r\nPY  - 2022/05/17\r\nVL  - 8\r\nIS  - 2\r\nSP  - 45\r\nEP  - 58\r\nDO  - https://doi.org/10.9999/xyz.8\r\nSN  - 0216-1234\r\nKW  - Pesisir; Aceh\r\nL1  - file://{pdf_uri}\r\nER  - \r\n",
        nama = "Aceh",
        pdf_uri = pdf_path.to_string_lossy().replace(' ', "%20")
    );

    let refs = parse_references(&ris_text, ReferenceFormat::Ris).expect("parse ris");
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].item_type, ItemType::ArticleJournal);
    assert_eq!(refs[0].pages, "45-58");
    assert_eq!(refs[0].year, Some(2022));
    assert_eq!(refs[0].month, Some(5));
    assert_eq!(refs[0].authors.len(), 2);
    assert_eq!(refs[0].issn, "0216-1234");
    assert_eq!(
        refs[0].tags,
        vec!["Pesisir".to_string(), "Aceh".to_string()]
    );

    // Simpan berkas .ris dan pakai `import_with_linked_pdfs` (format L1 -> decode file URI).
    let ris_file = dir.join("sample.ris");
    fs::write(&ris_file, &ris_text).expect("tulis ris");
    let (imported, links) =
        import_with_linked_pdfs(&ris_file, None).expect("import_with_linked_pdfs");
    assert_eq!(imported.len(), 1);
    assert_eq!(
        links.len(),
        1,
        "harus menemukan PDF lokal dari tag L1: {links:?}"
    );
    assert_eq!(
        links[0].source_path.canonicalize().ok(),
        pdf_path.canonicalize().ok()
    );

    // Roundtrip RIS.
    let out_ris = export_references(&imported, ReferenceFormat::Ris).expect("export ris");
    let again = parse_references(&out_ris, ReferenceFormat::Ris).expect("parse ulang ris");
    assert_eq!(again[0].doi, imported[0].doi);
    assert_eq!(again[0].pages, "45-58");

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn enw_and_nbrib_formats_parse_and_roundtrip() {
    let enw = "%0 Journal Article\n%A Hartono, Budi\n%A Masroni\n%E Wibowo, Agus\n%T Kualitas Air Sungai Aceh\n%J Jurnal Lingkungan\n%V 11\n%N 1\n%P 10-20\n%D 2021\n%R 10.1000/enw1\n%@ 1234-5679\n%K lingkungan, air\n";
    let refs = parse_references(enw, ReferenceFormat::EndNoteTagged).expect("parse enw");
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].item_type, ItemType::ArticleJournal);
    assert_eq!(refs[0].authors.len(), 3);
    assert_eq!(refs[0].editors_only().len(), 1);
    assert_eq!(refs[0].issn, "1234-5679");
    let out = export_references(&refs, ReferenceFormat::EndNoteTagged).expect("export enw");
    let back = parse_references(&out, ReferenceFormat::EndNoteTagged).expect("re-parse enw");
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].title, "Kualitas Air Sungai Aceh");
    assert_eq!(back[0].doi, "10.1000/enw1");

    let nbib = "PMID- 32000001\nTI  - Deteksi Dini Diabetes Melitus Tipe 2 pada Lansia di Aceh.\nAB  - Deteksi dini diabetes.\n      Fokus pada skrining primer.\nFAU - Mukhlis, Aisyah Nurul\nAU  - Mukhlis AN\nFAU - Masroni\nAU  - Masroni\nJT  - Jurnal Kedokteran Aceh\nDP  - 2023 Mar 15\nVI  - 20\nIP  - 1\nPG  - 33-41\nLID - 10.5555/dm.77 [doi]\nMH  - Diabetes Mellitus, Type 2\nMH  - Aged\nIS  - 1234-567X\n\n";
    let nrefs = parse_references(nbib, ReferenceFormat::Nbib).expect("parse nbib");
    assert_eq!(nrefs.len(), 1);
    assert_eq!(nrefs[0].pmid, "32000001");
    assert_eq!(nrefs[0].doi, "10.5555/dm.77");
    assert_eq!(nrefs[0].year, Some(2023));
    assert_eq!(nrefs[0].month, Some(3));
    assert_eq!(nrefs[0].authors.len(), 2);
    assert!(
        nrefs[0].abstract_text.contains("skrining primer"),
        "continuation 6 spasi digabung ke AB/TI"
    );
    assert_eq!(nrefs[0].tags.len(), 2);

    let nout = export_references(&nrefs, ReferenceFormat::Nbib).expect("export nbib");
    assert_eq!(sniff_format(&nout), Some(ReferenceFormat::Nbib));
    let nback = parse_references(&nout, ReferenceFormat::Nbib).expect("re-parse nbib");
    assert_eq!(nback[0].pmid, "32000001");
    assert_eq!(nback[0].doi, "10.5555/dm.77");
}

#[test]
fn csl_json_and_hayagriva_yaml_roundtrip_preserves_fields_and_types() {
    let mut r = Reference::new("Komputasi Awan untuk Sistem Publik Asia Tenggara");
    r.item_type = ItemType::ArticleJournal;
    r.doi = "10.3210/cloud.12".to_string();
    r.issn = "1234-567X".to_string();
    r.eissn = "2345-6780".to_string();
    r.publisher = "Universitas Indonesia".to_string();
    r.publisher_place = "Depok".to_string();
    r.year = Some(2024);
    r.month = Some(11);
    r.pages = "100–119".to_string();
    r.abstract_text = "Abstrak singkat".to_string();
    r.language = "Bahasa Indonesia".to_string();
    r.tags = vec!["Cloud".to_string(), "Indonesia".to_string()];
    r.add_author(Author::person("Pratama", "Yudha"));
    r.add_author(Author::literal("Masroni"));
    let mut ed = Author::person("Siregar", "Ani");
    ed.role = sitasirs_core_model::AuthorRole::Editor;
    r.add_author(ed);
    r.extra_json = serde_json::json!({"file": "attachments:awan.pdf:/tmp/awan.pdf"}).to_string();

    let csl_text = export_references(std::slice::from_ref(&r), ReferenceFormat::CslJson)
        .expect("export csl-json");
    let back_csl = parse_references(&csl_text, ReferenceFormat::CslJson).expect("parse csl-json");
    assert_eq!(back_csl.len(), 1);
    assert_eq!(back_csl[0].doi, "10.3210/cloud.12");
    assert_eq!(back_csl[0].eissn, "2345-6780");
    assert_eq!(back_csl[0].pages, "100-119");
    assert_eq!(back_csl[0].editors_only().len(), 1);
    assert_eq!(
        back_csl[0].authors[1].literal_name.as_deref(),
        Some("Masroni")
    );

    // Hayagriva YAML: harus valid dibaca `hayagriva::io::from_yaml_str` (kompatibel Typst) dan roundtrip ke kita.
    let yml = export_references(std::slice::from_ref(&r), ReferenceFormat::HayagrivaYaml)
        .expect("export yml");
    let lib =
        hayagriva::io::from_yaml_str(&yml).expect("hayagriva crate harus bisa membaca YAML kita!");
    assert_eq!(lib.iter().count(), 1);
    let first = lib.iter().next().expect("ada 1 entri");
    assert_eq!(first.doi(), Some("10.3210/cloud.12"));
    assert_eq!(
        first.title().map(ToString::to_string).as_deref(),
        Some("Komputasi Awan untuk Sistem Publik Asia Tenggara")
    );

    let back_yml = parse_references(&yml, ReferenceFormat::HayagrivaYaml).expect("parse yml");
    assert_eq!(back_yml.len(), 1);
    assert_eq!(back_yml[0].title, r.title);
    assert_eq!(back_yml[0].doi, "10.3210/cloud.12");
    assert_eq!(back_yml[0].year, Some(2024));
    assert_eq!(back_yml[0].month, Some(11));
    assert_eq!(back_yml[0].tags, r.tags);
    assert_eq!(back_yml[0].language, "Bahasa Indonesia");
    assert_eq!(back_yml[0].eissn, "2345-6780");
    assert_eq!(back_yml[0].container_title, r.container_title);
}

#[test]
fn custom_csl_type_preserved_on_roundtrip_and_windows1252_decoded() {
    let json = r#"[{"id":"c1","type":"standard-custom","title":"Aturan Adat Laut Aceh","author":[{"literal":"Masroni"}],"customField":"tetap ada"}]"#;
    let items = parse_references(json, ReferenceFormat::CslJson).expect("parse custom csl");
    assert_eq!(items.len(), 1);
    assert!(items[0].extra_str("raw_csl_type").is_some());
    let exported = export_references(&items, ReferenceFormat::CslJson).expect("export");
    let val: serde_json::Value = serde_json::from_str(&exported).expect("parse json output");
    assert_eq!(val[0]["type"], "standard-custom");
    assert_eq!(val[0]["customField"], "tetap ada");

    // Byte Windows-1252: `Kopernikus \x93Teori\x94 Képler \xE9` — pastikan smart-quote & aksen terbaca.
    let cp_bytes = b"Judul \x93Kopi Aceh\x94 dan Caf\xE9";
    let decoded = decode_reference_bytes(cp_bytes);
    assert_eq!(decoded, "Judul “Kopi Aceh” dan Café");

    let bom_utf8 = b"\xEF\xBB\xBFPengabdian Masyarakat";
    assert_eq!(decode_reference_bytes(bom_utf8), "Pengabdian Masyarakat");
}

#[test]
fn parse_auto_and_import_from_path_detect_formats() {
    let src = "@article{a1, title={Tes}, author={Lestari, Sari}}";
    let (fmt, items) = parse_auto(src).expect("auto bibtex");
    assert_eq!(fmt, ReferenceFormat::Bibtex);
    assert_eq!(items.len(), 1);

    let dir = temp_dir("autodetect");
    let p = dir.join("ref.bib");
    fs::write(&p, src).expect("write bib");
    let (f2, i2) = import_from_path(&p).expect("import_from_path");
    assert_eq!(f2, ReferenceFormat::Bibtex);
    assert_eq!(i2[0].title, "Tes");
    let _ = FormatError::UnknownFormat; // pastikan tipe error bisa diakses publik.
    fs::remove_dir_all(&dir).ok();
}

// ---------------------------------------------------------------------------
// Test migrasi SQLite read-only: Zotero & Mendeley dengan database buatan.
// ---------------------------------------------------------------------------

#[test]
fn zotero_readonly_sqlite_copy_migrates_items_creators_collections_and_pdfs_safely() {
    let dir = temp_dir("zotero-db-migrate");
    let db_path = dir.join("zotero.sqlite");
    let storage_pdf_dir = dir.join("storage").join("ATTC0001");
    fs::create_dir_all(&storage_pdf_dir).expect("mkdir storage/ATTC0001");
    write_fake_pdf(&storage_pdf_dir.join("paper.pdf"));

    // Buat database Zotero simulasi dengan WAL yang belum di-checkpoint (menguji salinan -wal ikut disertakan!).
    {
        let conn = Connection::open(&db_path).expect("open synth zotero db");
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA wal_autocheckpoint = 0;
            CREATE TABLE items (itemID INTEGER PRIMARY KEY, itemTypeID INTEGER NOT NULL, key TEXT NOT NULL);
            CREATE TABLE itemTypes (itemTypeID INTEGER PRIMARY KEY, typeName TEXT NOT NULL);
            CREATE TABLE deletedItems (itemID INTEGER PRIMARY KEY);
            CREATE TABLE fields (fieldID INTEGER PRIMARY KEY, fieldName TEXT NOT NULL);
            CREATE TABLE itemData (itemID INTEGER, fieldID INTEGER, valueID INTEGER);
            CREATE TABLE itemDataValues (valueID INTEGER PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE creators (creatorID INTEGER PRIMARY KEY, lastName TEXT, firstName TEXT, fieldMode INTEGER DEFAULT 0);
            CREATE TABLE creatorTypes (creatorTypeID INTEGER PRIMARY KEY, creatorType TEXT);
            CREATE TABLE itemCreators (itemID INTEGER, creatorID INTEGER, creatorTypeID INTEGER, orderIndex INTEGER);
            CREATE TABLE tags (tagID INTEGER PRIMARY KEY, name TEXT);
            CREATE TABLE itemTags (itemID INTEGER, tagID INTEGER, type INTEGER DEFAULT 0);
            CREATE TABLE collections (collectionID INTEGER PRIMARY KEY, collectionName TEXT, parentCollectionID INTEGER);
            CREATE TABLE collectionItems (collectionID INTEGER, itemID INTEGER);
            CREATE TABLE itemAttachments (itemID INTEGER PRIMARY KEY, parentItemID INTEGER, linkMode INTEGER, path TEXT);

            INSERT INTO itemTypes VALUES (1, 'journalArticle'), (2, 'attachment'), (3, 'note');
            INSERT INTO items VALUES (10, 1, 'ITEM0001'), (20, 2, 'ATTC0001'), (30, 3, 'NOTE0001'), (40, 1, 'TRASH01');
            INSERT INTO deletedItems VALUES (40);

            INSERT INTO fields (fieldID, fieldName) VALUES (1,'title'),(2,'publicationTitle'),(3,'date'),(4,'DOI'),(5,'volume'),(6,'issue'),(7,'pages'),(8,'extra');
            INSERT INTO itemDataValues VALUES
              (101,'Studi Literasi Kesehatan Aceh'),
              (102,'Jurnal Kesehatan Aceh'),
              (103,'2019-05-12'),
              (104,'https://doi.org/10.1111/ACAD.9'),
              (105,'15'),
              (106,'2'),
              (107,'100-110'),
              (108,'Citation Key: masroni2019\nPMID: 98765432');
            INSERT INTO itemData (itemID, fieldID, valueID) VALUES
              (10,1,101),(10,2,102),(10,3,103),(10,4,104),(10,5,105),(10,6,106),(10,7,107),(10,8,108);

            INSERT INTO creators VALUES (1,'Masroni','',1),(2,'Lestari','Siti',0),(3,'Badan Kesehatan','',1),(4,'Editor Utama','Budi',0);
            INSERT INTO creatorTypes VALUES (1,'author'),(2,'editor');
            INSERT INTO itemCreators VALUES (10,1,1,0),(10,2,1,1),(10,3,1,2),(10,4,2,0);

            INSERT INTO tags VALUES (1,'SINTA 2'),(2,'Kesehatan');
            INSERT INTO itemTags VALUES (10,1,0),(10,2,0);

            INSERT INTO collections VALUES (1,'Skripsi 2019',2),(2,'Tesisku',NULL);
            INSERT INTO collectionItems VALUES (1,10);

            INSERT INTO itemAttachments (itemID, parentItemID, linkMode, path) VALUES (20, 10, 0, 'storage:paper.pdf');
            INSERT INTO itemDataValues VALUES (199,'PDF - Belum Dibaca');
            INSERT INTO itemData (itemID, fieldID, valueID) VALUES (20,1,199);
            "#
        )
        .expect("insert zotero fixture data");
        // Biarkan koneksi tetap terbuka sebentar agar ada `-wal` yang belum checkpoint — salin juga sidecar.
        let wal_path = dir.join("zotero.sqlite-wal");
        assert!(wal_path.exists(), "WAL sidecar ada sebelum impor");
        conn.close().ok();
    }

    // Catat ukuran dan mtime file sumber — tidak boleh berubah karena kita membuka SALINAN!
    let before_meta = fs::metadata(&db_path).expect("metadata sebelum");
    let before_len = before_meta.len();

    let summary = import_from_zotero_sqlite_copy(&db_path).expect("migrasi zotero read-only");
    assert_eq!(summary.source_kind, "zotero");
    assert_eq!(
        summary.references.len(),
        1,
        "attachment, note, dan deletedItems tidak diimpor sebagai referensi"
    );
    let r = &summary.references[0];
    assert_eq!(r.title, "Studi Literasi Kesehatan Aceh");
    assert_eq!(r.doi, "10.1111/acad.9");
    assert_eq!(r.year, Some(2019));
    assert_eq!(r.month, Some(5));
    assert_eq!(r.day, Some(12));
    assert_eq!(r.citekey, "masroni2019");
    assert_eq!(r.pmid, "98765432");
    assert_eq!(r.authors.len(), 4);
    assert_eq!(r.editors_only().len(), 1);
    assert!(r.authors[0].is_single_name || r.authors[0].literal_name.is_some());
    assert!(
        r.authors[0].given_name.is_empty(),
        "Masroni literal tanpa given name"
    );
    assert_eq!(r.authors[1].family_name, "Lestari");
    assert!(
        r.authors[2].literal_name.is_some(),
        "Badan Kesehatan fieldMode=1 literal"
    );

    assert_eq!(
        summary.linked_pdfs.len(),
        1,
        "PDF lokal di storage/ATTC0001/paper.pdf ditemukan"
    );
    assert!(summary.linked_pdfs[0].source_path.is_file());

    assert!(
        summary
            .collections
            .iter()
            .any(|(lid, cname)| lid == &r.id && cname == "Tesisku/Skripsi 2019"),
        "koleksi Zotero berhierarki ikut terbawa: {:?}",
        summary.collections
    );

    assert_eq!(
        fs::metadata(&db_path).expect("metadata sesudah").len(),
        before_len,
        "ukuran DB Zotero asli tidak berubah"
    );

    // Uji juga integrasi dengan `storage` — PDF disalin ke folder pdfs/ dan DB hanya menyimpan relative path!
    let lib_root = temp_dir("zotero-migrate-into-library");
    {
        let mut db = sitasirs_storage::LibraryDb::open(&lib_root).expect("open LibraryDb");
        db.import_references_batch(&summary.references, None)
            .expect("import batch ke storage");
        let found = db.list_by_exact_doi("10.1111/acad.9").expect("cari doi");
        assert_eq!(found.len(), 1);
        let saved = &found[0];
        assert_eq!(saved.citekey, "masroni2019");

        // Kolom path PDF di DB adalah relative path (`pdfs/...`) — tidak pernah path absolut Zotero!
        let att = db
            .attach_pdf_from_disk(
                &saved.id,
                &summary.linked_pdfs[0].source_path,
                true,
                Some(11),
                false,
            )
            .expect("attach pdf");
        assert!(
            att.relative_path.starts_with("pdfs/"),
            "relative_path harus di pdfs/: {}",
            att.relative_path
        );
        assert!(
            !att.relative_path
                .contains(&dir.to_string_lossy().to_string()),
            "path absolut sumber tidak masuk DB"
        );
        assert!(
            lib_root.join(&att.relative_path).is_file(),
            "file PDF disalin ke penyimpanan SitasiRS"
        );
    }
    fs::remove_dir_all(&dir).ok();
    fs::remove_dir_all(&lib_root).ok();
}

#[test]
fn mendeley_readonly_sqlite_copy_reads_documents_contributors_files() {
    let dir = temp_dir("mendeley-db-migrate");
    let db_path = dir.join("mendeley.sqlite");
    let pdf_path = write_fake_pdf(&dir.join("mendeley-doc.pdf"));

    {
        let conn = Connection::open(&db_path).expect("open synth mendeley db");
        conn.execute_batch(
            r#"
            CREATE TABLE Documents (
                id INTEGER PRIMARY KEY,
                title TEXT,
                year INTEGER,
                doi TEXT,
                issn TEXT,
                type INTEGER,
                url TEXT,
                abstract TEXT,
                pages TEXT
            );
            CREATE TABLE Contributors (id INTEGER PRIMARY KEY, firstnames TEXT, lastnames TEXT);
            CREATE TABLE DocumentContributors (document INTEGER, contributor INTEGER, role TEXT, "order" INTEGER);
            CREATE TABLE DocumentFiles (document INTEGER, location TEXT);
            CREATE TABLE Keywords (id INTEGER PRIMARY KEY, name TEXT);
            CREATE TABLE DocumentKeywords (document INTEGER, keyword INTEGER);
            CREATE TABLE Folders (id INTEGER PRIMARY KEY, name TEXT);
            CREATE TABLE FolderDocument (folder INTEGER, document INTEGER);

            INSERT INTO Documents (id, title, year, doi, issn, type, url, abstract, pages) VALUES
                (101, 'Model Kecerdasan Buatan untuk Pendidikan Nusantara', 2022, '10.2222/MEND.3', '2087-1234', 'Journal Article', 'https://example.com/a/1', 'Abstrak Mendeley.', '55-65'),
                (102, 'Buku Panduan Riset', 2020, '', '', 'Book', '', '', '');
            INSERT INTO Contributors VALUES (1, 'Rizki', 'Fauzan'), (2, '', 'Masroni');
            INSERT INTO DocumentContributors VALUES (101, 1, 'author', 0), (101, 2, 'author', 1);
        "#
        )
        .expect("insert mendeley base");

        let pdf_url = format!("file://{}", pdf_path.to_string_lossy());
        conn.execute(
            "INSERT INTO DocumentFiles (document, location) VALUES (101, ?1)",
            rusqlite::params![pdf_url],
        )
        .expect("insert file");
        conn.execute_batch(
            r#"
            INSERT INTO Keywords VALUES (1, 'AI Pendidikan');
            INSERT INTO DocumentKeywords VALUES (101, 1);
            INSERT INTO Folders VALUES (1, 'Skripsi AI');
            INSERT INTO FolderDocument VALUES (1, 101);
            "#,
        )
        .expect("insert mendeley extras");
        conn.close().ok();
    }

    let summary =
        crate::import_from_mendeley_sqlite_copy(&db_path).expect("migrasi mendeley read-only");
    assert_eq!(summary.source_kind, "mendeley");
    assert_eq!(summary.references.len(), 2);
    let art = summary
        .references
        .iter()
        .find(|r| r.title.starts_with("Model Kecerdasan"))
        .expect("artikel mendeley ada");
    assert_eq!(art.doi, "10.2222/mend.3");
    assert_eq!(art.issn, "2087-1234");
    assert_eq!(art.year, Some(2022));
    assert_eq!(art.pages, "55-65");
    assert_eq!(art.authors.len(), 2);
    assert_eq!(art.authors[0].family_name, "Fauzan");
    assert_eq!(art.authors[0].given_name, "Rizki");
    assert!(
        art.authors[1].literal_name.is_some(),
        "Masroni dari Contributors firstnames kosong menjadi literal"
    );
    assert_eq!(art.tags, vec!["AI Pendidikan".to_string()]);

    assert!(
        summary
            .collections
            .iter()
            .any(|(lid, c)| lid == &art.id && c == "Skripsi AI")
    );
    assert!(
        summary
            .linked_pdfs
            .iter()
            .any(|lp: &LinkedPdfCandidate| lp.reference_id == art.id)
    );

    fs::remove_dir_all(&dir).ok();
}

// ---------------------------------------------------------------------------
// Audit A-P0-01 / A-P4-02: escape field BibTeX & round-trip ekspor->impor.
// ---------------------------------------------------------------------------

#[test]
fn bibtex_field_value_selalu_seimbang_dan_bebas_karakter_kendali() {
    let seimbang = crate::bibtex::format_bibtex_field_value("Judul {COVID-19} biasa");
    assert!(seimbang.starts_with('{'));
    assert!(seimbang.ends_with('}'));
    assert!(seimbang.contains("{COVID-19}"));

    for nilai in [
        "Rusak } di tengah",
        "Rusak { di tengah",
        "}}} banyak",
        "{{{ banyak",
    ] {
        let hasil = crate::bibtex::format_bibtex_field_value(nilai);
        assert_eq!(
            hasil.matches('{').count(),
            hasil.matches('}').count(),
            "kurung harus seimbang untuk {nilai:?} -> {hasil:?}"
        );
    }

    let kendali = crate::bibtex::format_bibtex_field_value("A\u{0}B\u{1}C\nD\tE");
    assert!(!kendali.contains('\u{0}'));
    assert!(!kendali.contains('\u{1}'));
    assert!(kendali.contains('\n'));
    assert!(kendali.contains('\t'));
}

#[test]
fn bibtex_ekspor_impor_ulang_tetap_dapat_diparse_dengan_judul_rusak() {
    let sumber = "@article{rusak1,\n  title = {Dampak {COVID-19} pada layanan publik},\n  author = {Mukhlis, A.},\n  year = {2024}\n}\n";
    let mut refs = crate::bibtex::parse_bibtex(sumber).expect("parse bibtex sumber");
    assert_eq!(refs.len(), 1);

    // Judul dunia nyata yang mengandung kurung tak seimbang (sisa ekstraksi PDF).
    refs[0].title = "Rusak } dan { tidak seimbang".to_string();
    let diekspor = crate::bibtex::export_bibtex(&refs);
    let ulang = crate::bibtex::parse_bibtex(&diekspor).expect("hasil ekspor harus dapat diparse");

    assert_eq!(ulang.len(), 1, "satu entri harus kembali utuh");
    assert!(
        ulang[0].title.contains("Rusak"),
        "judul harus kembali: {:?}",
        ulang[0].title
    );
}

// ---------------------------------------------------------------------------
// Audit A-P4-01 & A-P4-07: cakupan parser RIS/ENW/NBIB dan ketahanan input aneh.
// ---------------------------------------------------------------------------

#[test]
fn ris_enw_nbib_memetakan_field_utama() {
    let ris =
        "TY  - JOUR\nTI  - Judul RIS\nAU  - Sari, Dewi\nPY  - 2021\nDO  - 10.1000/ris.1\nER  - \n";
    let refs = crate::parse_references(ris, crate::ReferenceFormat::Ris).expect("parse RIS");
    assert_eq!(refs.len(), 1, "satu rekaman RIS");
    assert!(refs[0].title.contains("Judul RIS"));
    assert!(!refs[0].authors.is_empty(), "penulis RIS harus terbaca");

    let enw = "%0 Journal Article\n%T Judul ENW\n%A Sari, Dewi\n%D 2020\n%R 10.1000/enw.1\n";
    let refs =
        crate::parse_references(enw, crate::ReferenceFormat::EndNoteTagged).expect("parse ENW");
    assert_eq!(refs.len(), 1, "satu rekaman ENW");
    assert!(refs[0].title.contains("Judul ENW"));
    assert!(!refs[0].authors.is_empty(), "penulis ENW harus terbaca");

    let nbib = "PMID- 12345678\nTI  - Judul NBIB\nAU  - Sari D\nDP  - 2019\n";
    let refs = crate::parse_references(nbib, crate::ReferenceFormat::Nbib).expect("parse NBIB");
    assert!(!refs.is_empty());
    assert!(refs[0].title.contains("Judul NBIB"));
}

#[test]
fn semua_parser_tahan_terhadap_input_tidak_wajar() {
    // A-P4-07: fuzz ringan deterministik — parser boleh menolak, tetapi tidak boleh panic.
    let mut inputs: Vec<String> = vec![
        String::new(),
        "\u{0}\u{1}\u{2}\u{7F}".to_string(),
        "@article{".to_string(),
        "@article{a, title={".to_string(),
        "TY  - \nER  - \n".to_string(),
        "%0 Journal Article\n%T \n".to_string(),
        "A".repeat(20_000),
        "[{\"title\":".to_string(),
    ];
    inputs.push("{".repeat(2_000));
    inputs.push("}".repeat(2_000));
    for format in [
        crate::ReferenceFormat::Bibtex,
        crate::ReferenceFormat::Ris,
        crate::ReferenceFormat::EndNoteTagged,
        crate::ReferenceFormat::Nbib,
        crate::ReferenceFormat::CslJson,
        crate::ReferenceFormat::HayagrivaYaml,
    ] {
        for teks in &inputs {
            // Hasil boleh Ok maupun Err; yang diuji adalah tidak ada panic/abort.
            let hasil = crate::parse_references(teks, format);
            if let Ok(refs) = hasil {
                assert!(refs.len() <= 10_000, "hasil parser tidak boleh meledak");
            }
        }
        let _ = crate::parse_auto("");
    }
}
