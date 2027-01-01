//! Impor (drag-drop, worker) dan ekspor enam format melalui tombol Alat.

use super::*;

#[test]
fn drag_drop_overlay_bibtex_import_worker_and_all_tools_tabs_end_to_end() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("dnd-tools");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let bib_path = ws.root.join("koleksi_headless_uji.bib");
    let bib_text = r#"@article{bagas2024rawa,
  title = {Hidrologi Rawa Gambut Aceh Barat},
  author = {Bagas, Putra and Lestari, Dewi},
  year = {2024},
  journal = {Jurnal Sumber Daya Alam},
  doi = {10.9876/rawa.aceh.2024a}
}

#[test]
fn tools_export_and_import_buttons_roundtrip_six_reference_formats_to_collection() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("wave2-formats-roundtrip");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    // Koleksi tujuan dibuat lewat method storage sebagai setup; impor nanti ditargetkan ke koleksi ini.
    let target_col = app
        .db
        .create_collection("Koleksi Tujuan Impor Multi Format", None)
        .expect("buat koleksi tujuan impor");

    let formats = [
        ReferenceFormat::Bibtex,
        ReferenceFormat::Ris,
        ReferenceFormat::EndNoteTagged,
        ReferenceFormat::Nbib,
        ReferenceFormat::CslJson,
        ReferenceFormat::HayagrivaYaml,
    ];
    let tokens = [
        "BibtexTokenNusantara",
        "RisTokenSamudera",
        "EnwTokenCakrawala",
        "NbibTokenGalaksi",
        "CslJsonTokenLestari",
        "HayagrivaTokenBahagia",
    ];

    let mut source_pairs: Vec<(String, String)> = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let a = make_ref(
            &format!("{token} Varian Pertama"),
            2019,
            &format!("10.4791/wave2fmt.{i}0"),
            VerificationStatus::NeedsReview,
        );
        let b = make_ref(
            &format!("{token} Varian Kedua"),
            2022,
            &format!("10.4791/wave2fmt.{i}1"),
            VerificationStatus::Verified,
        );
        let ia = insert_ref(&mut app, &a);
        let ib = insert_ref(&mut app, &b);
        source_pairs.push((ia, ib));
    }

    for (i, fmt) in formats.into_iter().enumerate() {
        let (src_a, src_b) = source_pairs[i].clone();
        let token_lc = tokens[i].to_ascii_lowercase();
        let dest = ws
            .root
            .join(format!("roundtrip_wave2_{i}.{}", fmt.extension()));

        // KLIK TOMBOL UI #1 per format: "Ekspor Pustaka" di tab Tools ExportLibrary
        // (jalur `export_to_path` lokal langsung dari `export_path`, bukan tombol `Browse`/`rfd`).
        app.nav = NavSelection::All;
        app.search_query.clear();
        app.refresh_library_view();
        app.checked_ids = std::collections::BTreeSet::from([src_a.clone(), src_b.clone()]);
        app.tools.open = true;
        app.tools.tab = ToolsTab::ExportLibrary;
        app.tools.export_all = false;
        app.tools.export_fmt = fmt;
        app.tools.export_path = dest.display().to_string();
        app.tools.export_status.clear();

        let expected_export_prefix = "Berhasil mengekspor referensi: 2";
        h.click_label_until(&mut app, "Ekspor Pustaka", |a| {
            a.tools.export_status.starts_with(expected_export_prefix) && dest.is_file()
        });
        assert!(dest.is_file(), "file ekspor {:?} terbentuk di disk", fmt);
        assert!(std::fs::metadata(&dest).unwrap().len() > 0);

        // Hapus permanen pasangan sumber di DB (setup pembersihan) agar saat berkas yang baru diekspor
        // diimpor balik melalui tombol UI, pasangan itu benar-benar tersimpan sebagai baris baru.
        app.db.delete_reference_permanently(&src_a).unwrap();
        app.db.delete_reference_permanently(&src_b).unwrap();
        assert!(app.db.get_reference(&src_a).unwrap().is_none());
        assert!(app.db.get_reference(&src_b).unwrap().is_none());

        // KLIK TOMBOL UI #2 per format: "Impor Berkas" di tab Tools ImportMigrate dengan path eksplisit.
        app.tools.tab = ToolsTab::ImportMigrate;
        app.tools.import_path = dest.display().to_string();
        app.tools.import_status.clear();
        app.nav = NavSelection::Collection(target_col.id.clone());
        app.refresh_library_view();

        h.click_label_until(&mut app, "Impor Berkas", |a| {
            a.tools.import_status.contains("latar belakang")
                || a.tools.import_status.contains("berhasil:")
        });
        let done = h.pump_until(&mut app, 20_000, |a| {
            !a.tools.import_status.is_empty() && !a.tools.import_status.contains("latar belakang")
        });
        assert!(
            done,
            "impor balik {} selesai tanpa timeout; status={}",
            fmt.label(),
            app.tools.import_status
        );

        let in_col = app
            .db
            .list_references(ListScope::Collection {
                collection_id: target_col.id.clone(),
                include_subfolders: false,
            })
            .unwrap();
        assert_eq!(
            in_col.len(),
            2 * (i + 1),
            "setiap format menambahkan tepat 2 referensi ke koleksi target di SQLite; putaran={}",
            fmt.label()
        );
        assert_eq!(
            in_col
                .iter()
                .filter(|r| r.title.to_ascii_lowercase().contains(&token_lc))
                .count(),
            2,
            "judul ber-token unik {} kembali utuh dari roundtrip {:?}",
            tokens[i],
            fmt
        );
        h.idle_frames(&mut app, 2);
    }

    assert_eq!(app.db.list_references(ListScope::All).unwrap().len(), 12);
    app.tools.open = false;
    app.nav = NavSelection::Collection(target_col.id.clone());
    app.refresh_library_view();
    h.idle_frames(&mut app, 3);
    assert_eq!(app.visible_refs.len(), 12);
}

/// `A-P2-03` — impor berkas (parse + tulis SQLite) berjalan di thread pekerja, bukan di thread UI.
///
/// Uji ini mengunci dua hal sekaligus: pekerjaan benar-benar diserahkan ke worker (`pending > 0`
/// tepat setelah dipanggil) dan UI tetap menghasilkan frame selama pekerjaan berjalan — dulu
/// seluruh impor 400+ entri memblokir frame sampai selesai.
#[test]
fn impor_berkas_dijalankan_di_worker_tanpa_memblokir_ui() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("import-async");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let mut bib = String::new();
    for i in 0..400 {
        bib.push_str(&format!(
            "@article{{uji{i},\n  title = {{Judul Impor Massal Nomor {i}}},\n  author = {{Sari, Penulis}},\n  year = {{2020}},\n  doi = {{10.5555/massal.{i}}}\n}}\n\n"
        ));
    }
    let path = ws.root.join("massal_400.bib");
    std::fs::write(&path, bib.as_bytes()).unwrap();

    app.import_reference_file(path);
    assert!(
        app.worker.pending > 0,
        "impor harus diserahkan ke thread pekerja (audit A-P2-03)"
    );

    // UI tetap menggambar selama pekerjaan berjalan.
    for _ in 0..5 {
        let prims = h.frame(&mut app, Vec::new());
        assert!(prims > 10, "frame harus tetap tergambar selama impor");
    }

    let selesai = h.pump_until(&mut app, 60_000, |a| a.worker.pending == 0);
    assert!(
        selesai,
        "impor tidak selesai dalam batas waktu; status={}",
        app.tools.import_status
    );
    let jumlah = app.db.list_references(ListScope::All).unwrap().len();
    assert!(
        jumlah >= 400,
        "seluruh entri BibTeX harus tersimpan (dapat {jumlah})"
    );
    assert!(
        app.tools.import_status.contains("berhasil"),
        "status impor harus melaporkan hasil: {}",
        app.tools.import_status
    );
}
