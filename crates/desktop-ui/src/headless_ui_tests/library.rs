//! Operasi pustaka: merger, sampah, koleksi, tag/status, pengaturan, dan panel detail.

use super::*;

#[test]
fn merger_merge_all_button_enriches_trashes_source_and_undo_redo_roundtrip() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("wave2-merger-merge");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    // Hanya ada SATU pasangan duplikat di DB agar `merger_sugs` deterministik berisi 1 elemen.
    let r_a = insert_ref(
        &mut app,
        &make_ref(
            "Studi Duplikat Kualitas Air Muara Pesisir Headless Gelombang Dua",
            2024,
            "10.6155/merge.headless.wave2.1",
            VerificationStatus::NeedsReview,
        ),
    );
    let r_b = insert_ref(
        &mut app,
        &make_ref(
            "Studi Duplikat Kualitas Air Muara Pesisir Headless Gelombang Dua",
            2024,
            "10.6155/merge.headless.wave2.1",
            VerificationStatus::Verified,
        ),
    );
    assert_ne!(r_a, r_b);

    app.refresh_library_view();
    app.load_duplicates_into_merger();
    assert!(app.merger_open, "Smart Duplicate Merger terbuka");
    assert_eq!(
        app.merger_sugs.len(),
        1,
        "tepat satu pasangan duplikat terdeteksi"
    );
    let keep_id = app.merger_sugs[0].keep_id.clone();
    let merge_id = app.merger_sugs[0].merge_id.clone();
    assert_ne!(keep_id, merge_id);

    // Siapkan field yang akan diperkaya, tag union, catatan, lampiran, dan koleksi pada item Merge.
    let mut kref = app.db.get_reference(&keep_id).unwrap().expect("keep ada");
    kref.publisher.clear();
    app.db.save_reference(&mut kref).unwrap();

    let mut mref = app.db.get_reference(&merge_id).unwrap().expect("merge ada");
    mref.publisher = "Penerbit Nusantara Gelombang Dua".to_string();
    mref.isbn = "9786027788990".to_string();
    app.db.save_reference(&mut mref).unwrap();

    app.db
        .set_reference_tags(&keep_id, &["TagAwalKeepWaveDua".to_string()])
        .unwrap();
    app.db
        .set_reference_tags(&merge_id, &["TagBaruMergeWaveDua".to_string()])
        .unwrap();

    let col = app
        .db
        .create_collection("Koleksi Asal Merge Wave Dua", None)
        .expect("buat koleksi asal merge");
    app.db
        .add_to_collections(
            std::slice::from_ref(&merge_id),
            std::slice::from_ref(&col.id),
        )
        .unwrap();

    let note_id = format!("note-merge-{}", sitasirs_core_model::generate_short_id());
    app.db
        .add_note(&Note {
            id: note_id.clone(),
            reference_id: merge_id.clone(),
            page_number: Some(3),
            quoted_text: Some("Kutipan dari item merge".to_string()),
            content_md: "Catatan unik milik item merge untuk dipindahkan".to_string(),
            color: "#F5D76E".to_string(),
            created_at: now_iso8601(),
            updated_at: now_iso8601(),
        })
        .unwrap();

    let rel_pdf = "pdfs/merge_lampiran_pindah_wave2.pdf";
    let att = write_test_pdf_and_attachment(&app.db, &ws.root, &merge_id, rel_pdf);
    let pdf_disk = ws.root.join(rel_pdf);
    assert!(pdf_disk.is_file(), "PDF awal ada di disk sebelum merge");

    assert!(app.db.notes_for(&keep_id).unwrap().is_empty());
    assert!(app.db.attachments_for(&keep_id).unwrap().is_empty());
    assert!(
        !app.db
            .reference_collection_ids(&keep_id)
            .unwrap()
            .contains(&col.id)
    );

    // KLIK TOMBOL UI NYATA: "Gabungkan Semua Pasangan" pada jendela merger di `ui_contents`.
    app.merger_open = true;
    app.tools.open = false;
    h.click_label_until(&mut app, "Gabungkan Semua Pasangan", |a| {
        a.merger_sugs.is_empty()
    });
    h.idle_frames(&mut app, 2);

    // Verifikasi di SQLite nyata pasca-merge.
    let kept = app
        .db
        .get_reference(&keep_id)
        .unwrap()
        .expect("keep tetap ada");
    assert!(!kept.is_trashed, "item keep tidak ikut masuk Sampah");
    assert_eq!(kept.publisher, "Penerbit Nusantara Gelombang Dua");
    assert_eq!(kept.isbn, "9786027788990");
    assert_eq!(kept.verification_status, VerificationStatus::Verified);
    assert!(kept.tags.iter().any(|t| t == "TagAwalKeepWaveDua"));
    assert!(kept.tags.iter().any(|t| t == "TagBaruMergeWaveDua"));

    let keep_notes = app.db.notes_for(&keep_id).unwrap();
    assert_eq!(keep_notes.len(), 1);
    assert_eq!(keep_notes[0].id, note_id);
    assert!(
        app.db.notes_for(&merge_id).unwrap().is_empty(),
        "catatan item merge sudah dipindah dari merge_id"
    );
    assert!(
        app.db
            .attachments_for(&keep_id)
            .unwrap()
            .iter()
            .any(|a| a.id == att.id && a.reference_id == keep_id),
        "lampiran item merge pindah menempel ke keep_id di tabel attachments"
    );
    assert!(app.db.attachments_for(&merge_id).unwrap().is_empty());
    assert!(
        app.db
            .reference_collection_ids(&keep_id)
            .unwrap()
            .contains(&col.id)
    );

    let merged_row = app
        .db
        .get_reference(&merge_id)
        .unwrap()
        .expect("merge masih di DB");
    assert!(
        merged_row.is_trashed,
        "item merge hanya dipindah ke Trash (non-destruktif), bukan dihapus"
    );
    assert!(
        app.db
            .list_references(ListScope::Trash)
            .unwrap()
            .iter()
            .any(|r| r.id == merge_id)
    );
    assert!(
        pdf_disk.is_file(),
        "file PDF fisik tidak dihapus oleh merge"
    );

    // Undo mengembalikan snapshot awal lengkap: relasi catatan, lampiran, koleksi, tag, is_trashed.
    app.undo_action();
    h.idle_frames(&mut app, 2);
    assert!(
        app.db.notes_for(&keep_id).unwrap().is_empty()
            && app
                .db
                .notes_for(&merge_id)
                .unwrap()
                .iter()
                .any(|n| n.id == note_id),
        "Undo mengembalikan catatan ke reference_id semula"
    );
    assert!(
        app.db.attachments_for(&keep_id).unwrap().is_empty()
            && app
                .db
                .attachments_for(&merge_id)
                .unwrap()
                .iter()
                .any(|a| a.id == att.id),
        "Undo mengembalikan attachment ke reference_id semula"
    );
    assert!(
        !app.db
            .reference_collection_ids(&keep_id)
            .unwrap()
            .contains(&col.id)
    );
    assert!(
        app.db
            .reference_collection_ids(&merge_id)
            .unwrap()
            .contains(&col.id)
    );
    let keep_undo = app.db.get_reference(&keep_id).unwrap().unwrap();
    assert!(keep_undo.tags.iter().any(|t| t == "TagAwalKeepWaveDua"));
    assert!(!keep_undo.tags.iter().any(|t| t == "TagBaruMergeWaveDua"));
    assert!(keep_undo.publisher.is_empty());
    let merge_undo = app.db.get_reference(&merge_id).unwrap().unwrap();
    assert!(
        !merge_undo.is_trashed,
        "Undo mengeluarkan item merge dari Trash"
    );
    assert!(app.db.list_references(ListScope::Trash).unwrap().is_empty());

    // Redo menerapkan kembali penggabungan persis ke keadaan setelah merge.
    app.redo_action();
    h.idle_frames(&mut app, 2);
    assert!(
        app.db
            .notes_for(&keep_id)
            .unwrap()
            .iter()
            .any(|n| n.id == note_id)
    );
    assert!(
        app.db
            .attachments_for(&keep_id)
            .unwrap()
            .iter()
            .any(|a| a.id == att.id)
    );
    assert!(
        app.db
            .reference_collection_ids(&keep_id)
            .unwrap()
            .contains(&col.id)
    );
    let keep_redo = app.db.get_reference(&keep_id).unwrap().unwrap();
    assert!(keep_redo.tags.iter().any(|t| t == "TagBaruMergeWaveDua"));
    assert_eq!(keep_redo.publisher, "Penerbit Nusantara Gelombang Dua");
    assert!(
        app.db.get_reference(&merge_id).unwrap().unwrap().is_trashed,
        "Redo memasukkan kembali item merge ke Trash"
    );
    assert!(pdf_disk.is_file(), "file PDF tetap aman setelah Undo/Redo");
}

#[test]
fn trash_restore_and_confirm_dialog_buttons_manage_rows_and_pdf_disk_safely() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("wave2-trash-confirm");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    let r_keep = insert_ref(
        &mut app,
        &make_ref(
            "Referensi Pemegang Bersama PDF Utama",
            2021,
            "10.6161/keep.shared.wave2",
            VerificationStatus::Verified,
        ),
    );
    let r_shared_trash = insert_ref(
        &mut app,
        &make_ref(
            "Referensi Duplikat Berkas PDF Bersama",
            2021,
            "10.6161/trash.shared.wave2",
            VerificationStatus::Unresolved,
        ),
    );
    let r_orphan_trash = insert_ref(
        &mut app,
        &make_ref(
            "Referensi Pemilik Tunggal PDF Yatim",
            2022,
            "10.6162/trash.orphan.wave2",
            VerificationStatus::Unresolved,
        ),
    );
    let r_direct_perm = insert_ref(
        &mut app,
        &make_ref(
            "Referensi Dihapus Permanen Tanpa Trash",
            2023,
            "10.6163/perm.direct.wave2",
            VerificationStatus::NeedsReview,
        ),
    );

    let rel_shared = "pdfs/wave2_shared_holder.pdf";
    write_test_pdf_and_attachment(&app.db, &ws.root, &r_keep, rel_shared);
    write_test_pdf_and_attachment(&app.db, &ws.root, &r_shared_trash, rel_shared);
    let rel_orphan = "pdfs/wave2_trash_orphan_only.pdf";
    write_test_pdf_and_attachment(&app.db, &ws.root, &r_orphan_trash, rel_orphan);
    let shared_disk = ws.root.join(rel_shared);
    let orphan_disk = ws.root.join(rel_orphan);
    assert!(shared_disk.is_file() && orphan_disk.is_file());

    // Method aksi aplikasi `move_ids_to_trash` / `restore_ids_from_trash` diuji di SQLite & Undo-nya
    // (pemulihan UI context-menu berada di menu klik kanan; tombol modal diuji lewat klik pointer di bawah).
    app.move_ids_to_trash(std::slice::from_ref(&r_shared_trash));
    assert!(
        app.db
            .get_reference(&r_shared_trash)
            .unwrap()
            .unwrap()
            .is_trashed
    );
    assert_eq!(app.db.list_references(ListScope::Trash).unwrap().len(), 1);

    app.undo_action();
    assert!(
        !app.db
            .get_reference(&r_shared_trash)
            .unwrap()
            .unwrap()
            .is_trashed
    );
    assert!(app.db.list_references(ListScope::Trash).unwrap().is_empty());

    app.move_ids_to_trash(&[r_shared_trash.clone(), r_orphan_trash.clone()]);
    assert_eq!(app.db.list_references(ListScope::Trash).unwrap().len(), 2);

    app.restore_ids_from_trash(std::slice::from_ref(&r_shared_trash));
    assert!(
        !app.db
            .get_reference(&r_shared_trash)
            .unwrap()
            .unwrap()
            .is_trashed,
        "restore_ids_from_trash mengembalikan referensi ke pustaka aktif"
    );
    assert_eq!(app.db.list_references(ListScope::Trash).unwrap().len(), 1);

    app.move_ids_to_trash(std::slice::from_ref(&r_shared_trash));
    assert_eq!(app.db.list_references(ListScope::Trash).unwrap().len(), 2);

    // KLIK TOMBOL UI NYATA #1: "Kosongkan Sampah Permanen" di dialog konfirmasi Sampah.
    app.empty_trash_confirm_open = true;
    h.click_label_until(&mut app, "Kosongkan Sampah Permanen", |a| {
        !a.empty_trash_confirm_open
    });

    assert!(app.db.get_reference(&r_shared_trash).unwrap().is_none());
    assert!(app.db.get_reference(&r_orphan_trash).unwrap().is_none());
    assert!(app.db.list_references(ListScope::Trash).unwrap().is_empty());
    assert!(app.db.attachments_for(&r_orphan_trash).unwrap().is_empty());
    assert_eq!(
        app.db.list_references(ListScope::All).unwrap().len(),
        2,
        "hanya 2 referensi di Trash yang terhapus dari DB"
    );
    assert!(
        !orphan_disk.is_file(),
        "file PDF yatim yang tidak lagi dirujuk attachment lain terhapus dari disk"
    );
    assert!(
        shared_disk.is_file(),
        "file PDF bersama TIDAK dihapus karena masih dirujuk attachment milik referensi aktif"
    );

    // KLIK TOMBOL UI NYATA #2: "Hapus Permanen" pada konfirmasi hapus langsung item aktif.
    app.confirm_perm_delete_ids = vec![r_direct_perm.clone()];
    h.click_label_until(&mut app, "Hapus Permanen", |a| {
        a.confirm_perm_delete_ids.is_empty()
    });

    assert!(app.db.get_reference(&r_direct_perm).unwrap().is_none());
    assert!(
        app.db.list_references(ListScope::Trash).unwrap().is_empty(),
        "hapus permanen langsung tidak mengirim baris ke Trash"
    );
    let remaining = app.db.list_references(ListScope::All).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, r_keep);
    assert!(shared_disk.is_file());

    app.nav = NavSelection::All;
    app.refresh_library_view();
    h.idle_frames(&mut app, 3);
    assert_eq!(app.visible_refs.len(), 1);
}

#[test]
fn collection_dialog_buttons_create_rename_delete_reparent_and_keep_items() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("wave2-collections");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    // KLIK TOMBOL UI #1: "Buat Koleksi" untuk koleksi induk.
    app.open_new_collection_dialog(None);
    app.new_collection_name = "Induk Koleksi Wave Dua".to_string();
    h.click_label_until(&mut app, "Buat Koleksi", |a| !a.new_collection_dialog_open);

    let parent_id = app
        .db
        .list_collections()
        .unwrap()
        .into_iter()
        .find(|c| c.name == "Induk Koleksi Wave Dua")
        .expect("koleksi induk dibuat di SQLite")
        .id;
    assert_eq!(app.nav, NavSelection::Collection(parent_id.clone()));

    // KLIK TOMBOL UI #2: "Buat Koleksi" sebagai subkoleksi di dalam induk.
    app.open_new_collection_dialog(Some(parent_id.clone()));
    app.new_collection_name = "Anak Subkoleksi Wave Dua".to_string();
    h.click_label_until(&mut app, "Buat Koleksi", |a| !a.new_collection_dialog_open);
    let child = app
        .db
        .list_collections()
        .unwrap()
        .into_iter()
        .find(|c| c.name == "Anak Subkoleksi Wave Dua")
        .expect("subkoleksi dibuat di SQLite");
    assert_eq!(child.parent_id, Some(parent_id.clone()));
    let child_id = child.id.clone();

    // KLIK TOMBOL UI #3: "Buat Koleksi" untuk cucu (anak dari `child_id`).
    app.open_new_collection_dialog(Some(child_id.clone()));
    app.new_collection_name = "Cucu Subkoleksi Wave Dua".to_string();
    h.click_label_until(&mut app, "Buat Koleksi", |a| !a.new_collection_dialog_open);
    let grandchild_id = app
        .db
        .list_collections()
        .unwrap()
        .into_iter()
        .find(|c| c.name == "Cucu Subkoleksi Wave Dua")
        .expect("cucu dibuat di SQLite")
        .id;
    let before_empty_try_count = app.db.list_collections().unwrap().len();
    assert_eq!(before_empty_try_count, 3);

    // Guard nama kosong: tombol `can` pada UI memang disabled ketika nama kosong, sehingga fungsi guard
    // domain diverifikasi langsung untuk memastikan DB tidak ditambahi koleksi tanpa nama.
    app.open_new_collection_dialog(None);
    app.new_collection_name = "   ".to_string();
    h.idle_frames(&mut app, 2);
    app.create_new_collection();
    assert_eq!(app.status_message, "Nama koleksi tidak boleh kosong.");
    assert!(app.new_collection_dialog_open);
    assert_eq!(app.db.list_collections().unwrap().len(), 3);
    app.new_collection_dialog_open = false;

    // KLIK TOMBOL UI #4: "Simpan Nama" pada dialog rename.
    app.rename_collection_id = Some(child_id.clone());
    app.rename_collection_input = "Anak Koleksi Hasil Rename UI".to_string();
    app.rename_collection_open = true;
    h.click_label_until(&mut app, "Simpan Nama", |a| !a.rename_collection_open);
    let renamed = app
        .db
        .list_collections()
        .unwrap()
        .into_iter()
        .find(|c| c.id == child_id)
        .expect("koleksi hasil rename tetap ada dengan id sama");
    assert_eq!(renamed.name, "Anak Koleksi Hasil Rename UI");

    // Isi referensi ke induk dan satu di antaranya juga ke anak.
    let rid1 = insert_ref(
        &mut app,
        &make_ref(
            "Referensi Anggota Koleksi Satu",
            2020,
            "10.6171/collection.member.one",
            VerificationStatus::Unresolved,
        ),
    );
    let rid2 = insert_ref(
        &mut app,
        &make_ref(
            "Referensi Anggota Koleksi Dua",
            2020,
            "10.6172/collection.member.two",
            VerificationStatus::Unresolved,
        ),
    );
    app.db
        .add_to_collections(
            &[rid1.clone(), rid2.clone()],
            std::slice::from_ref(&parent_id),
        )
        .unwrap();
    app.db
        .add_to_collections(std::slice::from_ref(&rid1), std::slice::from_ref(&child_id))
        .unwrap();

    let in_child = app
        .db
        .list_references(ListScope::Collection {
            collection_id: child_id.clone(),
            include_subfolders: false,
        })
        .unwrap();
    assert_eq!(in_child.len(), 1);
    assert_eq!(in_child[0].id, rid1);

    app.navigate_to(NavSelection::Collection(child_id.clone()));
    h.idle_frames(&mut app, 3);
    assert_eq!(app.visible_refs.len(), 1);
    assert_eq!(app.visible_refs[0].id, rid1);

    // KLIK TOMBOL UI #5: "Ya, Hapus Koleksi Saja" — anak/cucu direparent, referensi tidak ikut dihapus.
    app.delete_collection_confirm = Some((child_id.clone(), renamed.name.clone()));
    h.click_label_until(&mut app, "Ya, Hapus Koleksi Saja", |a| {
        a.delete_collection_confirm.is_none()
    });

    let cols_after = app.db.list_collections().unwrap();
    assert_eq!(cols_after.len(), 2);
    assert!(!cols_after.iter().any(|c| c.id == child_id));
    let grand_after = cols_after
        .iter()
        .find(|c| c.id == grandchild_id)
        .expect("subkoleksi cucu tetap ada");
    assert_eq!(
        grand_after.parent_id,
        Some(parent_id.clone()),
        "subkoleksi cucu naik satu tingkat ke induk koleksi yang dihapus"
    );
    assert_eq!(app.db.list_references(ListScope::All).unwrap().len(), 2);
    assert!(app.db.get_reference(&rid1).unwrap().is_some());
    let rid1_cols = app.db.reference_collection_ids(&rid1).unwrap();
    assert!(!rid1_cols.contains(&child_id));
    assert!(rid1_cols.contains(&parent_id));
    assert!(
        app.db
            .reference_collection_ids(&rid2)
            .unwrap()
            .contains(&parent_id)
    );

    app.navigate_to(NavSelection::All);
    h.idle_frames(&mut app, 3);
    assert_eq!(app.visible_refs.len(), 2);
}

#[test]
fn reading_retraction_and_tag_actions_undo_redo_stack_restores_sqlite_in_order() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("wave2-status-undo");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    let id1 = insert_ref(
        &mut app,
        &make_ref(
            "Artikel Status Baca Dan Retraksi Uji",
            2023,
            "10.6181/status.reading.wave2",
            VerificationStatus::Unresolved,
        ),
    );
    let id2 = insert_ref(
        &mut app,
        &make_ref(
            "Artikel Tag Undo Lifo Tersendiri",
            2023,
            "10.6182/status.tags.wave2",
            VerificationStatus::Unresolved,
        ),
    );
    let init_reading = app.db.get_reference(&id1).unwrap().unwrap().reading_status;
    assert_ne!(init_reading, ReadingStatus::Read);

    app.refresh_library_view();
    app.select_reference(Some(id1.clone()));
    h.idle_frames(&mut app, 2);

    // Method aksi aplikasi `actions.rs` yang sama dengan yang dipanggil menu bar dipanggil langsung
    // (panggilan fungsi, bukan klik pointer pada item dropdown), lalu diverifikasi di tabel SQLite.
    app.set_items_reading_status(std::slice::from_ref(&id1), ReadingStatus::Read);
    assert_eq!(
        app.db.get_reference(&id1).unwrap().unwrap().reading_status,
        ReadingStatus::Read
    );

    app.set_items_retraction_status(
        std::slice::from_ref(&id1),
        RetractionStatus::Retracted,
        "Ditandai manual oleh pengguna uji headless gelombang 2",
    );
    assert_eq!(
        app.db
            .get_reference(&id1)
            .unwrap()
            .unwrap()
            .retraction_status,
        RetractionStatus::Retracted
    );

    app.db
        .set_reference_tags(&id2, &["TagUndoWaveDua".to_string()])
        .unwrap();
    assert!(
        app.db
            .list_by_tag("TagUndoWaveDua")
            .unwrap()
            .iter()
            .any(|r| r.id == id2)
    );
    h.idle_frames(&mut app, 2);

    // Tiga Undo berurutan membatalkan tag (terakhir), lalu retraksi, lalu status baca (pertama).
    app.undo_action();
    assert!(
        !app.db
            .list_by_tag("TagUndoWaveDua")
            .unwrap()
            .iter()
            .any(|r| r.id == id2),
        "Undo pertama membatalkan perubahan tag terakhir"
    );
    assert_eq!(
        app.db
            .get_reference(&id1)
            .unwrap()
            .unwrap()
            .retraction_status,
        RetractionStatus::Retracted
    );

    app.undo_action();
    assert_eq!(
        app.db
            .get_reference(&id1)
            .unwrap()
            .unwrap()
            .retraction_status,
        RetractionStatus::None
    );
    assert_eq!(
        app.db.get_reference(&id1).unwrap().unwrap().reading_status,
        ReadingStatus::Read
    );

    app.undo_action();
    assert_eq!(
        app.db.get_reference(&id1).unwrap().unwrap().reading_status,
        init_reading
    );

    // Tiga Redo berurutan mengembalikan status baca, lalu retraksi, lalu tag.
    app.redo_action();
    assert_eq!(
        app.db.get_reference(&id1).unwrap().unwrap().reading_status,
        ReadingStatus::Read
    );
    app.redo_action();
    assert_eq!(
        app.db
            .get_reference(&id1)
            .unwrap()
            .unwrap()
            .retraction_status,
        RetractionStatus::Retracted
    );
    app.redo_action();
    assert!(
        app.db
            .list_by_tag("TagUndoWaveDua")
            .unwrap()
            .iter()
            .any(|r| r.id == id2)
    );

    app.right_tab = RightTab::Details;
    h.idle_frames(&mut app, 3);
    assert_eq!(app.visible_refs.len(), 2);
}

#[test]
fn settings_theme_click_csl_ieee_preview_and_local_auto_sync_buttons_write_files() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("wave2-settings-autosync");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;
    assert_ne!(app.cfg.theme, Theme::Sepia);

    let rid = insert_ref(
        &mut app,
        &make_ref(
            "Judul Untuk Pratinjau IEEE Gelombang Dua",
            2024,
            "10.5123/ieee.preview.wave2",
            VerificationStatus::Verified,
        ),
    );

    // KLIK TOMBOL UI #1: pilih tema "Kertas Sepia" di draft settings, lalu #2 klik "Simpan Pengaturan".
    app.open_settings_modal();
    h.click_label_until(&mut app, "Kertas Sepia", |a| {
        a.settings_draft.theme == Theme::Sepia
    });
    assert_ne!(app.cfg.theme, Theme::Sepia, "draft belum disimpan ke cfg");
    assert!(app.settings_open);

    h.click_label_until(&mut app, "Simpan Pengaturan", |a| !a.settings_open);
    assert_eq!(app.cfg.theme, Theme::Sepia);
    assert!(!app.settings_open);
    let (disk_cfg, warn) = load_config(&ws.root);
    assert!(
        warn.is_none(),
        "config.toml dapat diparse ulang tanpa peringatan"
    );
    assert_eq!(disk_cfg.theme, Theme::Sepia);

    // Gaya sitasi CSL diubah lewat aksi domain `set_csl_style_id` dan diverifikasi persisten di config.toml
    // serta benar-benar dipakai ulang oleh `rebuild_preview_cache` di panel kanan saat `ui_contents`.
    app.set_csl_style_id("ieee");
    assert_eq!(app.cfg.csl_style_id, "ieee");
    assert!(app.preview_cache_key.is_empty());
    let (disk_csl, warn_csl) = load_config(&ws.root);
    assert!(warn_csl.is_none());
    assert_eq!(disk_csl.csl_style_id, "ieee");

    app.nav = NavSelection::All;
    app.refresh_library_view();
    app.select_reference(Some(rid));
    app.show_right_panel = true;
    app.right_tab = RightTab::Preview;
    app.preview_kind = PreviewKind::Bibliography;
    app.preview_cache_key.clear();
    h.idle_frames(&mut app, 3);
    assert!(app.preview_text.contains("Mukhlis"));
    assert!(
        app.preview_layout_note.contains("ieee"),
        "pratinjau daftar pustaka memakai gaya CSL ieee (note={})",
        app.preview_layout_note
    );
    app.preview_kind = PreviewKind::Citation;
    app.preview_cache_key.clear();
    h.idle_frames(&mut app, 2);
    assert!(!app.preview_text.trim().is_empty());

    // Auto-sync lokal (.bib & .yml ke folder `exports/`) diuji lewat klik checkbox & tombol di tab Ekspor.
    insert_ref(
        &mut app,
        &make_ref(
            "Bibliografi Sinkron Lokal Wave Dua",
            2024,
            "10.5124/autosync.lokal.wave2",
            VerificationStatus::Unresolved,
        ),
    );
    app.tools.open = true;
    app.tools.tab = ToolsTab::ExportLibrary;
    app.cfg.language = UiLanguage::Indonesian;
    app.cfg.auto_sync_bib = false;
    app.cfg.auto_sync_yml = false;

    // KLIK UI #3: checkbox Auto-sync BibTeX (.bib) ke exports/.
    h.click_label_until(&mut app, "Auto-sync BibTeX (.bib) ke exports/", |a| {
        a.cfg.auto_sync_bib
    });
    assert!(h.pump_until(&mut app, 20_000, |a| !a.sync_in_flight));

    // KLIK UI #4: checkbox Auto-sync Hayagriva (.yml) ke exports/.
    h.click_label_until(&mut app, "Auto-sync Hayagriva (.yml) ke exports/", |a| {
        a.cfg.auto_sync_yml
    });
    assert!(h.pump_until(&mut app, 20_000, |a| !a.sync_in_flight));

    let (cfg_flags, warn_flags) = load_config(&ws.root);
    assert!(warn_flags.is_none());
    assert!(cfg_flags.auto_sync_bib && cfg_flags.auto_sync_yml);

    // KLIK UI #5: tombol manual "Sinkronkan references.bib & references.yml Sekarang" (force_manual=true).
    app.tools.export_status.clear();
    h.click_label_until(
        &mut app,
        "Sinkronkan references.bib & references.yml Sekarang",
        |a| a.sync_in_flight || !a.tools.export_status.trim().is_empty(),
    );
    assert!(
        h.pump_until(&mut app, 20_000, |a| !a.sync_in_flight),
        "thread auto-sync manual menyelesaikan penulisan file lokal"
    );
    assert!(app.status_message.contains("Sinkron") || !app.tools.export_status.trim().is_empty());

    let bib_path = ws.root.join("exports").join("references.bib");
    let yml_path = ws.root.join("exports").join("references.yml");
    assert!(bib_path.is_file(), "exports/references.bib ditulis ke disk");
    assert!(yml_path.is_file(), "exports/references.yml ditulis ke disk");
    let bib_text = std::fs::read_to_string(&bib_path).unwrap();
    let yml_text = std::fs::read_to_string(&yml_path).unwrap();
    assert!(bib_text.contains('@') && bib_text.contains("Bibliografi Sinkron Lokal Wave Dua"));
    assert!(
        yml_text.contains("Bibliografi Sinkron Lokal Wave Dua"),
        "file Hayagriva YAML lokal memuat judul referensi di SQLite"
    );

    app.tools.open = false;
    h.idle_frames(&mut app, 2);
}

#[test]
fn right_notes_save_edit_and_delete_buttons_persist_to_sqlite() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("w3-right-notes-buttons");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    let rid = insert_ref(
        &mut app,
        &make_ref(
            "Referensi Pemilik Catatan Tombol Panel Kanan W3",
            2023,
            "10.4321/w3.catatan.panel.kanan",
            VerificationStatus::Verified,
        ),
    );
    app.refresh_library_view();
    app.select_reference(Some(rid.clone()));
    app.show_right_panel = true;
    app.manual_add_open = false;
    app.tools.open = false;
    app.right_tab = RightTab::Notes;
    h.idle_frames(&mut app, 3);
    assert!(app.db.notes_for(&rid).unwrap().is_empty());

    // Isi isian form catatan lewat field input state `app` (setup input, bukan memanggil save/add);
    // semua aksi simpan, mulai edit, simpan edit, dan hapus di bawah ini diklik lewat event pointer.
    app.note_page_input = 5;
    app.note_quote_input = "Kutipan pendek w3".to_string();
    app.note_text_input = "Catatan awal tombol w3".to_string();

    click_visible_right_label_until(&mut h, &mut app, "Simpan Catatan", |a| {
        a.notes_cache.len() == 1 && a.note_text_input.is_empty()
    });
    let notes_after_add = app.db.notes_for(&rid).unwrap();
    assert_eq!(
        notes_after_add.len(),
        1,
        "1 catatan tertulis ke tabel SQLite"
    );
    assert_eq!(notes_after_add[0].page_number, Some(5));
    assert_eq!(
        notes_after_add[0].quoted_text.as_deref(),
        Some("Kutipan pendek w3")
    );
    assert_eq!(notes_after_add[0].content_md, "Catatan awal tombol w3");
    let note_id = notes_after_add[0].id.clone();

    click_visible_right_label_until(&mut h, &mut app, "Edit", |a| a.note_edit_id.is_some());
    assert_eq!(app.note_edit_id.as_deref(), Some(note_id.as_str()));
    assert_eq!(app.note_text_input, "Catatan awal tombol w3");
    assert_eq!(app.note_page_input, 5);

    app.note_text_input = "Catatan revisi tombol w3".to_string();
    app.note_page_input = 8;
    click_visible_right_label_until(&mut h, &mut app, "Simpan Edit Catatan", |a| {
        a.note_edit_id.is_none()
    });
    let notes_after_edit = app.db.notes_for(&rid).unwrap();
    assert_eq!(
        notes_after_edit.len(),
        1,
        "simpan edit memperbarui baris lama di SQLite, bukan menambah baris baru"
    );
    assert_eq!(notes_after_edit[0].id, note_id);
    assert_eq!(notes_after_edit[0].content_md, "Catatan revisi tombol w3");
    assert_eq!(notes_after_edit[0].page_number, Some(8));

    click_visible_right_label_until(&mut h, &mut app, "Hapus", |a| a.notes_cache.is_empty());
    assert!(
        app.db.notes_for(&rid).unwrap().is_empty(),
        "tombol Hapus kartu catatan menghapus baris dari tabel notes SQLite"
    );
}

#[test]
fn details_sticky_save_and_discard_buttons_persist_or_revert_sqlite() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("w3-details-save-discard");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    let base = make_ref(
        "Judul Awal Metadata Artikel W3",
        2024,
        "10.4321/w3.metadata.details.save",
        VerificationStatus::Verified,
    );
    let rid = insert_ref(&mut app, &base);
    app.refresh_library_view();
    app.select_reference(Some(rid.clone()));
    app.show_right_panel = true;
    app.manual_add_open = false;
    app.tools.open = false;
    app.cfg.auto_rename_pdf = false;
    app.right_tab = RightTab::Details;
    h.idle_frames(&mut app, 3);
    assert_eq!(app.edit_form.title, base.title);

    // Modifikasi state formulir edit (`edit_form`), lalu tombol sticky di luar ScrollArea diklik:
    // 1) Batalkan Perubahan mengembalikan form ke metadata tersimpan tanpa mengubah SQLite.
    app.edit_form.title = "Draf Judul Yang Harus Dibatalkan W3".to_string();
    app.edit_form.year_text = "1999".to_string();
    h.click_label_until(&mut app, "Batalkan Perubahan", |a| {
        a.edit_form.title == "Judul Awal Metadata Artikel W3"
            && a.status_message == "Formulir dikembalikan ke metadata tersimpan."
    });
    let after_discard = app.db.get_reference(&rid).unwrap().unwrap();
    assert_eq!(after_discard.title, "Judul Awal Metadata Artikel W3");
    assert_eq!(after_discard.year, Some(2024));

    // 2) Simpan Perubahan menulis perubahan form ke SQLite. Field formulir diisi dengan pola valid
    //    yang sudah teruji (judul, penulis 1 per baris, tahun, tag) lalu tombolnya diklik pointer.
    app.edit_form.title = "Judul Tersimpan Tombol Details W3".to_string();
    app.edit_form.authors_text = "Zainuddin, Tengku\nHusna, Laila".to_string();
    app.edit_form.year_text = "2023".to_string();
    app.edit_form.tags_text = "kurasiw3".to_string();
    h.click_label_until(&mut app, "Simpan Perubahan", |a| {
        a.db.get_reference(&rid)
            .ok()
            .flatten()
            .is_some_and(|r| r.title == "Judul Tersimpan Tombol Details W3")
    });

    let stored = app.db.get_reference(&rid).unwrap().unwrap();
    assert_eq!(stored.title, "Judul Tersimpan Tombol Details W3");
    assert_eq!(stored.year, Some(2023));
    assert_eq!(stored.authors.len(), 2);
    assert!(
        app.db
            .list_by_tag("kurasiw3")
            .unwrap()
            .iter()
            .any(|r| r.id == rid),
        "tag hasil tombol Simpan Perubahan tersimpan di SQLite"
    );
}

#[test]
fn accept_all_green_promotes_only_needs_review_items_with_doi_and_title() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("accept-all-green");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let mut with_doi = Reference {
        title: "Analisis Kualitas Layanan Rumah Sakit".to_string(),
        doi: "10.1234/rs.2025.01".to_string(),
        verification_status: VerificationStatus::NeedsReview,
        ..Reference::default()
    };
    let mut without_doi = Reference {
        title: "Catatan Literatur Tanpa Pengenal".to_string(),
        doi: String::new(),
        verification_status: VerificationStatus::NeedsReview,
        ..Reference::default()
    };
    app.db.save_reference(&mut with_doi).expect("save with doi");
    app.db
        .save_reference(&mut without_doi)
        .expect("save without doi");
    app.refresh_library_view();

    app.accept_all_green_references();
    let _ = h.frame(&mut app, vec![]);

    let got_with = app.db.get_reference(&with_doi.id).unwrap().unwrap();
    let got_without = app.db.get_reference(&without_doi.id).unwrap().unwrap();
    assert_eq!(got_with.verification_status, VerificationStatus::Verified);
    assert_eq!(
        got_without.verification_status,
        VerificationStatus::NeedsReview,
        "entri tanpa DOI dilarang dipromosikan otomatis ke Verified"
    );
}
