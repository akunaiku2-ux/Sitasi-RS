//! Pembaca PDF, antrean impor PDF, lampiran, dan pintasan zoom.

use super::*;

#[test]
fn pdf_reader_and_verify_dialog_render_real_pdfium_textures_and_save_merge() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("pdfium-reader-verify");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);

    let rid = insert_ref(
        &mut app,
        &make_ref(
            "Kualitas Perairan dan Kesehatan Ekosistem Estuari",
            2023,
            "10.6666/estuari.air.2023",
            VerificationStatus::Unresolved,
        ),
    );
    let pdf_bytes = build_valid_test_pdf(
        "Kualitas Perairan dan Kesehatan Ekosistem Estuari Provinsi Aceh",
        "Halaman kedua berisi pembahasan hasil pengamatan parameter nitrat dan fosfat",
    );
    let pdf_path = ws.root.join("artikel_estuari_uji.pdf");
    std::fs::write(&pdf_path, &pdf_bytes).unwrap();

    app.refresh_library_view();
    app.select_reference(Some(rid.clone()));
    app.attach_pdf_to_selected(&pdf_path);
    assert!(
        app.db.attachments_for(&rid).unwrap().len() == 1,
        "PDF tersimpan sebagai lampiran referensi"
    );
    assert!(
        app.pdf_reader.open,
        "attach_pdf_to_selected ikut membuka pembaca PDF"
    );

    // Pastikan lampiran dibuka via jalur tombol `open_pdf_for_selected` juga.
    app.pdf_reader.open = false;
    app.open_pdf_for_selected();
    assert!(app.pdf_reader.open);
    assert_eq!(
        app.pdf_reader.page_count, 2,
        "PDFium mendeteksi 2 halaman PDF uji"
    );

    h.idle_frames(&mut app, 3);
    assert!(
        app.pdf_reader.error.is_none(),
        "PDF reader tanpa error: {:?}",
        app.pdf_reader.error
    );
    assert_eq!(
        app.pdf_reader.texture.as_ref().map(|t| t.0),
        Some(1),
        "halaman 1 benar-benar dirender PDFium menjadi TextureHandle egui"
    );

    // Berpindah halaman 2 & mengubah zoom memicu render ulang (`need_render`) ke halaman/zoom baru.
    app.pdf_reader.current_page_1 = 2;
    app.pdf_reader.zoom_pct = 140;
    h.idle_frames(&mut app, 4);
    assert!(app.pdf_reader.error.is_none());
    assert_eq!(app.pdf_reader.texture.as_ref().map(|t| t.0), Some(2));

    app.pdf_reader.open = false;
    h.idle_frames(&mut app, 1);

    // Dialog Verify Metadata side-by-side dengan sumber PDF halaman 1 sebagai teks & gambar.
    let local = app.db.get_reference(&rid).unwrap().unwrap();
    let cand = make_ref(
        "Kualitas Perairan dan Kesehatan Ekosistem Estuari Provinsi Aceh (Kandidat)",
        2023,
        "10.6666/estuari.air.2023",
        VerificationStatus::Verified,
    );
    app.verify.left_local = local.clone();
    app.verify.right_cand = cand;
    app.verify.source_pdf = Some(pdf_path.clone());
    app.verify.page_count = 2;
    app.verify.is_scanned = false;
    app.verify.pdf_tex = None;
    app.verify.tex_attempted = false;
    app.verify.is_new_item = false;
    app.verify.attach_pdf_after = false;
    app.verify.choices = FieldChoices {
        title: true,
        authors: false,
        year: true,
        container: true,
        volume: false,
        issue: false,
        pages: false,
        doi: true,
        publisher: false,
        abstract_text: false,
    };
    app.verify.note = "Pratinjau uji headless dengan teks & render PDFium asli.".to_string();
    app.verify.open = true;
    h.idle_frames(&mut app, 3);
    assert!(
        app.verify.pdf_tex.is_some(),
        "dialog Verify merender halaman 1 PDF menjadi texture PDFium"
    );

    app.save_verify_result();
    assert!(!app.verify.open, "Verify menutup setelah disimpan");
    let updated = app.db.get_reference(&rid).unwrap().unwrap();
    assert_eq!(
        updated.title,
        "Kualitas Perairan dan Kesehatan Ekosistem Estuari Provinsi Aceh (Kandidat)"
    );
    assert_eq!(
        app.db.attachments_for(&rid).unwrap().len(),
        1,
        "PDF yang sudah terlampir tidak digandakan"
    );
    h.idle_frames(&mut app, 2);
}

#[test]
fn pdf_import_queue_and_worker_open_verify_dialog_with_pdf_preview() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("pdf-import-worker");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.http_timeout_seconds = 1;

    let pdf_bytes = build_valid_test_pdf(
        "Laporan Kajian Lingkungan Hidup Rawa Aceh Jaya ZonaAman",
        "Lembar kedua tabel kualitas tanah organik gambut",
    );
    let pdf_path = ws.root.join("laporan_rawa_uji.pdf");
    std::fs::write(&pdf_path, &pdf_bytes).unwrap();

    app.enqueue_pdf_paths(std::slice::from_ref(&pdf_path));
    assert_eq!(
        app.pdf_import_queue.len(),
        0,
        "antrean langsung dipompa ke worker"
    );

    let opened = h.pump_until(&mut app, 30_000, |a| {
        a.verify.open && !a.pdf_analyze_in_flight
    });
    assert!(
        opened,
        "worker AnalyzePdf harus menyelesaikan ekstraksi PDF lokal dan membuka Verify; status={}",
        app.status_message
    );
    assert_eq!(app.verify.source_pdf.as_deref(), Some(pdf_path.as_path()));
    assert!(app.verify.is_new_item);
    assert!(app.verify.page_count >= 1);

    // `show_verify_window` ikut merender halaman 1 PDF sumber karena `tex_attempted` disetel false oleh event.
    h.idle_frames(&mut app, 3);
    assert!(
        app.verify.pdf_tex.is_some(),
        "texture PDF di dialog Verify terbuat"
    );

    app.verify.right_cand.title =
        "Kajian Lingkungan Hidup Rawa Aceh Jaya (Hasil Kurasi)".to_string();
    let title_expected = app.verify.right_cand.title.clone();
    app.save_verify_result();

    let all = app.db.list_references(ListScope::All).unwrap();
    let found = all.iter().find(|r| r.title == title_expected);
    assert!(
        found.is_some(),
        "referensi hasil kurasi PDF tersimpan di DB"
    );
    if let Some(r) = found {
        assert_eq!(
            app.db.attachments_for(&r.id).unwrap().len(),
            1,
            "PDF ikut dilampirkan"
        );
    }
}

#[test]
fn details_lampirkan_pdf_button_copies_file_and_inserts_attachment_row() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("w3-details-attach-pdf");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.cfg.language = UiLanguage::Indonesian;

    let pdf_file_name = "w3_lampiran_artikel.pdf";
    let pdf_src = ws.root.join(pdf_file_name);
    let pdf_bytes = build_valid_test_pdf(
        "Halaman satu lampiran tombol w3",
        "Halaman dua lampiran tombol w3",
    );
    std::fs::write(&pdf_src, &pdf_bytes).expect("tulis berkas PDF sumber uji lampiran");

    let rid = insert_ref(
        &mut app,
        &make_ref(
            "Referensi Tujuan Lampirkan PDF Tombol W3",
            2024,
            "10.4321/w3.lampirkan.pdf.tombol",
            VerificationStatus::Verified,
        ),
    );
    app.refresh_library_view();
    app.select_reference(Some(rid.clone()));
    app.show_right_panel = true;
    app.manual_add_open = false;
    app.tools.open = false;
    app.cfg.auto_rename_pdf = false;
    app.cfg.pdf_subfolder_by_year = false;
    app.right_tab = RightTab::Details;
    h.idle_frames(&mut app, 3);
    assert!(app.db.attachments_for(&rid).unwrap().is_empty());

    // Tutup 3 CollapsingHeader bagian atas tab Details dengan klik pointer (masing-masing tepat
    // sekali karena bersifat toggle) supaya bagian "Berkas & Lampiran PDF" terlihat di viewport
    // ScrollArea tanpa perlu memanggil state scroll internal aplikasi.
    for hdr in [
        "Informasi Utama",
        "Detail Publikasi",
        "Pengidentifikasi, Tag & Abstrak",
    ] {
        let pos = h
            .label_positions(&mut app, hdr)
            .into_iter()
            .filter(|p| p.x > 1040.0)
            .min_by(|a, b| a.y.total_cmp(&b.y));
        if let Some(p) = pos {
            h.click_at(&mut app, p);
            h.idle_frames(&mut app, 25);
        }
    }
    h.idle_frames(&mut app, 20);

    // Path PDF diisi di field input state agar tombol "Browse..." (`rfd`) tidak tersentuh;
    // tombol "Lampirkan PDF" diklik lewat event pointer pada `ui_contents`.
    app.attach_pdf_path_input = pdf_src.display().to_string();

    click_visible_right_label_until(&mut h, &mut app, "Lampirkan PDF", |a| {
        a.attach_pdf_path_input.is_empty()
    });

    let atts = app.db.attachments_for(&rid).unwrap();
    assert_eq!(
        atts.len(),
        1,
        "1 baris lampiran tersimpan di tabel attachments SQLite dari tombol Lampirkan PDF"
    );
    assert_eq!(atts[0].reference_id, rid);
    assert_eq!(atts[0].original_filename, pdf_file_name);

    let disk_p = sitasirs_storage::attachment_disk_path(&app.layout, &atts[0])
        .expect("path disk lampiran valid di layout data");
    assert!(
        disk_p.is_file(),
        "berkas PDF disalin ke disk di {}",
        disk_p.display()
    );
    assert_eq!(
        std::fs::read(&disk_p).unwrap(),
        pdf_bytes,
        "isi berkas PDF yang disalin ke disk identik byte-per-byte dengan sumber"
    );
}

#[test]
fn pdf_reader_keyboard_navigation_and_zoom_shortcuts() {
    let _serial = lock_ui();
    let ws = TempDataRoot::new("pdf-kb-v080");
    let mut h = Harness::new();
    let mut app = open_test_app(&ws, &h);
    app.pdf_reader.open = true;
    app.pdf_reader.title = "Sample PDF".to_string();
    app.pdf_reader.page_count = 5;
    app.pdf_reader.current_page_1 = 2;
    app.pdf_reader.zoom_pct = 100;

    h.key(&mut app, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(app.pdf_reader.current_page_1, 3);

    h.key(&mut app, Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(app.pdf_reader.current_page_1, 2);

    h.key(&mut app, Key::End, Modifiers::NONE);
    assert_eq!(app.pdf_reader.current_page_1, 5);

    h.key(&mut app, Key::Home, Modifiers::NONE);
    assert_eq!(app.pdf_reader.current_page_1, 1);

    h.key(&mut app, Key::Equals, Modifiers::COMMAND);
    assert_eq!(app.pdf_reader.zoom_pct, 110);

    h.key(&mut app, Key::Minus, Modifiers::COMMAND);
    assert_eq!(app.pdf_reader.zoom_pct, 100);

    app.pdf_reader.zoom_pct = 180;
    h.key(&mut app, Key::Num0, Modifiers::COMMAND);
    assert_eq!(app.pdf_reader.zoom_pct, 100);
}
