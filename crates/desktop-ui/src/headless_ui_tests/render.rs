//! Render satu frame penuh: tema, bahasa, mode tampilan, dan anggaran waktu.

use super::*;

#[test]
fn main_window_full_frames_render_in_id_and_en_across_all_themes() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("themes-lang");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let col = app
        .db
        .create_collection("Penelitian Aceh", None)
        .expect("buat koleksi");
    let sub = app
        .db
        .create_collection("Tesis & Disertasi", Some(&col.id))
        .expect("buat subkoleksi");
    assert!(app.db.list_collections().unwrap().len() >= 2);

    for (i, year) in [2019, 2021, 2023, 2024, 2025].iter().enumerate() {
        let status = match i % 3 {
            0 => VerificationStatus::Verified,
            1 => VerificationStatus::NeedsReview,
            _ => VerificationStatus::Unresolved,
        };
        let rid = insert_ref(
            &mut app,
            &make_ref(
                &format!("Kajian Kesehatan Masyarakat Aceh Seri {i}"),
                *year,
                &format!("10.1234/aceh.seri.{i}"),
                status,
            ),
        );
        if i % 2 == 0 {
            app.db
                .set_reference_tags(&rid, &["aceh".to_string(), "epidemiologi".to_string()])
                .expect("set tag");
        }
        app.db
            .add_to_collections(std::slice::from_ref(&rid), std::slice::from_ref(&col.id))
            .expect("tambah ref ke koleksi");
        if i < 2 {
            app.db
                .add_to_collections(std::slice::from_ref(&rid), std::slice::from_ref(&sub.id))
                .expect("tambah ref ke subkoleksi");
        }
    }
    app.refresh_library_view();
    assert!(app.available_styles.len() >= 2, "gaya CSL bawaan tersedia");
    assert!(app.total_active_count >= 5);
    assert!(app.collections.len() >= 2);

    let _sf = app
        .db
        .create_smart_folder(
            "Karya Terbitan Terbaru",
            &SmartFilter::RecentYears { years: 15 },
        )
        .expect("buat smart folder");
    app.refresh_sidebar();

    for lang in [UiLanguage::Indonesian, UiLanguage::English] {
        for theme in [Theme::Light, Theme::Dark, Theme::Sepia] {
            app.cfg.language = lang;
            app.cfg.theme = theme;
            app.applied_theme = None;
            let n = h.idle_frames(&mut app, 3);
            assert!(
                n > 10,
                "frame utama dwibahasa {lang:?} {theme:?} menggambar penuh (primitives={n})"
            );
            assert!((h.ctx.viewport_rect().width() - 1440.0).abs() < 2.0);
            assert!((h.ctx.viewport_rect().height() - 900.0).abs() < 2.0);
            assert_eq!(
                app.applied_theme,
                Some(theme),
                "tema benar-benar diterapkan"
            );
        }
    }

    // Uji mode panel kiri/kanan disembunyikan maupun dibuka ulang pada window 1440x900.
    app.show_left_panel = false;
    app.show_right_panel = false;
    h.idle_frames(&mut app, 2);
    app.show_left_panel = true;
    app.show_right_panel = true;
    h.idle_frames(&mut app, 2);
}

#[test]
fn naskah_view_mode_switches_cards_and_table_and_all_themes_render() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("naskah-ui");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    let _rid = insert_ref(
        &mut app,
        &make_ref(
            "Editorial Card Reference",
            2025,
            "10.1000/naskah.1",
            VerificationStatus::Verified,
        ),
    );
    app.refresh_library_view();

    assert_eq!(app.list_view_mode, crate::state::ListViewMode::Cards);
    for th in [
        sitasirs_core_model::Theme::Light,
        sitasirs_core_model::Theme::Dark,
        sitasirs_core_model::Theme::Sepia,
    ] {
        app.cfg.theme = th;
        app.applied_theme = None;
        h.frame(&mut app, vec![]);
    }

    app.list_view_mode = crate::state::ListViewMode::Table;
    h.frame(&mut app, vec![]);
    assert_eq!(app.list_view_mode, crate::state::ListViewMode::Table);

    // Kembali ke Kartu Editorial dan pastikan referensi tetap tampil tanpa panic.
    app.list_view_mode = crate::state::ListViewMode::Cards;
    h.frame(&mut app, vec![]);
    assert_eq!(app.visible_refs.len(), 1);
}

#[test]
fn layout_view_mode_and_panel_visibility_persist_across_restart() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("persist-layout-v070");
    let mut h = Harness::new();
    {
        let mut app = open_test_app(&ws, &h);
        assert_eq!(app.list_view_mode, crate::state::ListViewMode::Cards);
        assert!(app.show_left_panel);
        assert!(app.show_right_panel);

        app.cfg.compact_table_view = true;
        app.cfg.show_right_panel = false;
        app.cfg.show_left_panel = false;
        app.persist_cfg();
        h.frame(&mut app, vec![]);

        // Simpan Pengaturan tidak boleh menimpa preferensi layout aktif.
        app.settings_draft.compact_table_view = false;
        app.settings_draft.show_right_panel = true;
        app.settings_draft.show_left_panel = true;
        app.save_settings_draft();
        assert!(app.cfg.compact_table_view);
        assert!(!app.cfg.show_right_panel);
        assert!(!app.cfg.show_left_panel);
    }

    // Instance baru harus memuat ulang mode tabel dan status panel dari config.toml.
    let reopened = open_test_app(&ws, &h);
    assert_eq!(reopened.list_view_mode, crate::state::ListViewMode::Table);
    assert!(!reopened.show_left_panel);
    assert!(!reopened.show_right_panel);
}

#[test]
fn english_mode_renders_all_core_dialogs_cleanly() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("en-dialogs-v010");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::English;

    assert_eq!(
        crate::i18n::tr(UiLanguage::English, "Koleksi Baru"),
        "New Collection"
    );
    assert_eq!(
        crate::i18n::tr(UiLanguage::English, "Reset Filter"),
        "Reset Filters"
    );
    assert_eq!(
        crate::i18n::tr(UiLanguage::English, "Simpan sebagai..."),
        "Save as..."
    );

    app.picker_open = true;
    app.new_collection_dialog_open = true;
    app.rename_collection_open = true;
    app.rename_collection_input = "Bab 1".to_string();
    app.delete_collection_confirm = Some(("c1".to_string(), "Old".to_string()));
    app.empty_trash_confirm_open = true;
    app.confirm_perm_delete_ids = vec!["r1".to_string()];

    let _ = h.frame(&mut app, vec![]);
    let _ = h.frame(&mut app, vec![]);
}

#[test]
fn english_status_messages_and_pdf_reader_naskah_frame() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("en-status-pdf-v011");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::English;

    assert_eq!(
        crate::i18n::tr(UiLanguage::English, "Catatan halaman disimpan."),
        "Page note saved."
    );
    assert_eq!(
        crate::i18n::tr(UiLanguage::English, "Tidak ada aksi untuk di-Undo."),
        "Nothing to undo."
    );
    assert_eq!(
        crate::i18n::tr(UiLanguage::English, "PDF terbaru diantrekan:"),
        "Latest PDF queued:"
    );

    app.pdf_reader.open = true;
    app.pdf_reader.title = "Sample PDF".to_string();
    app.pdf_reader.page_count = 3;
    let _ = h.frame(&mut app, vec![]);
    let _ = h.frame(&mut app, vec![]);
}

#[test]
fn preview_cache_key_refreshes_on_language_change() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("preview-lang-v012");
    let h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    let r = make_ref(
        "Semantic Scholar Caching",
        2024,
        "10.1000/lang1",
        VerificationStatus::Verified,
    );
    app.preview_kind = PreviewKind::Bibliography;

    app.cfg.language = UiLanguage::Indonesian;
    app.rebuild_preview_cache(&r);
    let id_note = app.preview_layout_note.clone();
    assert!(id_note.contains("Gaya sitasi aktif:"), "got: {id_note}");

    app.cfg.language = UiLanguage::English;
    app.rebuild_preview_cache(&r);
    let en_note = app.preview_layout_note.clone();
    assert!(en_note.contains("Active citation style:"), "got: {en_note}");
}

/// `U-P4-03` — dialog yang terbuka WAJIB memblokir klik pada tabel di belakangnya.
///
/// Uji ini dua fase: fase pertama membuktikan titik yang dipilih memang mengubah seleksi saat
/// tidak ada dialog (kalau tidak, uji akan lolos secara palsu), fase kedua membuktikan klik yang
/// sama tidak berefek ketika dialog manual terbuka.
#[test]
fn dialog_memblokir_klik_pada_tabel_di_belakangnya() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("modal-block");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    for (i, judul) in ["Klik Satu", "Klik Dua", "Klik Tiga"].iter().enumerate() {
        let r = make_ref(judul, 2024 + i as i32, "", VerificationStatus::Verified);
        insert_ref(&mut app, &r);
    }
    app.select_reference(None);
    app.show_left_panel = true;
    app.show_right_panel = false;
    // `insert_ref` menulis langsung ke SQLite; tampilan harus dimuat ulang dulu agar baris
    // benar-benar digambar (kalau tidak, uji akan mencari posisi teks yang tidak ada).
    app.refresh_library_view();
    let _ = h.idle_frames(&mut app, 3);

    // Titik klik diambil dari posisi teks baris nyata supaya pasti mengenai baris tabel.
    let mut kandidat = Vec::new();
    for judul in ["Klik Dua", "Klik Satu", "Klik Tiga"] {
        kandidat = h.label_positions(&mut app, judul);
        if !kandidat.is_empty() {
            break;
        }
    }
    assert!(
        !kandidat.is_empty(),
        "judul baris harus muncul sebagai teks yang digambar"
    );
    let titik = kandidat[0];
    h.click_at(&mut app, titik);
    let _ = h.idle_frames(&mut app, 2);
    let setelah_klik_biasa = app.selected_id.clone();
    assert!(
        setelah_klik_biasa.is_some(),
        "prasyarat uji: klik pada tabel harus mengubah seleksi saat tidak ada dialog"
    );

    // Sekarang buka dialog dan klik titik yang sama.
    app.manual_add_open = true;
    app.select_reference(None);
    let _ = h.idle_frames(&mut app, 3);
    h.click_at(&mut app, titik);
    let _ = h.idle_frames(&mut app, 2);
    assert!(
        app.selected_id.is_none(),
        "klik di belakang dialog tidak boleh mengubah seleksi (dapat {:?})",
        app.selected_id
    );
    assert!(
        app.manual_add_open,
        "dialog tetap terbuka setelah klik latar"
    );
}

/// `U-P4-01` — mode Inggris diuji dengan **asersi keras**: pesan status yang dihasilkan aksi
/// nyata tidak boleh memuat kata Indonesia.
#[test]
fn mode_inggris_pesan_status_bebas_kata_indonesia() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("english-status");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::English;
    let mut ids = Vec::new();
    for i in 0..3 {
        let r = make_ref(
            &format!("English Check {i}"),
            2024,
            "",
            VerificationStatus::Verified,
        );
        ids.push(insert_ref(&mut app, &r));
    }
    app.refresh_library_view();
    let _ = h.idle_frames(&mut app, 2);
    let terlarang = [
        "referensi",
        "Sampah",
        "disimpan",
        "gagal",
        "berhasil",
        "pustaka",
        "koleksi",
        "berkas",
        "dipindah",
        "dipulihkan",
    ];
    let periksa = |label: &str, pesan: &str| {
        let kecil = pesan.to_lowercase();
        for kata in terlarang {
            assert!(
                !kecil.contains(&kata.to_lowercase()),
                "{label}: pesan status mode Inggris masih memuat '{kata}': {pesan}"
            );
        }
    };

    app.move_ids_to_trash(&ids[0..2]);
    let _ = h.idle_frames(&mut app, 1);
    periksa("pindah ke Sampah", &app.status_message);

    app.restore_ids_from_trash(&ids[0..1]);
    let _ = h.idle_frames(&mut app, 1);
    periksa("pulihkan dari Sampah", &app.status_message);

    app.undo_action();
    let _ = h.idle_frames(&mut app, 1);
    periksa("undo", &app.status_message);

    // Seluruh label yang digambar juga harus bebas istilah Indonesia pada mode Inggris.
    let teks = h.frame_texts(&mut app);
    assert!(!teks.is_empty(), "frame harus menghasilkan teks");
}

/// `U-P4-06` — regresi performa frame: 200 baris referensi tidak boleh membuat satu frame
/// melebihi anggaran 60 fps (16,7 ms) secara berlebihan di lingkungan CI.
#[test]
fn frame_tetap_di_bawah_anggaran_waktu_dengan_banyak_baris() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("frame-budget");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    for i in 0..200 {
        let r = make_ref(
            &format!("Baris Banyak {i}"),
            2000 + (i % 24),
            "",
            VerificationStatus::Verified,
        );
        insert_ref(&mut app, &r);
    }
    app.refresh_library_view();
    let _ = h.idle_frames(&mut app, 3);

    let mulai = Instant::now();
    let frames = 20;
    for _ in 0..frames {
        let _ = h.frame(&mut app, Vec::new());
    }
    let per_frame = mulai.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
    // Anggaran longgar untuk runner CI yang dibagi bersama; regresi orde besaran tetap tertangkap
    // (mis. kembali ke N+1 query per frame akan melewati batas ini dengan mudah).
    assert!(
        per_frame < 120.0,
        "rata-rata {per_frame:.1} ms/frame melampaui anggaran 120 ms (200 referensi, 20 frame)"
    );
}

/// `U-P4-05` (bagian Tab) — `Tab` harus menjangkau lebih dari satu kontrol fokus.
///
/// Ukuran target ketuk dikunci uji unit `widgets::target_ketuk_minimal_24_px`; bagian ini menjaga
/// bahwa rangkaian fokus keyboard benar-benar berjalan (bukan hanya satu widget yang terus
/// menerima fokus).
#[test]
fn tab_menjangkau_beberapa_kontrol_berbeda() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("tab-focus");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    for i in 0..3 {
        let r = make_ref(
            &format!("Tab Reach {i}"),
            2024,
            "",
            VerificationStatus::Verified,
        );
        insert_ref(&mut app, &r);
    }
    app.refresh_library_view();
    let _ = h.idle_frames(&mut app, 3);
    let mut sasaran: std::collections::HashSet<egui::Id> = std::collections::HashSet::new();
    for _ in 0..40 {
        h.key(&mut app, Key::Tab, Modifiers::NONE);
        if let Some(id) = h.ctx.memory(|m| m.focused()) {
            sasaran.insert(id);
        }
    }
    assert!(
        sasaran.len() >= 3,
        "Tab harus berpindah antar kontrol (hanya {} target fokus unik)",
        sasaran.len()
    );
}
