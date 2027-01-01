//! Navigasi sidebar, pintasan papan ketik, Esc, dan palet perintah.

use super::*;

#[test]
fn sidebar_navigation_status_filters_and_sort_columns_drive_center_table() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("nav-filter");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let col = app
        .db
        .create_collection("Koleksi Epidemiologi", None)
        .unwrap();
    let mut r1 = make_ref(
        "Epidemiologi Malaria di Perdesaan",
        2020,
        "10.1111/malaria.1",
        VerificationStatus::Verified,
    );
    r1.retraction_status = RetractionStatus::Retracted;
    let id_retracted = insert_ref(&mut app, &r1);
    let id_normal_a = insert_ref(
        &mut app,
        &make_ref(
            "Gizi Ibu Hamil Urban Aceh",
            2022,
            "10.1111/gizi.2",
            VerificationStatus::NeedsReview,
        ),
    );
    let id_normal_b = insert_ref(
        &mut app,
        &make_ref(
            "Diabetes Melitus pada Nelayan",
            2024,
            "10.1111/diabetes.3",
            VerificationStatus::Unresolved,
        ),
    );
    app.db
        .add_to_collections(
            &[id_normal_a.clone(), id_normal_b.clone()],
            std::slice::from_ref(&col.id),
        )
        .unwrap();
    app.db
        .set_reference_tags(&id_normal_a, &["gizi".to_string(), "aceh".to_string()])
        .unwrap();
    app.db
        .set_reference_tags(&id_normal_b, &["gizi".to_string()])
        .unwrap();
    app.db
        .set_retraction_status(
            &id_retracted,
            RetractionStatus::Retracted,
            "Retracted di jurnal",
        )
        .unwrap();
    app.db.trash_reference(&id_normal_b).unwrap();
    app.refresh_library_view();

    let all_active_expected = app
        .db
        .list_references(ListScope::All)
        .unwrap()
        .into_iter()
        .filter(|r| !r.is_trashed)
        .count();

    app.nav = NavSelection::All;
    app.search_query.clear();
    app.status_filter = StatusFilter::All;
    app.reload_scope_refs();
    h.idle_frames(&mut app, 2);
    assert_eq!(app.visible_refs.len(), all_active_expected);
    assert!(!app.visible_refs.iter().any(|r| r.is_trashed));

    let scopes = vec![
        NavSelection::All,
        NavSelection::Collection(col.id.clone()),
        NavSelection::Unfiled,
        NavSelection::Recent,
        NavSelection::Trash,
        NavSelection::Retractions,
        NavSelection::Tag("gizi".to_string()),
    ];
    for scope in scopes {
        app.nav = scope.clone();
        app.status_filter = StatusFilter::All;
        app.reload_scope_refs();
        h.idle_frames(&mut app, 2);
        match &scope {
            NavSelection::Collection(cid) => {
                assert_eq!(cid, &col.id);
                assert!(app.visible_refs.iter().all(|r| !r.is_trashed));
                assert_eq!(
                    app.visible_refs.len(),
                    1,
                    "1 anggota koleksi aktif (1 di trash)"
                );
            }
            NavSelection::Trash => {
                assert_eq!(app.visible_refs.len(), 1);
                assert!(app.visible_refs[0].is_trashed);
            }
            NavSelection::Retractions => {
                assert!(app.visible_refs.iter().any(|r| r.id == id_retracted));
            }
            NavSelection::Tag(tag) => {
                assert_eq!(tag, "gizi");
                assert_eq!(
                    app.visible_refs.len(),
                    1,
                    "hanya ref aktif bertag gizi yang tampil"
                );
                assert!(!app.visible_refs[0].is_trashed);
            }
            _ => {}
        }
    }

    // Filter status verifikasi + pengurutan kolom (naik/turun) pada `All`.
    app.nav = NavSelection::All;
    app.reload_scope_refs();
    for sf in STATUS_FILTERS {
        app.status_filter = sf;
        app.filter_dirty = true;
        h.idle_frames(&mut app, 2);
        for r in &app.visible_refs {
            match sf {
                StatusFilter::All => {}
                StatusFilter::Verified => {
                    assert_eq!(r.verification_status, VerificationStatus::Verified)
                }
                StatusFilter::NeedsReview => {
                    assert_eq!(r.verification_status, VerificationStatus::NeedsReview)
                }
                StatusFilter::Unresolved => {
                    assert_eq!(r.verification_status, VerificationStatus::Unresolved)
                }
            }
        }
    }

    app.status_filter = StatusFilter::All;
    for col_sort in SORT_COLS {
        app.sort_col = col_sort;
        app.sort_asc = true;
        app.filter_dirty = true;
        h.idle_frames(&mut app, 1);
        let ascending = app.visible_refs.clone();
        app.sort_asc = false;
        app.filter_dirty = true;
        h.idle_frames(&mut app, 1);
        let mut expected_desc = ascending;
        expected_desc.reverse();
        assert_eq!(
            app.visible_refs, expected_desc,
            "sort {col_sort:?} asc/desc konsisten"
        );
    }

    // Smart folder kustom dari filter `WithoutPdf`.
    let sf = app
        .db
        .create_smart_folder("Semua Tanpa PDF", &SmartFilter::WithoutPdf)
        .unwrap();
    app.refresh_sidebar();
    app.nav = NavSelection::Smart(sf.id.clone());
    app.reload_scope_refs();
    h.idle_frames(&mut app, 2);
    assert!(!app.visible_refs.is_empty());

    // Pencarian instan lalu reset lewat tombol Escape asli pada keyboard shortcut handler.
    app.nav = NavSelection::All;
    app.reload_scope_refs();
    app.search_query = "Gizi Ibu Hamil".to_string();
    app.filter_dirty = true;
    h.idle_frames(&mut app, 2);
    assert_eq!(app.visible_refs.len(), 1);
    assert!(app.visible_refs.iter().any(|r| r.id == id_normal_a));

    app.nav = NavSelection::All;
    app.reload_scope_refs();
    app.search_query = "Toksikologi".to_string();
    app.filter_dirty = true;
    h.idle_frames(&mut app, 1);
    assert!(
        app.visible_refs.is_empty(),
        "query tanpa kecocokan mengosongkan tabel"
    );
    h.key(&mut app, Key::Escape, Modifiers::default());
    assert!(
        app.search_query.is_empty(),
        "Escape mereset query pencarian"
    );
}

#[test]
fn keyboard_shortcuts_navigate_select_trash_undo_and_open_egui_dialogs() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("kbd-shortcuts");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    for (code, year) in ["Alfa", "Bravo", "Cakra", "Delta"]
        .into_iter()
        .zip([2020, 2021, 2022, 2023])
    {
        insert_ref(
            &mut app,
            &make_ref(
                &format!("Artikel Navigasi Pintasan {code}"),
                year,
                &format!("10.2222/kbd.{year}"),
                VerificationStatus::Unresolved,
            ),
        );
    }
    app.nav = NavSelection::All;
    app.refresh_library_view();
    assert_eq!(app.visible_refs.len(), 4);

    h.key(&mut app, Key::F5, Modifiers::default());
    app.select_reference(None);
    app.checked_ids.clear();
    h.idle_frames(&mut app, 1);
    assert!(!h.ctx.text_edit_focused());

    h.key(&mut app, Key::ArrowDown, Modifiers::default());
    assert!(app.selected_id.is_some(), "ArrowDown memilih baris");
    assert!(app.selected_ref.is_some());

    h.key(&mut app, Key::ArrowUp, Modifiers::default());
    h.key(&mut app, Key::Enter, Modifiers::default());
    assert_eq!(app.right_tab, RightTab::Details);
    assert!(app.show_right_panel);

    app.right_tab = RightTab::Preview;
    h.idle_frames(&mut app, 1);
    h.key(&mut app, Key::Delete, Modifiers::default());
    assert_eq!(
        app.db.list_references(ListScope::Trash).unwrap().len(),
        1,
        "Delete memindahkan referensi terpilih ke Sampah"
    );
    h.key(&mut app, Key::Z, Modifiers::CTRL | Modifiers::COMMAND);
    assert!(
        app.db.list_references(ListScope::Trash).unwrap().is_empty(),
        "Ctrl+Z mengembalikan item yang baru dipindah ke Sampah"
    );

    h.key(
        &mut app,
        Key::M,
        Modifiers::CTRL | Modifiers::COMMAND | Modifiers::SHIFT,
    );
    assert!(
        app.manual_add_open,
        "Ctrl+Shift+M membuka jendela Manual Add"
    );
    h.idle_frames(&mut app, 2);
    app.manual_add_open = false;
    h.idle_frames(&mut app, 1);

    h.key(
        &mut app,
        Key::A,
        Modifiers::CTRL | Modifiers::COMMAND | Modifiers::SHIFT,
    );
    assert!(app.quick_add_dialog_open, "Ctrl+Shift+A membuka Quick Add");
    h.idle_frames(&mut app, 2);
    app.quick_add_dialog_open = false;
    h.idle_frames(&mut app, 1);

    h.key(&mut app, Key::F, Modifiers::CTRL | Modifiers::COMMAND);
    h.idle_frames(&mut app, 1);
    assert!(
        h.ctx.text_edit_focused(),
        "Ctrl+F memindahkan fokus keyboard ke kotak pencarian"
    );
    h.frame(&mut app, vec![Event::Text("Delta".to_string())]);
    h.idle_frames(&mut app, 1);
    assert_eq!(
        app.search_query, "Delta",
        "ketikan keyboard setelah Ctrl+F masuk ke kotak pencarian"
    );
    assert_eq!(
        app.visible_refs.len(),
        1,
        "ketikan di kotak pencarian langsung memfilter tabel referensi"
    );
    assert!(app.visible_refs[0].title.contains("Delta"));
}

#[test]
fn escape_closes_modals_ctrl_f_blocked_when_modal_open_and_cards_consume_scroll() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("audit-v060");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    let _rid = insert_ref(
        &mut app,
        &make_ref(
            "Audit Scroll Reference",
            2026,
            "10.1000/audit.1",
            VerificationStatus::Verified,
        ),
    );
    app.refresh_library_view();

    // pending_scroll_row harus dikonsumsi pada tampilan Kartu Editorial.
    app.list_view_mode = crate::state::ListViewMode::Cards;
    app.pending_scroll_row = Some(0);
    h.frame(&mut app, vec![]);
    assert_eq!(app.pending_scroll_row, None);

    // Ctrl+F tidak boleh mencuri fokus di belakang modal terbuka.
    app.tools.open = true;
    app.focus_search_requested = false;
    h.key(&mut app, Key::F, Modifiers::COMMAND);
    assert!(!app.focus_search_requested);

    // Escape harus menutup dialog aktif (termasuk Tools, Manual Add, Quick Add, & Koleksi Baru).
    h.key(&mut app, Key::Escape, Modifiers::NONE);
    assert!(!app.tools.open);

    app.quick_add_dialog_open = true;
    h.key(&mut app, Key::Escape, Modifiers::NONE);
    assert!(!app.quick_add_dialog_open);

    app.manual_add_open = true;
    h.key(&mut app, Key::Escape, Modifiers::NONE);
    assert!(!app.manual_add_open);

    app.new_collection_dialog_open = true;
    h.key(&mut app, Key::Escape, Modifiers::NONE);
    assert!(!app.new_collection_dialog_open);
}

/// `U-P3-07` — command palette: `Ctrl+Shift+P` membuka daftar perintah yang dapat dicari.
#[test]
fn command_palette_terbuka_dan_menyaring_perintah() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("command-palette");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    let _ = h.idle_frames(&mut app, 2);

    // Pintasan membuka palette.
    h.key(&mut app, Key::P, Modifiers::COMMAND | Modifiers::SHIFT);
    let _ = h.idle_frames(&mut app, 2);
    assert!(
        app.palette_open,
        "Ctrl+Shift+P harus membuka command palette"
    );
    let teks = h.frame_texts(&mut app);
    assert!(
        teks.iter().any(|t| t.contains("Pengaturan")),
        "palette harus mencantumkan perintah Pengaturan: {teks:?}"
    );
    assert!(
        teks.iter().any(|t| t.contains("Kosongkan Sampah")),
        "palette harus mencantumkan perintah Kosongkan Sampah"
    );

    // Penyaringan: hanya perintah yang cocok yang tersisa.
    app.palette_query = "zoom".to_string();
    let _ = h.idle_frames(&mut app, 2);
    let teks = h.frame_texts(&mut app);
    assert!(
        teks.iter().any(|t| t.contains("Reset zoom")),
        "hasil pencarian 'zoom' harus memuat Reset zoom: {teks:?}"
    );
    assert!(
        !teks.iter().any(|t| t.contains("Kosongkan Sampah")),
        "perintah yang tidak cocok harus tersaring keluar"
    );

    // Esc menutup palette tanpa menjalankan perintah.
    h.key(&mut app, Key::Escape, Modifiers::NONE);
    let _ = h.idle_frames(&mut app, 2);
    assert!(!app.palette_open, "Esc harus menutup command palette");
}
