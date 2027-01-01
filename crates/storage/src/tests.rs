//! Tes integrasi `storage` terhadap SQLite nyata (`bundled`, WAL, FTS5, foreign_keys).

use std::fs;

use sitasirs_core_model::{
    Author, ItemType, Note, ReadingStatus, Reference, SmartFilter, VerificationStatus,
    normalize_relative_pdf_path, now_iso8601,
};
use sitasirs_id_norm::generate_citekey;

use crate::{LibraryDb, ListScope, StorageError};

fn temp_root(label: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "sitasirs-storage-test-{label}-{}-{}",
        std::process::id(),
        sitasirs_core_model::generate_short_id()
    ));
    fs::create_dir_all(&dir).expect("buat folder temp");
    dir
}

fn sample_ref(title: &str, doi: &str, family: &str, year: i32) -> Reference {
    let mut r = Reference::new(title);
    r.item_type = ItemType::ArticleJournal;
    r.add_author(Author::person(family, "Sari"));
    r.year = Some(year);
    r.doi = doi.to_string();
    r.citekey = generate_citekey(
        "{author}{year}{firstword}",
        &[family.to_string()],
        r.year,
        &r.title,
    );
    r
}

#[test]
fn open_creates_portable_folders_wal_and_fts5() {
    let root = temp_root("open-wal-fts");
    {
        let db = LibraryDb::open(&root).expect("open db");
        assert!(root.join("library.sqlite").exists());
        assert!(root.join("pdfs").is_dir());
        assert!(root.join("csl_styles").is_dir());
        assert!(root.join("exports").is_dir());

        let mode: String = db
            .connection()
            .query_row("PRAGMA journal_mode;", [], |r| r.get(0))
            .expect("journal_mode");
        assert_eq!(mode.to_ascii_lowercase(), "wal");

        let fk: i64 = db
            .connection()
            .query_row("PRAGMA foreign_keys;", [], |r| r.get(0))
            .expect("foreign_keys");
        assert_eq!(fk, 1);

        let timeout_ms: i64 = db
            .connection()
            .query_row("PRAGMA busy_timeout;", [], |r| r.get(0))
            .expect("busy_timeout");
        assert_eq!(timeout_ms, 5000);

        let version: i64 = db
            .connection()
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .expect("versi skema");
        assert!(version >= 1);
        db.close_clean().expect("close clean");
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn single_author_many_collections_never_duplicates_item_or_pdf() {
    let root = temp_root("multi-folder");
    {
        let mut db = LibraryDb::open(&root).expect("open");
        let c1 = db.create_collection("Teori Sosiologi", None).expect("c1");
        let c2 = db
            .create_collection("Teori Sosiologi", Some(&c1.id))
            .expect("subfolder dengan nama sama!");
        let c3 = db.create_collection("Metode Kualitatif", None).expect("c3");
        assert_eq!(c1.name, c2.name);

        // Buat PDF kecil berheader %PDF- untuk di-link ke item.
        let external_pdf = root.join("pdf-luar-asli.pdf");
        fs::write(&external_pdf, b"%PDF-1.7\n% isi contoh sitasi pdf\n").expect("tulis pdf contoh");
        let sha_before = crate::import_pdf::sha256_hex(&fs::read(&external_pdf).expect("baca pdf"));

        let mut r = sample_ref(
            "Struktur dan Praktik Sosial Masyarakat Aceh",
            "https://doi.org/10.1234/ACEH.1",
            "Masroni",
            2023,
        );
        r.authors = vec![Author::literal("Masroni")];
        db.save_reference(&mut r).expect("save r");

        let att = db
            .attach_pdf_from_disk(&r.id, &external_pdf, false, Some(12), false)
            .expect("attach pdf");
        assert!(normalize_relative_pdf_path(&att.relative_path).is_ok());
        assert!(!std::path::Path::new(&att.relative_path).is_absolute());
        assert!(!att.relative_path.contains(".."));

        // Masukkan referensi yang SAMA (1 ID) ke 3 folder berbeda.
        db.add_to_collections(
            &[r.id.clone()],
            &[c1.id.clone(), c2.id.clone(), c3.id.clone()],
        )
        .expect("add to 3 folders");

        for cid in [&c1.id, &c2.id, &c3.id] {
            let in_col = db
                .list_references(ListScope::Collection {
                    collection_id: cid.clone(),
                    include_subfolders: false,
                })
                .expect("list col");
            assert_eq!(
                in_col.len(),
                1,
                "1 referensi muncul di folder yang dimaksud"
            );
            assert_eq!(in_col[0].id, r.id);
        }
        assert_eq!(db.list_references(ListScope::All).expect("all").len(), 1);
        assert_eq!(db.count_references().expect("count"), 1);

        // PDF di disk tetap SATU file di folder pdfs/ (file asli di root tidak disentuh/dihapus).
        let pdfs_in_folder: Vec<_> = fs::read_dir(root.join("pdfs"))
            .expect("pdfs")
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file() && e.path().extension().is_some_and(|x| x == "pdf"))
            .collect();
        assert_eq!(pdfs_in_folder.len(), 1);

        // Hapus item dari folder `c1` SAJA: masih ada di c2, c3, dan All References.
        db.remove_from_collections(std::slice::from_ref(&r.id), &c1.id)
            .expect("remove from c1");
        assert_eq!(
            db.list_references(ListScope::Collection {
                collection_id: c1.id.clone(),
                include_subfolders: false
            })
            .expect("c1 after")
            .len(),
            0
        );
        assert_eq!(
            db.list_references(ListScope::All).expect("all after").len(),
            1
        );
        assert!(pdfs_in_folder.iter().all(|e| e.path().exists()));

        // Hapus FOLDER c2 dan c3: referensi dan PDF tetap ada utuh!
        db.delete_collection(&c2.id).expect("del c2");
        db.delete_collection(&c3.id).expect("del c3");
        assert_eq!(
            db.list_references(ListScope::All)
                .expect("all after del col")
                .len(),
            1
        );
        assert_eq!(db.attachments_for(&r.id).expect("attachments").len(), 1);

        let sha_after =
            crate::import_pdf::sha256_hex(&fs::read(&external_pdf).expect("baca pdf asli"));
        assert_eq!(sha_before, sha_after, "PDF asli tidak boleh berubah");
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn collection_cycle_is_detected_without_recursion_blowup() {
    let root = temp_root("cycle");
    {
        let db = LibraryDb::open(&root).expect("open");
        let a = db.create_collection("A", None).expect("a");
        let b = db.create_collection("B", Some(&a.id)).expect("b");
        let c = db.create_collection("C", Some(&b.id)).expect("c");
        assert!(matches!(
            db.move_collection(&a.id, Some(&c.id)),
            Err(StorageError::CollectionCycle(_))
        ));
        assert!(matches!(
            db.move_collection(&a.id, Some(&a.id)),
            Err(StorageError::CollectionCycle(_))
        ));
        // Memindahkan B ke bawah root (None) sah.
        db.move_collection(&b.id, None).expect("move valid");
        assert_eq!(db.list_collections().expect("cols").len(), 3);
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn trash_is_non_destructive_until_empty_trash() {
    let root = temp_root("trash");
    {
        let mut db = LibraryDb::open(&root).expect("open");
        let mut r = sample_ref(
            "Makalah Lingkungan Pesisir",
            "10.1234/ling.42",
            "Rahmat",
            2021,
        );
        db.save_reference(&mut r).expect("save");
        let external_pdf = root.join("sampah.pdf");
        fs::write(&external_pdf, b"%PDF-1.4\nisi sampah").expect("pdf");
        db.attach_pdf_from_disk(&r.id, &external_pdf, true, Some(3), false)
            .expect("attach");

        db.trash_reference(&r.id).expect("trash");
        assert_eq!(db.list_references(ListScope::All).expect("all").len(), 0);
        assert_eq!(
            db.list_references(ListScope::Trash).expect("trash").len(),
            1
        );
        assert!(
            db.search("Lingkungan", 10)
                .expect("search trash")
                .is_empty()
        );

        db.restore_from_trash(&r.id).expect("restore");
        assert_eq!(
            db.list_references(ListScope::All)
                .expect("all restored")
                .len(),
            1
        );
        assert_eq!(
            db.search("Lingkungan", 10).expect("search restored").len(),
            1
        );

        // Trash lagi lalu Empty Trash → PDF fisik di folder data ikut terhapus (bila tidak dirujuk yang lain).
        db.trash_reference(&r.id).expect("trash2");
        let att_rel = db.attachments_for(&r.id).expect("atts")[0]
            .relative_path
            .clone();
        let att_abs = root.join(&att_rel);
        assert!(att_abs.exists());
        let deleted = db.empty_trash().expect("empty trash");
        assert_eq!(deleted, 1);
        assert!(
            !att_abs.exists(),
            "PDF fisik dari item di Trash terhapus saat Empty Trash"
        );
        assert_eq!(
            db.list_references(ListScope::All).expect("all end").len(),
            0
        );
    }
    fs::remove_dir_all(&root).ok();
}

/// `A-P4-04` — Empty Trash tidak boleh menghapus berkas PDF yang **masih dipakai** referensi lain.
///
/// Penghapusan baris terjadi dalam satu transaksi; penghapusan berkas fisika hanya dilakukan
/// setelah commit dan setelah dicek ulang terhadap tabel `attachments`. Uji ini mengunci bagian
/// kedua kontrak tersebut (bagian transaksi dikunci
/// `empty_trash_atomik_dan_tidak_menyisakan_baris_yatim`).
#[test]
fn empty_trash_tidak_menghapus_pdf_yang_masih_dipakai() {
    let root = temp_root("empty-trash-shared-pdf");
    {
        let mut db = LibraryDb::open(&root).expect("open");
        let mut tetap = sample_ref("Tetap Aktif", "10.1000/shared.1", "Sari", 2023);
        let mut dibuang = sample_ref("Akan Dibuang", "10.1000/shared.2", "Sari", 2023);
        db.save_reference(&mut tetap).expect("simpan tetap");
        db.save_reference(&mut dibuang).expect("simpan buang");

        let sumber = root.join("bersama.pdf");
        fs::write(&sumber, b"%PDF-1.4\nberkas bersama").expect("tulis pdf");
        db.attach_pdf_from_disk(&tetap.id, &sumber, true, Some(1), false)
            .expect("lampirkan tetap");
        db.attach_pdf_from_disk(&dibuang.id, &sumber, true, Some(1), false)
            .expect("lampirkan dibuang");

        let rel = db.attachments_for(&dibuang.id).expect("atts")[0]
            .relative_path
            .clone();
        let abs = root.join(&rel);
        assert!(abs.exists(), "berkas tersalin ke folder data");
        assert_eq!(
            db.attachments_for(&tetap.id).expect("atts tetap")[0].relative_path,
            rel,
            "prasyarat uji: kedua referensi menunjuk berkas yang sama"
        );

        db.trash_reference(&dibuang.id).expect("trash");
        assert_eq!(db.empty_trash().expect("empty trash"), 1);
        assert!(
            abs.exists(),
            "berkas yang masih dipakai referensi aktif tidak boleh terhapus: {rel}"
        );
        assert_eq!(db.list_references(ListScope::All).expect("all").len(), 1);
        assert_eq!(
            db.attachments_for(&tetap.id).expect("atts akhir").len(),
            1,
            "baris attachment referensi aktif utuh"
        );
        assert_eq!(db.empty_trash().expect("kosong"), 0, "Sampah kosong = 0");
        assert!(
            abs.exists(),
            "Empty Trash kedua tidak menyentuh berkas aktif"
        );
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn search_fts5_covers_metadata_tags_notes_and_pdf_text() {
    let root = temp_root("fts-fields");
    {
        let mut db = LibraryDb::open(&root).expect("open");
        let mut r = sample_ref(
            "Analisis Nutrisi Anak Nelayan",
            "10.1234/nutri.99",
            "Zubaidah",
            2022,
        );
        r.abstract_text =
            "Penelitian mengenai gizi anak di pesisir pantai barat Sumatera".to_string();
        r.tags = vec!["GiziAnak".to_string(), "KesehatanMasyarakat".to_string()];
        db.save_reference(&mut r).expect("save");

        let note = Note {
            id: sitasirs_core_model::generate_id(),
            reference_id: r.id.clone(),
            page_number: Some(14),
            quoted_text: Some("Stunting berkaitan dengan asupan protein hewani".to_string()),
            content_md: "Penting untuk bab tinjauan pustaka sosiologi gizi".to_string(),
            color: "yellow".to_string(),
            created_at: now_iso8601(),
            updated_at: now_iso8601(),
        };
        db.add_note(&note).expect("add note");

        for term in [
            "Nutrisi",
            "Zubaidah",
            "pesisir pantai",
            "10.1234",
            &r.citekey,
            "GiziAnak",
            "Stunting",
            "tinjauan pustaka",
        ] {
            let hits = db.search(term, 20).expect("search");
            assert_eq!(
                hits.len(),
                1,
                "kata '{term}' harus menemukan referensi lewat FTS5"
            );
        }

        // Tambahkan PDF dengan teks unik ke index FTS.
        let pdf = root.join("ekstrak.pdf");
        fs::write(&pdf, b"%PDF-1.4\ntes").expect("pdf");
        let att = db
            .attach_pdf_from_disk(&r.id, &pdf, false, Some(8), false)
            .expect("attach");
        db.set_attachment_extracted_text(
            &att.id,
            "Kata kunci sangat spesifik xyzzyquaternion pada halaman tiga",
        )
        .expect("save pdf text");
        assert_eq!(
            db.search("xyzzyquaternion", 10)
                .expect("search pdf text")
                .len(),
            1
        );
        assert_eq!(db.notes_for(&r.id).expect("notes").len(), 1);
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn import_deduplicates_by_doi_and_undo_restores_metadata() {
    let root = temp_root("dedupe-undo");
    {
        let mut db = LibraryDb::open(&root).expect("open");
        let mut r1 = sample_ref(
            "Efektivitas Metode Pembelajaran",
            "https://doi.org/10.5555/ABC.1",
            "Dewi",
            2020,
        );
        db.save_reference(&mut r1).expect("save r1");

        let mut dup = sample_ref(
            "Efektivitas Metode Pembelajaran (Versi lain)",
            "10.5555/abc.1",
            "Dewi",
            2020,
        );
        dup.title = "Efektivitas Metode Pembelajaran".to_string();
        let sum = db.import_references_batch(&[dup], None).expect("batch");
        assert_eq!(sum.inserted, 0);
        assert_eq!(sum.merged_into_existing, 1);
        assert_eq!(db.count_references().expect("count"), 1);

        // Ubah status baca + undo + redo.
        db.set_reading_status(&r1.id, ReadingStatus::Reading)
            .expect("set reading");
        assert_eq!(
            db.get_reference(&r1.id)
                .expect("get")
                .expect("ada")
                .reading_status,
            ReadingStatus::Reading
        );
        db.undo().expect("undo");
        assert_eq!(
            db.get_reference(&r1.id)
                .expect("get")
                .expect("ada")
                .reading_status,
            ReadingStatus::Unread
        );
        db.redo().expect("redo");
        assert_eq!(
            db.get_reference(&r1.id)
                .expect("get")
                .expect("ada")
                .reading_status,
            ReadingStatus::Reading
        );

        // Edit judul lalu undo harus mengembalikan judul persis.
        let mut edited = db.get_reference(&r1.id).expect("get").expect("ada");
        edited.title = "Judul yang Disunting Sementara".to_string();
        db.save_reference(&mut edited).expect("save edited");
        assert_eq!(
            db.get_reference(&r1.id).expect("get").expect("ada").title,
            "Judul yang Disunting Sementara"
        );
        db.undo().expect("undo title");
        assert_eq!(
            db.get_reference(&r1.id).expect("get").expect("ada").title,
            "Efektivitas Metode Pembelajaran"
        );
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn merge_references_moves_attachments_and_notes_without_losing_data() {
    let root = temp_root("merge");
    {
        let mut db = LibraryDb::open(&root).expect("open");
        let mut a = sample_ref("Judul A", "10.1000/xyz", "Hidayat", 2024);
        a.container_title = "Jurnal Ilmu Pengetahuan".to_string();
        a.abstract_text = String::new();
        let mut b = sample_ref("Judul B lebih lengkap", "10.1000/xyz", "Hidayat", 2024);
        b.abstract_text = "Abstrak lengkap dari sumber lain".to_string();
        b.add_author(Author::person("Nurdin", "T."));
        db.save_reference(&mut a).expect("save a");
        db.save_reference(&mut b).expect("save b");

        let pdf = root.join("lampiran.pdf");
        fs::write(&pdf, b"%PDF-1.7\nisi lampiran unik").expect("pdf");
        db.attach_pdf_from_disk(&b.id, &pdf, false, Some(9), false)
            .expect("attach b");
        let note = Note {
            id: sitasirs_core_model::generate_id(),
            reference_id: b.id.clone(),
            page_number: Some(2),
            quoted_text: None,
            content_md: "Catatan penting".to_string(),
            color: "green".to_string(),
            created_at: now_iso8601(),
            updated_at: now_iso8601(),
        };
        db.add_note(&note).expect("note b");

        db.merge_references(&a.id, &b.id).expect("merge");
        let m = db.get_reference(&a.id).expect("get merged").expect("ada");
        assert_eq!(m.abstract_text, "Abstrak lengkap dari sumber lain");
        assert_eq!(
            m.authors.len(),
            2,
            "penulis tambahan dari sumber B digabung"
        );
        assert_eq!(db.attachments_for(&a.id).expect("atts").len(), 1);
        assert_eq!(db.notes_for(&a.id).expect("notes").len(), 1);
        assert_eq!(db.list_references(ListScope::All).expect("active").len(), 1);
        // Referensi b tidak hilang permanen — hanya di-Trash dan bisa di-Undo!
        assert!(db.get_reference(&b.id).expect("get b").is_some());
        db.undo().expect("undo merge");
        assert_eq!(
            db.list_references(ListScope::All)
                .expect("active after undo")
                .len(),
            2
        );
        assert_eq!(
            db.attachments_for(&b.id).expect("b att after undo").len(),
            1
        );
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn backup_and_restore_roundtrip_preserves_data_and_relative_paths() {
    let root = temp_root("backup-roundtrip");
    {
        let mut db = LibraryDb::open(&root).expect("open");
        let col = db.create_collection("Koleksi Backup", None).expect("col");
        let mut r = sample_ref(
            "Jurnal Pengabdian Masyarakat",
            "10.7777/pkm.5",
            "Mariana",
            2025,
        );
        r.reading_status = ReadingStatus::KeyPaper;
        r.verification_status = VerificationStatus::Verified;
        db.save_reference_with_collections(&mut r, std::slice::from_ref(&col.id))
            .expect("save with col");

        let pdf = root.join("buku-ajar.pdf");
        fs::write(&pdf, b"%PDF-1.6\nisi").expect("pdf");
        db.attach_pdf_from_disk(&r.id, &pdf, true, Some(40), false)
            .expect("attach");

        let backup_json = db.export_backup_json().expect("export backup");
        assert!(backup_json.contains("Jurnal Pengabdian Masyarakat"));

        let root2 = temp_root("restore-roundtrip");
        {
            let mut db2 = LibraryDb::open(&root2).expect("open2");
            let n = db2
                .import_backup_json(&backup_json, true)
                .expect("import backup");
            assert_eq!(n, 1);
            assert_eq!(db2.list_collections().expect("cols2").len(), 1);
            assert_eq!(db2.list_references(ListScope::All).expect("refs2").len(), 1);
            let restored = &db2.list_references(ListScope::All).expect("refs2")[0];
            assert_eq!(restored.reading_status, ReadingStatus::KeyPaper);
            assert_eq!(
                db2.reference_collection_ids(&restored.id).expect("rc ids"),
                vec![col.id.clone()]
            );
            assert_eq!(db2.all_attachments().expect("all att").len(), 1);
        }
        fs::remove_dir_all(&root2).ok();
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn relative_path_validator_rejects_traversal_and_absolute_paths() {
    assert!(normalize_relative_pdf_path("pdfs/2024/masroni2024.pdf").is_ok());
    assert_eq!(
        normalize_relative_pdf_path("pdfs\\2024\\tes.pdf").expect("slash"),
        "pdfs/2024/tes.pdf"
    );
    for bad in [
        "../rahasia.pdf",
        "pdfs/../rahasia.pdf",
        "/etc/passwd",
        "C:/Users/a.pdf",
        "C:\\Users\\a.pdf",
        "\\\\server\\share\\a.pdf",
        "",
    ] {
        assert!(
            normalize_relative_pdf_path(bad).is_err(),
            "harus menolak {bad}"
        );
    }
}

#[test]
fn single_name_indonesian_author_persists_as_literal_without_given_name_split() {
    let root = temp_root("single-name-db");
    {
        let mut db = LibraryDb::open(&root).expect("open");
        let mut r = sample_ref("Naskah Melayu Kuno di Aceh", "", "Masroni", 2019);
        r.authors = vec![Author::literal("Masroni")];
        db.save_reference(&mut r).expect("save");
        let loaded = db.get_reference(&r.id).expect("get").expect("ada");
        assert_eq!(loaded.authors.len(), 1);
        assert!(loaded.authors[0].literal_name.is_some());
        assert_eq!(loaded.authors[0].given_name, "");
        assert_eq!(loaded.authors[0].family_name, "Masroni");
    }
    fs::remove_dir_all(&root).ok();
}

// ---------------------------------------------------------------------------
// Audit U-P1-03: operasi massal = SATU entri undo, dan satu Ctrl+Z memulihkan semuanya.
// ---------------------------------------------------------------------------
#[test]
fn trash_references_massal_dipulihkan_dengan_satu_undo() {
    let root = temp_root("bulk-undo-trash");
    let mut db = LibraryDb::open(&root).expect("open db");
    let mut ids: Vec<String> = Vec::new();
    for i in 0..5 {
        let mut r = sample_ref(
            &format!("Massal {i}"),
            &format!("10.1000/bulk.{i}"),
            "Sari",
            2024,
        );
        db.save_reference(&mut r).expect("simpan");
        ids.push(r.id);
    }
    let undo_sebelum = db.undo_depth();
    db.trash_references(&ids).expect("trash massal");
    assert_eq!(
        db.undo_depth(),
        undo_sebelum + 1,
        "operasi massal harus menambah tepat satu entri undo"
    );
    assert_eq!(db.list_references(ListScope::All).expect("list").len(), 0);
    assert_eq!(
        db.list_references(ListScope::Trash)
            .expect("list trash")
            .len(),
        5
    );

    // Satu langkah undo harus mengembalikan kelima referensi.
    let label = db.undo().expect("undo").expect("ada langkah undo");
    assert!(!label.is_empty());
    assert_eq!(
        db.list_references(ListScope::All).expect("list").len(),
        5,
        "satu Ctrl+Z harus memulihkan seluruh operasi massal"
    );
    fs::remove_dir_all(&root).ok();
}

#[test]
fn restore_references_massal_juga_satu_entri_undo() {
    let root = temp_root("bulk-undo-restore");
    let mut db = LibraryDb::open(&root).expect("open db");
    let mut ids: Vec<String> = Vec::new();
    for i in 0..3 {
        let mut r = sample_ref(
            &format!("Pulih {i}"),
            &format!("10.1000/restore.{i}"),
            "Sari",
            2025,
        );
        db.save_reference(&mut r).expect("simpan");
        ids.push(r.id);
    }
    db.trash_references(&ids).expect("trash massal");
    let undo_sebelum = db.undo_depth();
    db.restore_references(&ids).expect("restore massal");
    assert_eq!(db.undo_depth(), undo_sebelum + 1);
    assert_eq!(db.list_references(ListScope::All).expect("list").len(), 3);
    fs::remove_dir_all(&root).ok();
}

// ---------------------------------------------------------------------------
// Audit A-P0-03: hapus permanen tidak boleh meninggalkan PDF yatim.
// ---------------------------------------------------------------------------

#[test]
fn purge_reference_mengembalikan_berkas_lampiran_yang_harus_dihapus() {
    let root = temp_root("purge-berkas");
    let mut db = LibraryDb::open(&root).expect("open db");
    let external_pdf = root.join("pdf-luar-purge.pdf");
    fs::write(&external_pdf, b"%PDF-1.7\n% berkas contoh purge\n").expect("tulis pdf");
    let mut r = sample_ref("Purge Berkas", "10.1000/purge.1", "Sari", 2024);
    db.save_reference(&mut r).expect("simpan");
    let att = db
        .attach_pdf_from_disk(&r.id, &external_pdf, false, Some(2), false)
        .expect("attach");
    let att_abs = root.join(&att.relative_path);
    assert!(att_abs.exists(), "berkas lampiran harus ada sebelum purge");

    let files = db.purge_reference(&r.id).expect("purge");
    assert_eq!(files.len(), 1, "satu berkas lampiran harus dikembalikan");
    assert_eq!(files[0], att_abs);
    assert!(
        db.get_reference(&r.id).expect("get").is_none(),
        "baris referensi harus hilang"
    );
    assert_eq!(
        db.search("Purge", 10).expect("search").len(),
        0,
        "indeks FTS harus ikut bersih"
    );
    // Pemanggil (UI) yang mengeksekusi penghapusan berkas fisik.
    for f in files {
        let _ = fs::remove_file(f);
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn purge_references_massal_dan_pemindaian_berkas_yatim() {
    let root = temp_root("purge-massal");
    let mut db = LibraryDb::open(&root).expect("open db");
    let external_pdf = root.join("pdf-luar-massal.pdf");
    fs::write(&external_pdf, b"%PDF-1.7\n").expect("tulis pdf");
    let mut ids = Vec::new();
    for i in 0..2 {
        let mut r = sample_ref(
            &format!("Massal Purge {i}"),
            &format!("10.1000/mp.{i}"),
            "Sari",
            2024,
        );
        db.save_reference(&mut r).expect("simpan");
        db.attach_pdf_from_disk(&r.id, &external_pdf, false, None, false)
            .expect("attach");
        ids.push(r.id);
    }
    let known = db.attachments_for(&ids[0]).expect("atts")[0]
        .relative_path
        .clone();
    let orphan_dir = root.join("pdfs").join("1999");
    fs::create_dir_all(&orphan_dir).expect("dir yatim");
    let orphan_file = orphan_dir.join("yatim.pdf");
    fs::write(&orphan_file, b"%PDF-1.7\n").expect("tulis yatim");

    let orphans = db.find_orphan_attachment_files().expect("pindai");
    assert_eq!(
        orphans.len(),
        1,
        "hanya berkas tanpa baris attachments: {orphans:?}"
    );
    assert_eq!(orphans[0], orphan_file);
    assert!(
        !orphans.contains(&root.join(&known)),
        "berkas yang masih terdaftar tidak boleh dianggap yatim"
    );

    let files = db.purge_references(&ids).expect("purge massal");
    assert_eq!(
        files.len(),
        1,
        "dua referensi memakai satu berkas yang sama"
    );
    for f in files {
        let _ = fs::remove_file(f);
    }
    fs::remove_dir_all(&root).ok();
}

// ---------------------------------------------------------------------------
// Audit A-P2-05 & A-P2-08: limit kueri kosong dan sinkronisasi FTS saat merge.
// ---------------------------------------------------------------------------

#[test]
fn search_kueri_kosong_menghormati_limit() {
    let root = temp_root("search-limit");
    let mut db = LibraryDb::open(&root).expect("open db");
    for i in 0..5 {
        let mut r = sample_ref(
            &format!("Entri Kosong {i}"),
            &format!("10.1000/kosong.{i}"),
            "Sari",
            2024,
        );
        db.save_reference(&mut r).expect("simpan");
    }
    assert_eq!(
        db.search("", 2).expect("kueri kosong").len(),
        2,
        "kueri kosong harus mengikuti limit, bukan mengembalikan seluruh pustaka"
    );
    assert_eq!(db.search("   ", 3).expect("kueri spasi").len(), 3);
    fs::remove_dir_all(&root).ok();
}

#[test]
fn merge_references_menyegarkan_fts_referensi_hasil_gabung() {
    let root = temp_root("merge-fts");
    let mut db = LibraryDb::open(&root).expect("open db");
    let mut a = sample_ref("Judul Tanpa Abstrak", "10.1000/mf.1", "Sari", 2024);
    db.save_reference(&mut a).expect("simpan a");
    let mut b = sample_ref("Judul Kedua", "10.1000/mf.2", "Sari", 2024);
    b.abstract_text = "kataunik abstrak penggabungan".to_string();
    db.save_reference(&mut b).expect("simpan b");
    assert_eq!(db.search("kataunik", 10).expect("sebelum merge").len(), 1);

    db.merge_references(&a.id, &b.id).expect("merge");
    let hits = db.search("kataunik", 10).expect("sesudah merge");
    assert_eq!(hits.len(), 1, "hasil gabung harus tetap dapat ditemukan");
    assert_eq!(hits[0].id, a.id);
    fs::remove_dir_all(&root).ok();
}

// ---------------------------------------------------------------------------
// Audit A-P0-02 & A-P0-04: atomisitas Empty Trash dan FTS saat lampiran dilepas.
// ---------------------------------------------------------------------------

#[test]
fn empty_trash_atomik_dan_tidak_menyisakan_baris_yatim() {
    let root = temp_root("empty-trash-atomik");
    let mut db = LibraryDb::open(&root).expect("open db");
    let mut ids = Vec::new();
    for i in 0..2 {
        let mut r = sample_ref(
            &format!("Sampah {i}"),
            &format!("10.1000/trash.{i}"),
            "Sari",
            2024,
        );
        db.save_reference(&mut r).expect("simpan");
        db.trash_reference(&r.id).expect("trash");
        ids.push(r.id);
    }

    // Penjaga FK `ON DELETE RESTRICT` memaksa DELETE gagal di tengah transaksi.
    db.conn
        .execute_batch(
            "CREATE TABLE guard_fk (rid TEXT REFERENCES \"references\"(id) ON DELETE RESTRICT);",
        )
        .expect("tabel penjaga");
    db.conn
        .execute(
            "INSERT INTO guard_fk (rid) VALUES (?1)",
            rusqlite::params![ids[0]],
        )
        .expect("isi penjaga");

    assert!(
        db.empty_trash().is_err(),
        "Empty Trash harus melaporkan galat bila DELETE gagal"
    );
    assert_eq!(
        db.list_references(ListScope::Trash).expect("trash").len(),
        2,
        "kegagalan harus di-rollback penuh (tidak ada penghapusan sebagian)"
    );

    // Lepas penjaga: operasi yang sama kini berhasil seluruhnya.
    db.conn
        .execute_batch("DELETE FROM guard_fk;")
        .expect("lepas");
    assert_eq!(db.empty_trash().expect("empty trash"), 2);
    assert_eq!(
        db.list_references(ListScope::Trash).expect("akhir").len(),
        0
    );
    fs::remove_dir_all(&root).ok();
}

#[test]
fn remove_attachment_menyegarkan_indeks_pencarian() {
    let root = temp_root("hapus-lampiran-fts");
    let mut db = LibraryDb::open(&root).expect("open db");
    let mut r = sample_ref("Referensi dengan PDF", "10.1000/rmatt.1", "Sari", 2024);
    db.save_reference(&mut r).expect("simpan");
    let pdf = root.join("lampiran.pdf");
    fs::write(&pdf, b"%PDF-1.4\ntes").expect("pdf");
    let att = db
        .attach_pdf_from_disk(&r.id, &pdf, false, Some(3), false)
        .expect("attach");
    db.set_attachment_extracted_text(&att.id, "xyzzyquaternion kata unik di dalam pdf")
        .expect("teks");
    assert_eq!(db.search("xyzzyquaternion", 10).expect("sebelum").len(), 1);

    db.remove_attachment(&att.id).expect("lepas lampiran");
    assert_eq!(
        db.search("xyzzyquaternion", 10).expect("sesudah").len(),
        0,
        "indeks FTS harus ikut bersih setelah lampiran dilepas"
    );
    fs::remove_dir_all(&root).ok();
}

// ---------------------------------------------------------------------------
// Audit A-P4-05 & A-P4-06: impor backup `replace_existing` dan migrasi skema.
// ---------------------------------------------------------------------------

#[test]
fn import_backup_menghormati_replace_existing() {
    let root = temp_root("backup-replace");
    let mut db = LibraryDb::open(&root).expect("open db");
    let mut asli = sample_ref("Asli Satu", "10.1000/bk.1", "Sari", 2024);
    db.save_reference(&mut asli).expect("simpan asli");
    db.set_reference_tags(&asli.id, &["penting".to_string()])
        .expect("tag");
    let backup = db.export_backup_json().expect("ekspor backup");

    // Tambah isi baru setelah backup dibuat.
    let mut tambahan = sample_ref("Tambahan Dua", "10.1000/bk.2", "Sari", 2025);
    db.save_reference(&mut tambahan).expect("simpan tambahan");
    assert_eq!(db.list_references(ListScope::All).expect("awal").len(), 2);

    // replace_existing = true → pustaka kembali persis seperti isi backup.
    let dipulihkan = db
        .import_backup_json(&backup, true)
        .expect("restore replace");
    assert!(dipulihkan >= 1);
    let sesudah = db.list_references(ListScope::All).expect("sesudah replace");
    assert_eq!(sesudah.len(), 1, "isi lama harus diganti, bukan digabung");
    assert_eq!(sesudah[0].title, "Asli Satu");
    assert_eq!(sesudah[0].tags, vec!["penting".to_string()]);

    // replace_existing = false → digabung tanpa menimpa item yang sudah ada.
    let mut ketiga = sample_ref("Ketiga", "10.1000/bk.3", "Sari", 2026);
    db.save_reference(&mut ketiga).expect("simpan ketiga");
    db.import_backup_json(&backup, false)
        .expect("restore gabung");
    let gabung = db.list_references(ListScope::All).expect("sesudah gabung");
    assert_eq!(
        gabung.len(),
        3,
        "mode gabung menambah item baru tanpa menghapus isi pustaka"
    );
    fs::remove_dir_all(&root).ok();
}

#[test]
fn migrasi_skema_tercatat_dan_idempoten_saat_dibuka_ulang() {
    let root = temp_root("migrasi");
    {
        let db = LibraryDb::open(&root).expect("open pertama");
        let versi: i64 = db
            .conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .expect("baca versi");
        assert!(versi >= 1, "migrasi dasar harus tercatat, dapat {versi}");
        let jumlah: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
            .expect("hitung baris migrasi");
        assert!(jumlah >= 1);
    }
    // Membuka ulang tidak boleh menerapkan ulang migrasi yang sama.
    let db2 = LibraryDb::open(&root).expect("open kedua");
    let sesudah: i64 = db2
        .conn
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
        .expect("hitung ulang");
    assert!(sesudah >= 1, "baris migrasi tidak boleh hilang");
    let duplikat: i64 = db2
        .conn
        .query_row(
            "SELECT COUNT(*) FROM (SELECT version FROM schema_migrations GROUP BY version HAVING COUNT(*) > 1)",
            [],
            |r| r.get(0),
        )
        .expect("cek duplikat");
    assert_eq!(duplikat, 0, "versi migrasi tidak boleh diterapkan dua kali");
    fs::remove_dir_all(&root).ok();
}

#[test]
fn sidebar_counts_satu_baca_agregat_dan_galat_tidak_menjadi_nol() {
    // Audit A-P2-01: hitungan sidebar harus datang dari satu rangkaian kueri agregat, bukan
    // satu `list_references` per koleksi. Audit A-P2-13: kerusakan skema harus tampil sebagai
    // galat, bukan "0 referensi".
    let mut db = LibraryDb::open(&temp_root("sidebar_counts")).expect("open");
    let induk = db.create_collection("Induk", None).expect("koleksi induk");
    let anak = db
        .create_collection("Anak", Some(&induk.id))
        .expect("koleksi anak");
    let mut satu = sample_ref("Satu", "10.1000/sc.1", "Sari", 2024);
    db.save_reference(&mut satu).expect("simpan satu");
    let anak_ids = [anak.id.clone()];
    db.set_reference_collections(&satu.id, &anak_ids)
        .expect("relasi koleksi");
    let mut dua = sample_ref("Dua", "10.1000/sc.2", "Sari", 2024);
    db.save_reference(&mut dua).expect("simpan dua");

    let counts = db.sidebar_counts().expect("hitung sidebar");
    assert_eq!(counts.active_total, 2, "total aktif");
    assert_eq!(counts.unfiled, 1, "satu referensi tanpa koleksi");
    assert_eq!(counts.trash, 0, "belum ada isi Trash");
    assert_eq!(
        counts.per_collection.get(&anak.id).copied().unwrap_or(0),
        1,
        "hitungan langsung koleksi anak"
    );
    assert_eq!(
        counts.recursive.get(&induk.id).copied().unwrap_or(0),
        1,
        "hitungan induk harus mencakup subfolder"
    );

    db.connection()
        .execute_batch("DROP TABLE reference_collections")
        .expect("rusak skema");
    assert!(
        db.sidebar_counts().is_err(),
        "galat basis data tidak boleh disamarkan menjadi 0"
    );
}

#[test]
fn migrasi_v2_membuat_indeks_relasi_dan_undo() {
    let db = LibraryDb::open(&temp_root("migrasi_v2")).expect("open");
    for idx in [
        "idx_ref_coll_ref",
        "idx_ref_tags_ref",
        "idx_undo_log_created",
    ] {
        let n: i64 = db
            .connection()
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = ?1",
                [idx],
                |r| r.get(0),
            )
            .expect("cek indeks");
        assert_eq!(n, 1, "migrasi v2 belum membuat indeks {idx}");
    }
    let versi: i64 = db
        .connection()
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |r| r.get(0),
        )
        .expect("baca versi");
    assert!(versi >= 2, "skema harus naik ke v2, dapat {versi}");
}

#[test]
fn riwayat_undo_dipulihkan_setelah_basis_data_dibuka_ulang() {
    let root = temp_root("undo_persist");
    {
        let mut db = LibraryDb::open(&root).expect("open pertama");
        let mut r = sample_ref("Undo Persist", "10.1000/up.1", "Sari", 2024);
        db.save_reference(&mut r).expect("simpan");
        db.trash_references(&[r.id.clone()]).expect("trash");
        assert!(db.can_undo(), "langkah undo harus tercatat");
    }
    let db2 = LibraryDb::open(&root).expect("open kedua");
    assert!(
        db2.can_undo(),
        "riwayat undo harus dipulihkan dari undo_log setelah restart (audit A-P2-04)"
    );
    assert!(db2.undo_depth() >= 1);
}

#[test]
fn smart_filter_diprafilter_di_sql_dengan_hasil_setara() {
    // Audit A-P2-06: filter kini diterjemahkan ke SQL lebih dulu, lalu `matches` tetap menjadi
    // penjaga terakhir. Hasil harus identik dengan semantik lama.
    let mut db = LibraryDb::open(&temp_root("smart_sql")).expect("open");
    let tahun_ini = sitasirs_core_model::current_utc_year();
    for (i, tahun) in [tahun_ini - 20, tahun_ini - 1, tahun_ini]
        .iter()
        .enumerate()
    {
        let mut r = sample_ref(
            &format!("Item {i}"),
            &format!("10.1000/sf.{i}"),
            "Sari",
            *tahun,
        );
        db.save_reference(&mut r).expect("simpan");
    }

    let terbaru = db
        .evaluate_smart_filter(&SmartFilter::RecentYears { years: 5 })
        .expect("filter 5 tahun");
    assert_eq!(
        terbaru.len(),
        2,
        "hanya tahun terkini yang masuk 5 tahun terakhir"
    );
    assert!(terbaru.iter().all(|r| r.year.unwrap_or(0) >= tahun_ini - 4));

    let belum_dibaca = db
        .evaluate_smart_filter(&SmartFilter::Unread)
        .expect("filter belum dibaca");
    assert_eq!(
        belum_dibaca.len(),
        3,
        "semua item baru berstatus belum dibaca"
    );

    let kustom = db
        .evaluate_smart_filter(&SmartFilter::Custom {
            year_min: Some(tahun_ini - 1),
            year_max: None,
            has_pdf: None,
            required_tags: Vec::new(),
            title_contains: "item".to_string(),
        })
        .expect("filter kustom");
    assert_eq!(kustom.len(), 2, "filter tahun kustom harus selektif");

    let tanpa_pdf = db
        .evaluate_smart_filter(&SmartFilter::WithoutPdf)
        .expect("filter tanpa pdf");
    assert_eq!(tanpa_pdf.len(), 3, "belum ada lampiran sama sekali");
}

#[test]
fn terima_verifikasi_massal_satu_transaksi_satu_undo() {
    // Audit A-P2-15: satu klik "terima semua" = satu transaksi + satu entri undo.
    let mut db = LibraryDb::open(&temp_root("bulk_verify")).expect("open");
    let mut ids = Vec::new();
    for i in 0..5 {
        let mut r = sample_ref(
            &format!("Massal {i}"),
            &format!("10.1000/bv.{i}"),
            "Sari",
            2024,
        );
        r.verification_status = VerificationStatus::NeedsReview;
        db.save_reference(&mut r).expect("simpan");
        ids.push(r.id.clone());
    }
    let before = db.undo_depth();
    let changed = db
        .set_verification_status_bulk(&ids, VerificationStatus::Verified)
        .expect("bulk verifikasi");
    assert_eq!(changed, 5, "lima baris berubah");
    assert_eq!(
        db.undo_depth(),
        before + 1,
        "satu operasi massal = satu entri undo"
    );
    for id in &ids {
        let r = db.get_reference(id).expect("baca").expect("ada");
        assert_eq!(r.verification_status, VerificationStatus::Verified);
    }
    db.undo().expect("undo massal");
    for id in &ids {
        let r = db.get_reference(id).expect("baca").expect("ada");
        assert_eq!(
            r.verification_status,
            VerificationStatus::NeedsReview,
            "satu undo harus mengembalikan seluruh batch"
        );
    }
}

/// `A-P4-09` — tolok ukur pustaka 10.000 referensi.
///
/// Bukan uji mikro-presisi (runner CI dipakai bersama), melainkan penjaga regresi **orde
/// besaran**: jalur yang kembali memindai seluruh tabel per baris atau per koleksi akan langsung
/// melewati anggaran ini. Angka terukur dicetak pada pesan asersi agar dapat dibandingkan antar
/// PR.
#[test]
fn tolok_ukur_10k_referensi() {
    let mut db = LibraryDb::open(&temp_root("bench_10k")).expect("open");
    let mut satu = sample_ref("Basis Tolok Ukur", "10.1000/bench.0", "Sari", 2020);
    db.save_reference(&mut satu).expect("simpan basis");
    let backup = db.export_backup_json().expect("ekspor basis");
    let mut nilai: serde_json::Value = serde_json::from_str(&backup).expect("parse backup");
    let templat = nilai["references"][0].clone();
    let mut daftar = Vec::with_capacity(10_000);
    for i in 0..10_000 {
        let mut item = templat.clone();
        item["id"] = serde_json::Value::String(format!("bench-{i:05}"));
        item["citekey"] = serde_json::Value::String(format!("bench{i:05}"));
        item["title"] = serde_json::Value::String(format!("Judul Tolok Ukur Nomor {i}"));
        item["doi"] = serde_json::Value::String(format!("10.1000/bench.{i}"));
        item["year"] = serde_json::Value::Number(serde_json::Number::from(2000 + (i % 25)));
        daftar.push(item);
    }
    nilai["references"] = serde_json::Value::Array(daftar);
    let json = serde_json::to_string(&nilai).expect("serialisasi 10k");

    let t_impor = std::time::Instant::now();
    let masuk = db.import_backup_json(&json, true).expect("impor 10k");
    let d_impor = t_impor.elapsed();
    assert!(
        masuk >= 10_000,
        "seluruh 10.000 referensi masuk (dapat {masuk})"
    );

    let t_list = std::time::Instant::now();
    let semua = db.list_references(ListScope::All).expect("daftar 10k");
    let d_list = t_list.elapsed();
    assert_eq!(semua.len(), 10_000, "jumlah baris sesuai");

    let t_cari = std::time::Instant::now();
    let hasil = db.search("Judul Tolok Ukur", 200).expect("cari 10k");
    let d_cari = t_cari.elapsed();
    assert!(!hasil.is_empty(), "pencarian FTS menemukan hasil");

    let t_sidebar = std::time::Instant::now();
    let angka = db.sidebar_counts().expect("hitung sidebar");
    let d_sidebar = t_sidebar.elapsed();
    assert_eq!(angka.active_total, 10_000);

    let t_filter = std::time::Instant::now();
    let lima_tahun = db
        .evaluate_smart_filter(&SmartFilter::RecentYears { years: 5 })
        .expect("filter 5 tahun");
    let d_filter = t_filter.elapsed();
    assert!(!lima_tahun.is_empty(), "filter 5 tahun mengembalikan hasil");

    // Angka terukur selalu dicetak agar dapat dibandingkan antarrun tanpa harus menggagalkan CI.
    eprintln!(
        "tolok ukur 10k: impor={d_impor:?} list={d_list:?} search={d_cari:?} sidebar={d_sidebar:?} filter={d_filter:?} ({} hasil cari, {} hasil filter)",
        hasil.len(),
        lima_tahun.len()
    );

    // Anggaran bersifat *orde besaran*: runner CI dipakai bersama sehingga waktu dapat
    // berlipat, tetapi kemunduran nyata tetap tertangkap — pola per-baris FTS yang lama butuh
    // 185 detik hanya untuk impor 10.000 baris.
    assert!(
        d_impor.as_secs() < 150,
        "impor 10k terlalu lambat: {d_impor:?} (anggaran 150 s; pola O(N²) lama ≈185 s)"
    );
    assert!(
        d_list.as_secs() < 30,
        "list_references 10k terlalu lambat: {d_list:?} (anggaran 30 s)"
    );
    assert!(
        d_cari.as_secs() < 15,
        "search 10k terlalu lambat: {d_cari:?} (anggaran 15 s, {} hasil)",
        hasil.len()
    );
    assert!(
        d_sidebar.as_secs() < 10,
        "sidebar_counts 10k terlalu lambat: {d_sidebar:?} (anggaran 10 s)"
    );
    assert!(
        d_filter.as_secs() < 15,
        "smart filter 10k terlalu lambat: {d_filter:?} (anggaran 15 s, {} hasil)",
        lima_tahun.len()
    );
}
