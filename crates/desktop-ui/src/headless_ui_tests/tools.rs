//! Alat SitasiRS: audit DOCX, Clean Copy, Traveling Library, retraksi, backup, rantai penuh.

use super::*;

#[test]
fn backup_json_storage_roundtrip_restores_relations_and_renders_restored_ui() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("wave2-backup-json");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    // Tombol Backup/Restore di menu UI produksi melewati picker `rfd` (dilarang di CI Windows headless).
    // Test ini karena itu sengaja memanggil API file `LibraryDb::write_backup_to_file` & `import_backup_json`
    // yang dipakai tombol-tombol itu setelah picker memilih path, lalu memverifikasi isi SQLite & render UI.
    let col_parent = app
        .db
        .create_collection("Koleksi Induk Backup JSON", None)
        .unwrap();
    let col_child = app
        .db
        .create_collection("Subkoleksi Anak Backup JSON", Some(col_parent.id.as_str()))
        .unwrap();

    let mut base = make_ref(
        "Referensi Lengkap Untuk Cadangan JSON Gelombang Dua",
        2023,
        "10.6190/backup.json.wave2",
        VerificationStatus::Verified,
    );
    base.publisher = "Penerbit Arsip Cadangan".to_string();
    let rb_id = insert_ref(&mut app, &base);
    app.db
        .set_reference_tags(
            &rb_id,
            &["TagBackupPertama".to_string(), "TagBackupKedua".to_string()],
        )
        .unwrap();
    app.db
        .add_to_collections(
            std::slice::from_ref(&rb_id),
            std::slice::from_ref(&col_child.id),
        )
        .unwrap();
    app.db
        .add_note(&Note {
            id: format!("note-bak-{}", sitasirs_core_model::generate_short_id()),
            reference_id: rb_id.clone(),
            page_number: Some(2),
            quoted_text: Some("Kutipan untuk dicadangkan".to_string()),
            content_md: "Catatan penting cadangan JSON harus dipulihkan utuh".to_string(),
            color: "#F5D76E".to_string(),
            created_at: now_iso8601(),
            updated_at: now_iso8601(),
        })
        .unwrap();
    let rel_pdf = "pdfs/backup_json_lampiran_utuh.pdf";
    write_test_pdf_and_attachment(&app.db, &ws.root, &rb_id, rel_pdf);

    let backup_file = ws.root.join("cadangan_pustaka_wave2.json");
    app.db.write_backup_to_file(&backup_file).unwrap();
    assert!(backup_file.is_file());
    let json_text = std::fs::read_to_string(&backup_file).unwrap();
    assert!(json_text.trim_start().starts_with('{'));
    assert!(json_text.contains("Referensi Lengkap Untuk Cadangan JSON Gelombang Dua"));

    // Ubah/hancurkan isi pustaka aktif agar pemulihan benar-benar terbukti mengembalikan data yang hilang.
    app.db.delete_reference_permanently(&rb_id).unwrap();
    app.db.delete_collection(&col_child.id).unwrap();
    app.db.delete_collection(&col_parent.id).unwrap();
    assert!(app.db.list_references(ListScope::All).unwrap().is_empty());
    assert!(app.db.list_collections().unwrap().is_empty());
    app.refresh_library_view();
    h.idle_frames(&mut app, 2);

    // Mode 1: replace_existing = true -> isi lama digantikan persis oleh snapshot JSON.
    app.db.import_backup_json(&json_text, true).unwrap();
    let restored = app
        .db
        .get_reference(&rb_id)
        .unwrap()
        .expect("id asli dipulihkan");
    assert_eq!(
        restored.title,
        "Referensi Lengkap Untuk Cadangan JSON Gelombang Dua"
    );
    assert_eq!(restored.publisher, "Penerbit Arsip Cadangan");
    assert!(restored.tags.iter().any(|t| t == "TagBackupPertama"));
    assert!(restored.tags.iter().any(|t| t == "TagBackupKedua"));

    let cols = app.db.list_collections().unwrap();
    assert_eq!(cols.len(), 2);
    let child_restored = cols
        .iter()
        .find(|c| c.id == col_child.id)
        .expect("anak kembali");
    assert_eq!(child_restored.parent_id, Some(col_parent.id.clone()));
    assert!(
        app.db
            .reference_collection_ids(&rb_id)
            .unwrap()
            .contains(&col_child.id)
    );
    assert_eq!(app.db.notes_for(&rb_id).unwrap().len(), 1);
    assert_eq!(
        app.db.notes_for(&rb_id).unwrap()[0].content_md,
        "Catatan penting cadangan JSON harus dipulihkan utuh"
    );
    assert!(
        app.db
            .attachments_for(&rb_id)
            .unwrap()
            .iter()
            .any(|a| a.relative_path == rel_pdf)
    );

    app.refresh_sidebar();
    app.navigate_to(NavSelection::All);
    app.select_reference(Some(rb_id.clone()));
    app.show_right_panel = true;
    app.right_tab = RightTab::Notes;
    h.idle_frames(&mut app, 3);
    assert!(app.visible_refs.iter().any(|r| r.id == rb_id));
    assert_eq!(app.notes_cache.len(), 1);

    // Mode 2: replace_existing = false -> menambah salinan baru tanpa menimpa baris yang sudah ada.
    app.db.import_backup_json(&json_text, false).unwrap();
    let all_now = app.db.list_references(ListScope::All).unwrap();
    assert_eq!(
        all_now.len(),
        2,
        "mode gabung menambah satu baris baru tanpa menimpa"
    );
    assert!(all_now.iter().any(|r| r.id == rb_id));
    assert!(
        all_now
            .iter()
            .any(|r| r.id != rb_id && r.title == restored.title)
    );

    app.refresh_library_view();
    h.idle_frames(&mut app, 3);
    assert_eq!(app.visible_refs.len(), 2);
}

#[test]
fn tools_audit_buttons_generate_and_save_docx_report_on_disk() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("w3-tools-audit-buttons");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;
    app.manual_add_open = false;

    let src_docx = ws.root.join("w3_audit_input.docx");
    std::fs::write(
        &src_docx,
        include_bytes!("../../../../tests/fixtures/zotero_sample.docx"),
    )
    .expect("tulis fixture .docx audit ke folder uji");

    // Setup state input path & sub-tab (tombol "Browse..." memakai `rfd` jadi tidak diklik);
    // tombol aksi Audit dan Simpan Laporan berikutnya diklik sungguhan lewat event pointer.
    app.tools.open = true;
    app.tools.tab = ToolsTab::AuditDocx;
    app.tools.audit_path = src_docx.display().to_string();
    app.tools.rw_csv_path.clear();
    app.tools.audit_report = None;

    h.click_label_until(&mut app, "Jalankan Audit .docx", |a| {
        a.tools.audit_report.is_some()
    });
    let rep = app
        .tools
        .audit_report
        .as_ref()
        .expect("audit_report terisi setelah tombol Jalankan Audit diklik");
    assert_eq!(
        rep.total_citations_found, 2,
        "fixture zotero_sample memiliki 2 field sitasi ZOTERO_ITEM (1 ZOTERO_BIBL tidak dihitung)"
    );
    assert_eq!(rep.document_name, "w3_audit_input.docx");
    assert!(
        app.status_message
            .contains("Audit selesai: 'w3_audit_input.docx'")
            && app.status_message.contains("field sitasi ditemukan: 2"),
        "status_message hasil tombol Audit harus sesuai: {}",
        app.status_message
    );

    let report_dest = app.layout.exports_dir().join("Laporan_Audit_SitasiRS.docx");
    assert!(
        !report_dest.exists(),
        "laporan .docx belum ada sebelum tombol Simpan Laporan diklik"
    );
    h.click_label_until(&mut app, "Simpan Laporan (.docx)", |a| {
        a.tools.audit_report.is_some() && report_dest.is_file()
    });

    assert!(report_dest.is_file());
    assert!(std::fs::metadata(&report_dest).unwrap().len() > 0);
    assert!(
        app.status_message
            .contains("Laporan audit .docx ditulis ke"),
        "status_message setelah Simpan Laporan: {}",
        app.status_message
    );

    let saved_insp = inspect_docx(&report_dest).expect("baca ulang berkas laporan .docx dari disk");
    let plain = saved_insp.plain_text();
    assert!(
        plain.contains("Laporan Audit Kesehatan Sitasi: w3_audit_input.docx"),
        "paragraf judul laporan harus tertulis di .docx hasil tombol, isi={plain}"
    );
    assert!(
        plain.contains("Jumlah field sitasi yang terdeteksi: 2"),
        "jumlah sitasi hasil Audit harus tersalin ke .docx laporan, isi={plain}"
    );
}

#[test]
fn tools_clean_copy_button_writes_unlinked_docx_keeping_result_text() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("w3-tools-clean-copy");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    let src_docx = ws.root.join("w3_clean_source.docx");
    std::fs::write(
        &src_docx,
        include_bytes!("../../../../tests/fixtures/zotero_sample.docx"),
    )
    .expect("tulis fixture .docx sumber Clean Copy");
    let src_bytes_before = std::fs::read(&src_docx).unwrap();
    let out_docx = ws.root.join("w3_clean_copy_result.docx");

    // Setup field path di state `app` agar tidak menyentuh tombol `rfd` ("Browse..." / "Simpan ke...");
    // tombol "Buat Clean Copy (.docx)" yang dipicu via klik pointer di `ui_contents`.
    app.tools.open = true;
    app.tools.tab = ToolsTab::CleanCopy;
    app.tools.clean_input = src_docx.display().to_string();
    app.tools.clean_output = out_docx.display().to_string();
    app.tools.clean_status.clear();

    h.click_label_until(&mut app, "Buat Clean Copy (.docx)", |a| {
        a.tools.clean_status.contains("Clean Copy berhasil dibuat") && out_docx.is_file()
    });

    assert!(
        app.tools
            .clean_status
            .contains("Clean Copy berhasil dibuat")
    );
    assert!(
        app.tools.clean_status.contains("3 field ADDIN di-unlink"),
        "ketiga field ADDIN fixture harus di-unlink: {}",
        app.tools.clean_status
    );
    assert!(out_docx.is_file());
    assert!(std::fs::metadata(&out_docx).unwrap().len() > 0);
    assert_eq!(
        std::fs::read(&src_docx).unwrap(),
        src_bytes_before,
        "file .docx sumber tidak boleh diubah oleh Clean Copy"
    );

    let clean_insp = inspect_docx(&out_docx).expect("hasil Clean Copy harus .docx valid");
    assert!(
        clean_insp.is_clean(),
        "hasil Clean Copy tidak boleh menyisakan field ADDIN"
    );
    assert!(
        clean_insp.fields.is_empty(),
        "field complex ADDIN sudah di-unlink seluruhnya"
    );
    let clean_text = clean_insp.plain_text();
    assert!(
        clean_text.contains("Dokumen contoh untuk uji pengenalan field Zotero"),
        "teks paragraf biasa dokumen tetap ada: {clean_text}"
    );
    assert!(
        clean_text.contains("(Pratama, 2019)"),
        "teks hasil sitasi harus tetap tampil sebagai teks biasa setelah di-unlink: {clean_text}"
    );
}

#[test]
fn tools_traveling_library_button_imports_mendeley_fixture_to_sqlite() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("w3-tools-traveling-mendeley");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    let src_docx = ws.root.join("w3_mendeley_travel.docx");
    std::fs::write(
        &src_docx,
        include_bytes!("../../../../tests/fixtures/mendeley_sample.docx"),
    )
    .expect("tulis fixture Mendeley .docx");

    let seed_id = insert_ref(
        &mut app,
        &make_ref(
            "Penanda Lokal Awal Sebelum Impor Traveling W3",
            2021,
            "10.9999/w3.seed.local.1",
            VerificationStatus::Verified,
        ),
    );
    app.refresh_library_view();
    let before_count = app.db.list_references(ListScope::All).unwrap().len();

    // Setup sub-tab & path input (menghindari tombol `rfd`); tombol Impor .docx diklik via pointer.
    app.tools.open = true;
    app.tools.tab = ToolsTab::TravelingLibrary;
    app.tools.travel_input = src_docx.display().to_string();
    app.tools.travel_status.clear();

    h.click_label_until(&mut app, "Impor .docx (Traveling Library)", |a| {
        !a.tools.travel_status.is_empty()
    });

    assert!(
        app.tools.travel_status.contains("berhasil dibaca")
            && app.tools.travel_status.contains("referensi baru: 1"),
        "status Traveling Library dari tombol harus menyatakan 1 referensi baru: {}",
        app.tools.travel_status
    );
    assert_eq!(app.status_message, app.tools.travel_status);

    let all_refs = app.db.list_references(ListScope::All).unwrap();
    assert_eq!(
        all_refs.len(),
        before_count + 1,
        "jumlah baris di SQLite bertambah tepat 1 dari impor tombol UI"
    );
    let imported = all_refs
        .iter()
        .find(|r| {
            r.title
                .contains("Faktor Risiko Kejadian Infeksi Nosokomial")
        })
        .expect("referensi dari itemData Mendeley tertanam harus tersimpan di SQLite");
    assert_eq!(
        imported.title,
        "Faktor Risiko Kejadian Infeksi Nosokomial di Rumah Sakit Umum Aceh"
    );
    assert!(
        !imported.authors.is_empty(),
        "metadata penulis dari itemData tertanam ikut diimpor"
    );
    let from_db = app
        .db
        .get_reference(&imported.id)
        .unwrap()
        .expect("referensi impor dapat dibaca ulang via get_reference");
    assert_eq!(from_db.title, imported.title);
    assert!(
        app.db.get_reference(&seed_id).unwrap().is_some(),
        "referensi lokal awal tetap ada"
    );
}

#[test]
fn tools_retraction_local_csv_buttons_persist_status_to_sqlite() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("w3-tools-retraction-csv");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    let retr_id = insert_ref(
        &mut app,
        &make_ref(
            "Artikel Retraksi Uji Tombol CSV Lokal W3",
            2019,
            "10.5555/w3.retraksi.alpha",
            VerificationStatus::NeedsReview,
        ),
    );
    let eoc_id = insert_ref(
        &mut app,
        &make_ref(
            "Artikel Expression of Concern Uji Tombol W3",
            2020,
            "10.5555/w3.eoc.beta",
            VerificationStatus::NeedsReview,
        ),
    );
    let clean_id = insert_ref(
        &mut app,
        &make_ref(
            "Artikel Kontrol Tanpa Retraksi W3",
            2022,
            "10.5555/w3.kontrol.bersih",
            VerificationStatus::Verified,
        ),
    );
    app.refresh_library_view();

    // Taruh CSV sintetis (tanpa koma di dalam nilai kolom) di folder `retraction_watch/` aplikasi
    // sehingga UI merender tombol "Gunakan CSV lokal: <nama>" miliknya.
    let csv_file_name = "w3_rw_snapshot_lokal.csv";
    let rw_dir = app.layout.retraction_watch_dir();
    std::fs::create_dir_all(&rw_dir).unwrap();
    let csv_path = rw_dir.join(csv_file_name);
    let csv_body = concat!(
        "OriginalPaperDOI,RetractionNature,Reason\n",
        "10.5555/w3.retraksi.alpha,Retraction,Pelanggaran etika riset duplikasi\n",
        "10.5555/w3.eoc.beta,Expression of Concern,Investigasi integritas data berjalan\n",
    );
    std::fs::write(&csv_path, csv_body).expect("tulis CSV Retraction Watch lokal");

    // Path CSV sengaja dikosongkan di awal: tombol 'Gunakan CSV lokal: ...' yang harus mengisinya.
    app.tools.open = true;
    app.tools.tab = ToolsTab::Retractions;
    app.tools.rw_csv_path.clear();
    app.tools.rw_status.clear();
    h.idle_frames(&mut app, 2);

    let csv_button_label = format!("Gunakan CSV lokal: {csv_file_name}");
    h.click_label_until(&mut app, &csv_button_label, |a| {
        Path::new(&a.tools.rw_csv_path) == csv_path.as_path()
    });
    assert_eq!(app.tools.rw_csv_path, csv_path.display().to_string());

    h.click_label_until(&mut app, "Jalankan Cek Retraksi", |a| {
        !a.tools.rw_status.is_empty()
    });
    assert!(
        app.tools.rw_status.contains("Index CSV memuat 2 DOI unik")
            && !app.tools.rw_status.contains("Gagal"),
        "pesan hasil tombol Cek Retraksi: {}",
        app.tools.rw_status
    );

    let s_retr = app.db.get_reference(&retr_id).unwrap().unwrap();
    assert_eq!(s_retr.retraction_status, RetractionStatus::Retracted);
    assert!(
        s_retr.retraction_note.contains("Retraction Watch")
            && s_retr
                .retraction_note
                .contains("Pelanggaran etika riset duplikasi"),
        "catatan alasan retraksi tersimpan di kolom SQLite retraction_note: {}",
        s_retr.retraction_note
    );

    let s_eoc = app.db.get_reference(&eoc_id).unwrap().unwrap();
    assert_eq!(
        s_eoc.retraction_status,
        RetractionStatus::ExpressionOfConcern
    );

    let s_clean = app.db.get_reference(&clean_id).unwrap().unwrap();
    assert_eq!(s_clean.retraction_status, RetractionStatus::None);
    assert!(s_clean.retraction_note.is_empty());
}

/// Audit A-P5-06: satu uji integrasi **antarcrate** penuh tanpa jendela OS.
///
/// Jalur yang dibuktikan: `formats` (parse BibTeX) → `storage` (simpan & baca dari SQLite
/// nyata) → `csl-engine` (sitasi + daftar pustaka APA) → `word-protocol` (paket `.docx`
/// yang dapat dibaca ulang). Sebelumnya setiap crate diuji terpisah sehingga regresi pada
/// sambungan antarcrate tidak tertangkap.
#[test]
fn rantai_penuh_bibtex_storage_csl_docx() {
    let _guard = lock_ui();
    let dir = std::env::temp_dir().join(format!(
        "sitasirs-e2e-{}",
        sitasirs_core_model::generate_short_id()
    ));
    std::fs::create_dir_all(&dir).expect("temp dir e2e");

    let bib = "@article{aceh2024, author={Masroni, Sari}, \
               title={Praktik Sosial Masyarakat Aceh}, journal={Jurnal Sosiologi}, \
               year={2024}, volume={12}, pages={1--10}, doi={10.1234/aceh.2024}}";
    let (format, mut refs) = sitasirs_formats::parse_auto(bib).expect("parse BibTeX");
    assert_eq!(format, ReferenceFormat::Bibtex);
    assert_eq!(refs.len(), 1, "satu entri BibTeX harus terbaca");

    let mut db = sitasirs_storage::LibraryDb::open(&dir).expect("buka DB");
    for r in refs.iter_mut() {
        db.save_reference(r).expect("simpan referensi");
    }
    let tersimpan = db.list_references(ListScope::All).expect("baca pustaka");
    assert_eq!(tersimpan.len(), 1);
    assert_eq!(
        db.search("Praktik", 10).expect("cari FTS").len(),
        1,
        "FTS harus mengindeks hasil impor"
    );

    let engine = sitasirs_csl_engine::CslEngine::load("apa", None, "id-ID").expect("muat APA");
    assert!(
        engine.format_single_in_text(&tersimpan[0]).is_ok(),
        "sitasi dalam teks harus dapat dirender"
    );
    assert!(
        engine.format_bibliography(&tersimpan).is_ok(),
        "daftar pustaka harus dapat dirender"
    );

    let spans = vec![sitasirs_csl_engine::RichSpan::plain("(Masroni, 2024)")];
    let bytes = sitasirs_word_protocol::write_clean_docx(&[], &[spans]).expect("susun .docx");
    let diperiksa =
        sitasirs_word_protocol::inspect_docx_bytes(&bytes, "e2e.docx").expect("periksa .docx");
    assert!(
        diperiksa.fields.is_empty(),
        "paket bersih tidak boleh memuat field CSL"
    );

    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}
