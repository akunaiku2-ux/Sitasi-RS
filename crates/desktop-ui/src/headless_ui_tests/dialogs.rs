//! Dialog tambah/cepat, catatan panel kanan, Smart Folder, dan strip progres.

use super::*;

#[test]
fn manual_add_form_saves_to_db_and_auxiliary_dialogs_render() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("manual-dialogs");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let col = app.db.create_collection("Target Manual Add", None).unwrap();
    app.nav = NavSelection::Collection(col.id.clone());
    app.refresh_library_view();

    app.open_manual_add_window();
    assert!(app.manual_add_open);
    h.idle_frames(&mut app, 2);

    // Validasi form kosong ditolak dan jendela tetap terbuka.
    app.save_manual_form();
    assert!(app.manual_add_open);
    assert!(app.status_message.contains("Isi minimal Judul atau DOI"));

    app.manual_form.title = "Pencegahan Anemia Remaja Putri di Pesantren".to_string();
    app.manual_form.authors_text = "Salman, Fairuz\nNabila, Aisyah".to_string();
    app.manual_form.year_text = "2025".to_string();
    app.manual_form.doi = "10.5555/anemia.putri.2025".to_string();
    app.manual_form.tags_text = "anemia, remaja".to_string();
    app.manual_form.item_type = ItemType::ArticleJournal;
    app.save_manual_form();

    assert!(!app.manual_add_open, "form valid menutup Manual Add");
    let saved_list = app
        .db
        .list_references(ListScope::Collection {
            collection_id: col.id.clone(),
            include_subfolders: false,
        })
        .unwrap();
    let saved = saved_list
        .iter()
        .find(|r| r.doi == "10.5555/anemia.putri.2025")
        .expect("referensi manual tersimpan di koleksi aktif");
    assert_eq!(app.db.list_by_tag("anemia").unwrap().len(), 1);
    let saved_id = saved.id.clone();

    // Semua tipe item yang dapat dipilih di dropdown EditForm menghasilkan konversi valid.
    for it in PICKABLE_ITEM_TYPES {
        app.manual_form.item_type = *it;
        let built = app.manual_form.apply_to(saved);
        assert_eq!(built.item_type, *it);
    }

    // Semua dialog koleksi & konfirmasi dirender bergantian melalui `ui_contents`.
    app.new_collection_dialog_open = true;
    app.new_collection_name = "Koleksi Baru Dari Dialog".to_string();
    app.new_collection_parent = Some(col.id.clone());
    h.idle_frames(&mut app, 2);
    app.new_collection_dialog_open = false;

    app.rename_collection_open = true;
    app.rename_collection_id = Some(col.id.clone());
    app.rename_collection_input = "Target Manual Add Revisi".to_string();
    h.idle_frames(&mut app, 2);
    app.rename_collection_open = false;

    app.delete_collection_confirm = Some((col.id.clone(), "Target Manual Add Revisi".to_string()));
    h.idle_frames(&mut app, 2);
    app.delete_collection_confirm = None;

    app.quick_add_dialog_open = true;
    app.quick_add_input = "10.1234/contoh.quick".to_string();
    for lang in [UiLanguage::Indonesian, UiLanguage::English] {
        app.cfg.language = lang;
        h.idle_frames(&mut app, 2);
    }
    app.quick_add_dialog_open = false;
    app.cfg.language = UiLanguage::Indonesian;

    // Item dimasukkan ke Sampah lalu dialog konfirmasi hapus permanen digambar.
    app.db.trash_reference(&saved_id).unwrap();
    app.nav = NavSelection::Trash;
    app.refresh_library_view();
    h.idle_frames(&mut app, 1);
    app.confirm_perm_delete_ids = vec![saved_id.clone()];
    h.idle_frames(&mut app, 2);
    app.confirm_perm_delete_ids.clear();

    app.empty_trash_confirm_open = true;
    h.idle_frames(&mut app, 2);
    app.empty_trash_confirm_open = false;
    h.idle_frames(&mut app, 1);

    // Pintasan Escape menutup jendela Pintasan & Tentang (`handle_keyboard_shortcuts`).
    app.shortcuts_open = true;
    h.idle_frames(&mut app, 2);
    h.key(&mut app, Key::Escape, Modifiers::default());
    assert!(!app.shortcuts_open, "Escape menutup jendela Shortcuts");

    app.about_open = true;
    h.idle_frames(&mut app, 2);
    h.key(&mut app, Key::Escape, Modifiers::default());
    assert!(!app.about_open, "Escape menutup jendela About");

    // Pengaturan disimpan via `save_settings_draft` dan tertulis ke `<data_root>/config.toml`.
    app.settings_draft.language = UiLanguage::English;
    app.settings_draft.theme = Theme::Sepia;
    app.settings_draft.csl_style_id = "apa".to_string();
    app.settings_open = true;
    h.idle_frames(&mut app, 3);
    app.save_settings_draft();
    assert!(!app.settings_open);
    assert_eq!(app.cfg.language, UiLanguage::English);
    assert_eq!(app.cfg.theme, Theme::Sepia);
    h.idle_frames(&mut app, 2);

    let cfg_path = ws.root.join("config.toml");
    assert!(cfg_path.is_file(), "config.toml dibuat di data_root");
    let cfg_text = std::fs::read_to_string(&cfg_path).unwrap_or_default();
    assert!(
        cfg_text.contains("theme"),
        "isi config.toml valid: {cfg_text}"
    );
}

#[test]
fn right_panel_preview_notes_and_details_edit_form_roundtrip() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("right-panel");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let mut base = make_ref(
        "Survei Keanekaragaman Hayati Kawasan Pesisir Barat Aceh",
        2024,
        "10.4321/biodiversitas.aceh.99",
        VerificationStatus::Verified,
    );
    base.abstract_text =
        "Abstrak panjang penelitian biodiversitas pesisir untuk diuji tampil di detail."
            .to_string();
    base.url = "https://jurnal.example.id/article/99".to_string();
    let rid = insert_ref(&mut app, &base);
    app.db
        .set_reference_tags(&rid, &["biodiversitas".to_string(), "pesisir".to_string()])
        .unwrap();

    for (idx, pg) in [(0_usize, Some(1_u32)), (1, Some(2)), (2, None)] {
        let note = Note {
            id: format!("note-ui-{idx}-{}", sitasirs_core_model::generate_short_id()),
            reference_id: rid.clone(),
            page_number: pg,
            quoted_text: Some(format!("Kutipan penting halaman {pg:?}")),
            content_md: format!("Catatan analitis nomor {idx} tentang pesisir."),
            color: "#F5D76E".to_string(),
            created_at: now_iso8601(),
            updated_at: now_iso8601(),
        };
        app.db.add_note(&note).unwrap();
    }

    app.refresh_library_view();
    app.select_reference(Some(rid.clone()));
    assert_eq!(app.edit_form.title, base.title);
    assert_eq!(app.notes_cache.len(), 3);

    app.right_tab = RightTab::Preview;
    for pk in [
        PreviewKind::Citation,
        PreviewKind::Bibliography,
        PreviewKind::BibTeX,
        PreviewKind::Ris,
    ] {
        app.preview_kind = pk;
        app.preview_cache_key.clear();
        h.idle_frames(&mut app, 2);
        assert!(
            !app.preview_text.trim().is_empty(),
            "preview {pk:?} terisi setelah digambar di ui_contents"
        );
        match pk {
            PreviewKind::BibTeX => assert!(app.preview_text.contains('@')),
            PreviewKind::Bibliography => assert!(app.preview_text.contains("Mukhlis")),
            PreviewKind::Citation => assert!(app.preview_text.contains("2024")),
            PreviewKind::Ris => assert!(app.preview_text.len() > 20),
        }
    }

    app.right_tab = RightTab::Notes;
    h.idle_frames(&mut app, 3);
    assert_eq!(app.notes_cache.len(), 3);

    app.right_tab = RightTab::Details;
    h.idle_frames(&mut app, 2);
    app.edit_form.title = "Survei Biodiversiti Pesisir Versi Kurasi Final".to_string();
    app.edit_form.authors_text = "Zainuddin, Tengku\nHusna, Laila".to_string();
    app.edit_form.year_text = "2025".to_string();
    app.edit_form.tags_text = "biodiversitas, kurasi2025".to_string();
    app.save_edit_form_for_selected();
    h.idle_frames(&mut app, 2);

    let stored = app.db.get_reference(&rid).unwrap().expect("ada di DB");
    assert_eq!(
        stored.title,
        "Survei Biodiversiti Pesisir Versi Kurasi Final"
    );
    assert_eq!(stored.authors.len(), 2);
    assert_eq!(stored.year, Some(2025));
    assert!(
        app.db
            .list_by_tag("kurasi2025")
            .unwrap()
            .iter()
            .any(|r| r.id == rid)
    );
}

#[test]
fn quick_picker_search_modes_and_selection_populate_results() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("quick-picker");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let topics = [
        "Toksikologi Laut",
        "Farmasi Fitofarmaka",
        "Gizi Olahraga",
        "Toksikologi Air",
    ];
    for (i, topic) in topics.iter().enumerate() {
        insert_ref(
            &mut app,
            &make_ref(
                &format!("{topic} di Pesisir Seri {i}"),
                2021 + i as i32,
                &format!("10.4242/picker.{i}"),
                VerificationStatus::Verified,
            ),
        );
    }
    app.nav = NavSelection::All;
    app.refresh_library_view();

    app.open_quick_picker();
    assert!(app.picker_open);
    app.picker_query = "Toksikologi".to_string();
    app.picker_query_key.clear();
    app.picker_locator = "45".to_string();
    app.picker_prefix = "lihat ".to_string();
    app.picker_suffix = ".".to_string();

    for mode in [
        PickerMode::Normal,
        PickerMode::Narrative,
        PickerMode::SuppressAuthor,
    ] {
        app.picker_mode = mode;
        h.idle_frames(&mut app, 3);
        assert!(
            app.picker_results.len() >= 2,
            "quick picker menemukan item berkata kunci Toksikologi (mode={mode:?}, hasil={})",
            app.picker_results.len()
        );
        // Mengaktifkan multi-select picker lewat state (`picker_selected` + `checked_ids` tidak dipakai di picker).
        if app.picker_selected.is_empty() {
            app.picker_selected.push(app.picker_results[0].clone());
        }
        h.idle_frames(&mut app, 1);
    }

    app.picker_query = "Farmasi".to_string();
    app.picker_query_key.clear();
    h.idle_frames(&mut app, 2);
    assert!(
        app.picker_results
            .iter()
            .all(|r| r.title.contains("Farmasi")),
        "query berubah memperbarui daftar hasil picker"
    );

    app.picker_open = false;
    h.idle_frames(&mut app, 2);
}

#[test]
fn custom_smart_folder_modal_creates_and_deletes_without_touching_builtins() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("smart-folder-ui");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let builtin_before = app
        .db
        .list_smart_folders()
        .unwrap()
        .into_iter()
        .filter(|s| s.id.starts_with("builtin-"))
        .count();

    app.smart_folder_name_input = "Kustom Tanpa PDF".to_string();
    app.smart_folder_preset_idx = 0;
    app.smart_folder_dialog_open = true;
    h.click_label_until(&mut app, "Buat Smart Folder", |a| {
        !a.smart_folder_dialog_open
    });

    let all_after = app.db.list_smart_folders().unwrap();
    let custom = all_after
        .iter()
        .find(|s| s.name == "Kustom Tanpa PDF")
        .expect("Smart Folder kustom tersimpan di SQLite");
    assert!(!custom.id.starts_with("builtin-"));

    // Percobaan menghapus folder bawaan harus diabaikan SQLite.
    if let Some(b) = all_after.iter().find(|s| s.id.starts_with("builtin-")) {
        let _ = app.db.delete_smart_folder(&b.id);
    }
    let _ = app.db.delete_smart_folder(&custom.id);
    let final_sfs = app.db.list_smart_folders().unwrap();
    assert!(!final_sfs.iter().any(|s| s.id == custom.id));
    assert_eq!(
        final_sfs
            .iter()
            .filter(|s| s.id.starts_with("builtin-"))
            .count(),
        builtin_before
    );
}

/// `U-P2-01` — dialog Quick Add tidak boleh menutup diri (atau membuang isian) sebelum hasil tiba.
#[test]
fn quick_add_tetap_terbuka_selama_mencari_dan_saat_galat() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("quick-add-state");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    // 1) Isian kosong: galat tampil, dialog tetap terbuka, tidak ada job yang dikirim.
    app.quick_add_dialog_open = true;
    app.quick_add_input.clear();
    app.submit_quick_add();
    assert!(
        app.quick_add_dialog_open,
        "dialog tidak boleh tertutup ketika isian kosong"
    );
    assert!(
        app.quick_add_error.is_some(),
        "isian kosong harus menghasilkan pesan galat, bukan tombol nonaktif tanpa penjelasan"
    );
    assert!(!app.quick_add_busy, "tidak ada job yang boleh dikirim");

    // 2) Selama menunggu worker: dialog terbuka, isian utuh, status proses terlihat di dialog.
    app.quick_add_input = "10.1000/uji".to_string();
    app.quick_add_busy = true;
    let _ = h.idle_frames(&mut app, 2);
    let teks = h.frame_texts(&mut app);
    assert!(
        app.quick_add_dialog_open,
        "dialog harus tetap terbuka selama proses"
    );
    assert_eq!(
        app.quick_add_input, "10.1000/uji",
        "isian pengguna tidak boleh dibuang sebelum hasil tiba"
    );
    assert!(
        teks.iter().any(|t| t.contains("Mencari metadata")),
        "dialog harus menampilkan status proses di dalamnya: {teks:?}"
    );

    // 3) Galat dari worker tampil di dalam dialog, bukan hanya status bar.
    app.quick_add_busy = false;
    app.quick_add_error = Some("Pencarian gagal: jaringan tidak tersedia".to_string());
    let _ = h.idle_frames(&mut app, 2);
    let teks = h.frame_texts(&mut app);
    assert!(
        teks.iter().any(|t| t.contains("Pencarian gagal")),
        "galat harus tampil di dalam dialog: {teks:?}"
    );
    assert!(app.quick_add_dialog_open, "galat tidak menutup dialog");
}

/// `U-P1-04` — pekerjaan panjang harus punya indikator progres yang terlihat (angka, bukan titik).
#[test]
fn strip_progres_tampil_saat_ada_pekerjaan_panjang() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("progress-strip");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    // Idle: tidak ada strip progres, layar tetap bersih.
    assert!(!app.ada_pekerjaan_panjang());
    let _ = h.idle_frames(&mut app, 2);
    let teks = h.frame_texts(&mut app);
    assert!(
        !teks.iter().any(|t| t.contains("Batalkan antrean")),
        "strip progres tidak boleh muncul saat idle"
    );

    // Sedang mengimpor 1 dari 2 PDF: strip menampilkan pekerjaan, angka, dan tombol batal.
    app.pdf_import_done = 1;
    app.pdf_analyze_in_flight = true;
    assert!(app.ada_pekerjaan_panjang());
    let _ = h.idle_frames(&mut app, 2);
    let teks = h.frame_texts(&mut app);
    assert!(
        teks.iter().any(|t| t.contains("1/2")),
        "strip progres harus menampilkan angka n/total: {teks:?}"
    );
    assert!(
        teks.iter().any(|t| t.contains("Batalkan antrean")),
        "pekerjaan berjalan harus dapat dibatalkan dari strip: {teks:?}"
    );

    // Selesai: strip hilang lagi.
    app.pdf_import_done = 0;
    app.pdf_analyze_in_flight = false;
    assert!(!app.ada_pekerjaan_panjang());
    let _ = h.idle_frames(&mut app, 2);
    let teks = h.frame_texts(&mut app);
    assert!(
        !teks.iter().any(|t| t.contains("Batalkan antrean")),
        "strip progres harus hilang setelah pekerjaan selesai"
    );
}
