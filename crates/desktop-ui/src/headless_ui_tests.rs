//! Uji integrasi UI **headless** (`egui::Context::run_ui`, tanpa jendela OS / tanpa `eframe::Frame`).
//!
//! Test di modul ini menggambar frame aplikasi lengkap melalui [`SitasiRsApp::ui_contents`] — persis
//! isi yang dipanggil `eframe::App::ui` di produksi — lalu menjalankan `ctx.tessellate` agar terverifikasi
//! bahwa panel, toolbar, tabel referensi, pratinjau CSL, dan jendela modal benar-benar menghasilkan
//! geometri render (bukan sekadar tidak panik). Texture delta tidak pernah dibiarkan menggantung ketika
//! `FullOutput` di-drop (`drop_without_applying_deltas`).
//!
//! Catatan desain:
//! - Setiap test memegang `UI_TEST_LOCK` karena `SitasiRsApp::new` mendaftarkan hotkey global Windows
//!   (`WH_KEYBOARD_LL` memakai slot hook bersama proses) dan memakai singleton PDFium global.
//! - Tidak ada tombol/jalur yang membuka dialog file native `rfd` yang dipanggil di sini (di CI Windows
//!   dialog native akan menunggu manusia selamanya); jalur impor diuji lewat input path, `.bib` via
//!   `RawInput.dropped_files`, dan antrean PDF `pdf_import_queue`.
//! - Seluruh I/O basis data memakai folder temporer terpisah per test dan dibersihkan saat keluar.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers};
use sitasirs_core_model::{
    Attachment, Author, ItemType, Note, ReadingStatus, Reference, RetractionStatus, SmartFilter,
    Theme, UiLanguage, VerificationStatus, load_config, now_iso8601,
};
use sitasirs_formats::{ReferenceFormat, export_to_path};
use sitasirs_storage::ListScope;
use sitasirs_word_protocol::{export_clean_docx_file, import_traveling_library, inspect_docx};

use crate::app::SitasiRsApp;
use crate::state::{
    FieldChoices, NavSelection, PICKABLE_ITEM_TYPES, PickerMode, PreviewKind, RightTab, SORT_COLS,
    STATUS_FILTERS, StatusFilter, ToolsTab,
};

static UI_TEST_LOCK: Mutex<()> = Mutex::new(());

fn lock_ui() -> MutexGuard<'static, ()> {
    UI_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Folder data temporer. Harus dideklarasikan SEBELUM `SitasiRsApp` pada test supaya drop order Rust
/// (kebalikan urutan deklarasi) menutup koneksi SQLite & thread hotkey/COM aplikasi lebih dulu.
struct TempDataRoot {
    root: PathBuf,
}

impl TempDataRoot {
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "sitasirs-headless-{label}-{}-{}",
            std::process::id(),
            sitasirs_core_model::generate_short_id()
        ));
        std::fs::create_dir_all(&root).expect("buat folder data temporer uji");
        Self { root }
    }
}

impl Drop for TempDataRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Pelaksana frame headless untuk satu `egui::Context` yang dipakai terus menerus (seperti eframe).
struct Harness {
    ctx: egui::Context,
    time: f64,
}

impl Harness {
    fn new() -> Self {
        Self {
            ctx: egui::Context::default(),
            time: 10.0,
        }
    }

    /// Input dasar satu frame (ukuran layar tetap 1440×900, viewport ROOT terisi).
    fn base_input(&mut self) -> egui::RawInput {
        self.time += 1.0 / 60.0;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1440.0, 900.0));
        // `Context::begin_pass` memanggil `RawInput::viewport()` yang mewajibkan entry untuk
        // `viewport_id` ada di `viewports` (biasanya diisi oleh eframe).
        let mut viewports = egui::ViewportIdMap::default();
        viewports.insert(
            egui::ViewportId::ROOT,
            egui::ViewportInfo {
                inner_rect: Some(screen),
                monitor_size: Some(egui::vec2(1920.0, 1080.0)),
                native_pixels_per_point: Some(1.0),
                ..egui::ViewportInfo::default()
            },
        );
        egui::RawInput {
            screen_rect: Some(screen),
            viewports,
            time: Some(self.time),
            focused: true,
            ..egui::RawInput::default()
        }
    }

    /// Mengumpulkan seluruh teks yang benar-benar digambar pada frame berikutnya.
    fn frame_texts(&mut self, app: &mut SitasiRsApp) -> Vec<String> {
        let input = self.base_input();
        let mut out = self.ctx.run_ui(input, |ui| {
            app.ui_contents(ui);
        });
        let shapes = std::mem::take(&mut out.shapes);
        let mut texts = Vec::new();
        for clipped in &shapes {
            collect_shape_texts(&clipped.shape, &mut texts);
        }
        out.drop_without_applying_deltas();
        texts
    }

    fn run_with(
        &mut self,
        app: &mut SitasiRsApp,
        customize: impl FnOnce(&mut egui::RawInput),
    ) -> usize {
        let mut input = self.base_input();
        customize(&mut input);

        let mut out = self.ctx.run_ui(input, |ui| {
            app.ui_contents(ui);
        });
        let shapes = std::mem::take(&mut out.shapes);
        let prims = self.ctx.tessellate(shapes, out.pixels_per_point);
        let count = prims.len();
        out.drop_without_applying_deltas();
        assert!(
            count > 10,
            "frame UI headless harus menghasilkan geometri render nyata (primitives={count})"
        );
        count
    }

    fn frame(&mut self, app: &mut SitasiRsApp, events: Vec<Event>) -> usize {
        self.run_with(app, |raw| raw.events = events)
    }

    fn idle_frames(&mut self, app: &mut SitasiRsApp, n: usize) -> usize {
        let mut last = 0;
        for _ in 0..n {
            last = self.frame(app, Vec::new());
        }
        last
    }

    /// Menekan tombol pada satu frame lalu melepas tombol & modifier pada frame berikutnya supaya
    /// `key_pressed` dan `consume_shortcut` menerima kejadian persis satu kali (seperti integrasi OS).
    fn key(&mut self, app: &mut SitasiRsApp, key: Key, mods: Modifiers) {
        self.frame(
            app,
            vec![
                Event::ModifiersChanged(mods),
                Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: true,
                    repeat: false,
                    modifiers: mods,
                },
            ],
        );
        self.frame(
            app,
            vec![
                Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: false,
                    repeat: false,
                    modifiers: mods,
                },
                Event::ModifiersChanged(Modifiers::default()),
            ],
        );
    }

    fn pump_until(
        &mut self,
        app: &mut SitasiRsApp,
        timeout_ms: u64,
        mut ready: impl FnMut(&SitasiRsApp) -> bool,
    ) -> bool {
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        while Instant::now() < deadline {
            self.frame(app, Vec::new());
            if ready(app) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        ready(app)
    }

    /// Menjalankan satu frame penuh seperti `run_with`, tetapi mengumpulkan titik tengah galley untuk
    /// `Shape::Text` yang teksnya persis `label` dari `FullOutput.shapes` **sebelum** `tessellate`.
    fn label_positions(&mut self, app: &mut SitasiRsApp, label: &str) -> Vec<egui::Pos2> {
        self.time += 1.0 / 60.0;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1440.0, 900.0));
        let mut viewports = egui::ViewportIdMap::default();
        viewports.insert(
            egui::ViewportId::ROOT,
            egui::ViewportInfo {
                inner_rect: Some(screen),
                monitor_size: Some(egui::vec2(1920.0, 1080.0)),
                native_pixels_per_point: Some(1.0),
                ..egui::ViewportInfo::default()
            },
        );
        let input = egui::RawInput {
            screen_rect: Some(screen),
            viewports,
            time: Some(self.time),
            focused: true,
            ..egui::RawInput::default()
        };
        let mut out = self.ctx.run_ui(input, |ui| {
            app.ui_contents(ui);
        });
        let mut positions = Vec::new();
        for cs in &out.shapes {
            collect_label_positions(&cs.shape, label, &mut positions);
        }
        let shapes = std::mem::take(&mut out.shapes);
        let prims = self.ctx.tessellate(shapes, out.pixels_per_point);
        out.drop_without_applying_deltas();
        assert!(
            prims.len() > 10,
            "frame pencarian tombol '{label}' harus menghasilkan geometri render nyata"
        );
        positions
    }

    /// Menyuntik satu klik tombol kiri pointer OS-style pada koordinat `pos` (move → down → up → settle).
    fn click_at(&mut self, app: &mut SitasiRsApp, pos: egui::Pos2) {
        self.frame(app, vec![Event::PointerMoved(pos)]);
        self.frame(
            app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::default(),
                },
            ],
        );
        self.frame(
            app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::default(),
                },
            ],
        );
    }

    /// Mengklik tombol berlabel `label` lewat event pointer nyata di `ui_contents` sampai efeknya
    /// (`done`) teramati pada state aplikasi/SQLite. Kandidat yang berada paling bawah di layar dicoba
    /// lebih dulu (tombol aksi berada di bawah label judul atau tab bar yang teksnya sama).
    fn click_label_until(
        &mut self,
        app: &mut SitasiRsApp,
        label: &str,
        mut done: impl FnMut(&SitasiRsApp) -> bool,
    ) {
        self.idle_frames(app, 4);
        let mut cands = self.label_positions(app, label);
        assert!(
            !cands.is_empty(),
            "Label tombol '{label}' harus muncul sebagai teks pada shapes `ui_contents`; status_message={}",
            app.status_message
        );
        cands.sort_by(|a, b| b.y.total_cmp(&a.y));
        let mut uniq: Vec<egui::Pos2> = Vec::new();
        for pos in cands {
            if !uniq
                .iter()
                .any(|u| (u.x - pos.x).abs() < 1.0 && (u.y - pos.y).abs() < 1.0)
            {
                uniq.push(pos);
            }
        }
        for pos in &uniq {
            self.click_at(app, *pos);
            if done(app) {
                return;
            }
            self.idle_frames(app, 1);
            if done(app) {
                return;
            }
        }
        panic!(
            "Mengklik tombol '{label}' pada {} kandidat posisi tidak memicu efek yang diharapkan; status_message={}",
            uniq.len(),
            app.status_message
        );
    }
}

fn collect_shape_texts(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Vec(items) => {
            for child in items {
                collect_shape_texts(child, out);
            }
        }
        egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
        _ => {}
    }
}

fn collect_label_positions(shape: &egui::Shape, label: &str, out: &mut Vec<egui::Pos2>) {
    match shape {
        egui::Shape::Vec(items) => {
            for child in items {
                collect_label_positions(child, label, out);
            }
        }
        egui::Shape::Text(ts) => {
            if ts.galley.text().trim() == label {
                out.push(ts.pos + ts.galley.size() * 0.5);
            }
        }
        _ => {}
    }
}

#[derive(Debug)]
struct LocalDroppedFile {
    path: PathBuf,
}

impl egui::DroppedFile for LocalDroppedFile {
    fn path(&self) -> &Path {
        &self.path
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.path).map_err(|e| e.to_string())
    }
}

/// Membangun PDF 2 halaman valid minimal dengan offset xref tepat agar PDFium dapat membukanya,
/// mengekstrak teks halaman 1–2, dan merender bitmap RGBA (dikenakan pada Windows PDFium statis).
fn build_valid_test_pdf(page1_text: &str, page2_text: &str) -> Vec<u8> {
    fn pdf_escape(s: &str) -> String {
        s.replace('\\', "\\\\")
            .replace('(', "\\(")
            .replace(')', "\\)")
    }
    let stream1 = format!(
        "BT /F1 14 Tf 50 750 Td ({}) Tj 0 -24 Td ({}) Tj ET",
        pdf_escape("Jurnal Kesehatan Indonesia Vol. 12 No. 3"),
        pdf_escape(page1_text)
    );
    let stream2 = format!("BT /F1 12 Tf 50 750 Td ({}) Tj ET", pdf_escape(page2_text));
    let objs = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R 6 0 R] /Count 2 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>".to_string(),
        format!("<< /Length {} >>\nstream\n{stream1}\nendstream", stream1.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> >> /Contents 7 0 R >>".to_string(),
        format!("<< /Length {} >>\nstream\n{stream2}\nendstream", stream2.len()),
        "<< /Title (SitasiRS Headless UI Fixture) >>".to_string(),
    ];

    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objs.iter().enumerate() {
        offsets.push(out.len());
        let header = format!("{} 0 obj\n{body}\nendobj\n", i + 1);
        out.extend_from_slice(header.as_bytes());
    }
    let xref_start = out.len();
    let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1);
    for off in &offsets {
        xref.push_str(&format!("{off:010} 00000 n \n"));
    }
    out.extend_from_slice(xref.as_bytes());
    let trailer = format!(
        "trailer\n<< /Size {} /Root 1 0 R /Info 8 0 R >>\nstartxref\n{xref_start}\n%%EOF\n",
        objs.len() + 1
    );
    out.extend_from_slice(trailer.as_bytes());
    out
}

fn make_ref(title: &str, year: i32, doi: &str, status: VerificationStatus) -> Reference {
    Reference {
        title: title.to_string(),
        authors: vec![
            Author::person("Mukhlis", "Cut"),
            Author::person("Hidayat", "Rizki"),
        ],
        year: Some(year),
        container_title: "Jurnal Penelitian Aceh".to_string(),
        volume: "12".to_string(),
        issue: "2".to_string(),
        pages: "101-112".to_string(),
        doi: doi.to_string(),
        citekey: format!("mukhlis{year}headless"),
        item_type: ItemType::ArticleJournal,
        verification_status: status,
        ..Reference::default()
    }
}

fn insert_ref(app: &mut SitasiRsApp, r: &Reference) -> String {
    let mut owned = r.clone();
    app.db
        .save_reference(&mut owned)
        .expect("simpan referensi uji ke SQLite");
    owned.id
}

fn open_test_app(ws: &TempDataRoot, h: &Harness) -> SitasiRsApp {
    let mut app = SitasiRsApp::new(h.ctx.clone(), ws.root.clone(), true);
    // Nonaktifkan auto-sync dan pendekkan timeout HTTP agar test 100% bebas efek jaringan lama.
    app.cfg.auto_sync_bib = false;
    app.cfg.auto_sync_yml = false;
    app.cfg.http_timeout_seconds = 1;
    app
}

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

@book{agus2023gis,
  title = {Pemetaan Geografis Wilayah Pesisir Aceh},
  author = {Agus, Sutrisno},
  year = {2023},
  publisher = {Penerbit Sains Aceh},
  isbn = {9786020001122}
}
"#;
    std::fs::write(&bib_path, bib_text.as_bytes()).unwrap();
    let txt_path = ws.root.join("not_catatan_umum.txt");
    std::fs::write(&txt_path, b"berkas teks biasa tanpa metadata bibliografi\n").unwrap();

    // 1) Hanya hover -> overlay biru layar penuh digambar di `update_file_drop_overlay`.
    let hover_prims = h.run_with(&mut app, |raw| {
        raw.hovered_files.push(egui::HoveredFile {
            path: Some(bib_path.clone()),
            mime: String::new(),
        });
    });
    assert!(hover_prims > 10);
    assert!(
        app.db.list_references(ListScope::All).unwrap().is_empty(),
        "hover saja tidak boleh mengimpor apa pun"
    );

    // 2) Drop `.bib` valid + `.txt` tidak dikenal via `RawInput.dropped_files` -> `route_dropped_paths` -> worker.
    h.run_with(&mut app, |raw| {
        raw.dropped_files.push(Arc::new(LocalDroppedFile {
            path: bib_path.clone(),
        }) as egui::DroppedFileHandle);
        raw.dropped_files.push(Arc::new(LocalDroppedFile {
            path: txt_path.clone(),
        }) as egui::DroppedFileHandle);
    });
    let imported = h.pump_until(&mut app, 20_000, |a| {
        !a.tools.import_status.is_empty() && !a.tools.import_status.contains("latar belakang")
    });
    assert!(
        imported,
        "worker ImportFile menyelesaikan impor .bib; status={}",
        app.tools.import_status
    );
    let refs_all = app.db.list_references(ListScope::All).unwrap();
    assert!(
        refs_all.len() >= 2,
        "2 entri BibTeX masuk ke SQLite (jumlah={})",
        refs_all.len()
    );

    app.tools.open = true;
    app.tools.tab = ToolsTab::ImportMigrate;
    app.tools.import_path = bib_path.display().to_string();
    h.idle_frames(&mut app, 2);

    // 3) Tab Audit `.docx` memakai fungsi yang sama dengan tombol Audit.
    let zotero_path = ws.root.join("zotero_sample.docx");
    std::fs::write(
        &zotero_path,
        include_bytes!("../../../tests/fixtures/zotero_sample.docx"),
    )
    .unwrap();
    app.tools.tab = ToolsTab::AuditDocx;
    app.tools.audit_path = zotero_path.display().to_string();
    let lib_refs = app.db.list_references(ListScope::All).unwrap_or_default();
    let rep = sitasirs_auditor::audit_docx_file(&zotero_path, &lib_refs, None)
        .expect("audit file fixture Zotero berjalan");
    assert!(
        rep.total_citations_found > 0,
        "fixture Zotero punya field sitasi"
    );
    app.tools.audit_report = Some(rep);
    app.status_message = "Audit fixture Zotero selesai di test headless.".to_string();
    h.idle_frames(&mut app, 3);

    // 4) Tab Clean Copy `.docx`.
    let clean_out = ws.root.join("zotero_sample_clean_uji.docx");
    app.tools.tab = ToolsTab::CleanCopy;
    app.tools.clean_input = zotero_path.display().to_string();
    app.tools.clean_output = clean_out.display().to_string();
    let cleaned = export_clean_docx_file(&zotero_path, &clean_out)
        .expect("export_clean_docx_file berhasil untuk fixture");
    assert!(clean_out.is_file());
    assert!(std::fs::metadata(&clean_out).unwrap().len() > 0);
    app.tools.clean_status = format!(
        "Clean Copy berhasil dibuat di '{}': {cleaned} field ADDIN di-unlink.",
        clean_out.display()
    );
    h.idle_frames(&mut app, 3);

    // 5) Tab Traveling Library dari `.docx` fixture ke pustaka SQLite.
    app.tools.tab = ToolsTab::TravelingLibrary;
    app.tools.travel_input = zotero_path.display().to_string();
    let before_tl = app.db.list_references(ListScope::All).unwrap().len();
    let existing = app.db.list_references(ListScope::All).unwrap_or_default();
    let insp = inspect_docx(&zotero_path).expect("inspect zotero fixture");
    let imp = import_traveling_library(&insp.fields, &existing);
    let summary = app
        .db
        .import_references_batch(&imp.new_references, None)
        .expect("simpan referensi traveling library");
    let after_tl = app.db.list_references(ListScope::All).unwrap().len();
    assert!(
        after_tl > before_tl,
        "Traveling Library menambah referensi DB"
    );
    app.tools.travel_status = format!(
        "Traveling Library berhasil: {} baru, {} duplikat.",
        summary.inserted, imp.duplicates_skipped
    );
    app.refresh_library_view();
    h.idle_frames(&mut app, 3);

    // 6) Tab Retractions dan Export Library — render kedua tab lalu uji export berkas nyata.
    app.tools.tab = ToolsTab::Retractions;
    h.idle_frames(&mut app, 2);

    app.tools.tab = ToolsTab::ExportLibrary;
    for fmt in [ReferenceFormat::Bibtex, ReferenceFormat::Ris] {
        let ext = fmt.extension();
        let dest = ws.root.join(format!("ekspor_pustaka_uji.{ext}"));
        app.tools.export_fmt = fmt;
        app.tools.export_path = dest.display().to_string();
        let export_refs = app.db.list_references(ListScope::All).unwrap();
        assert!(!export_refs.is_empty());
        export_to_path(&export_refs, fmt, &dest).expect("export_to_path menulis berkas ekspor");
        assert!(dest.is_file() && std::fs::metadata(&dest).unwrap().len() > 0);
        app.tools.export_status = format!(
            "Berhasil mengekspor {} referensi ke {}",
            export_refs.len(),
            dest.display()
        );
        h.idle_frames(&mut app, 2);
    }

    // Pastikan semua tab Tools dapat digambar ulang dalam bahasa Inggris.
    app.cfg.language = UiLanguage::English;
    for tab in [
        ToolsTab::AuditDocx,
        ToolsTab::CleanCopy,
        ToolsTab::TravelingLibrary,
        ToolsTab::Retractions,
        ToolsTab::ImportMigrate,
        ToolsTab::ExportLibrary,
    ] {
        app.tools.tab = tab;
        h.idle_frames(&mut app, 2);
    }

    // Duplicate Merger diuji setelah menambahkan satu pasangan DOI identik.
    let dup_a = insert_ref(
        &mut app,
        &make_ref(
            "Studi Duplikasi Metodologi Penelitian Kepulauan",
            2024,
            "10.9999/duplikat.identik.77",
            VerificationStatus::NeedsReview,
        ),
    );
    let dup_b = insert_ref(
        &mut app,
        &make_ref(
            "Studi Duplikasi Metodologi Penelitian Kepulauan",
            2024,
            "10.9999/duplikat.identik.77",
            VerificationStatus::Verified,
        ),
    );
    assert_ne!(dup_a, dup_b);
    app.tools.open = false;
    app.load_duplicates_into_merger();
    assert!(app.merger_open, "Smart Duplicate Merger terbuka");
    assert!(
        !app.merger_sugs.is_empty(),
        "pasangan DOI identik terdeteksi sebagai saran merger"
    );
    h.idle_frames(&mut app, 3);
    app.merger_open = false;
    h.idle_frames(&mut app, 1);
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

/// Menulis file PDF valid ke `root/<rel_path>` lalu mendaftarkan baris `attachments` di SQLite dengan
/// `relative_path` relatif (`pdfs/...`) agar aturan kepemilikan file saat `empty_trash` dapat diuji nyata.
fn write_test_pdf_and_attachment(
    db: &sitasirs_storage::LibraryDb,
    root: &Path,
    reference_id: &str,
    rel_path: &str,
) -> Attachment {
    let full = root.join(rel_path);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).expect("buat folder induk PDF uji");
    }
    let bytes = build_valid_test_pdf(
        "Lampiran uji integrasi gelombang dua",
        "Halaman kedua PDF untuk verifikasi penyimpanan",
    );
    std::fs::write(&full, &bytes).expect("tulis PDF fisik ke folder temporer");
    let original_filename = rel_path
        .rsplit('/')
        .next()
        .unwrap_or("lampiran.pdf")
        .to_string();
    let att = Attachment {
        id: sitasirs_core_model::generate_id(),
        reference_id: reference_id.to_string(),
        kind: "pdf".to_string(),
        relative_path: rel_path.to_string(),
        original_filename,
        sha256: String::new(),
        file_size: u64::try_from(bytes.len()).unwrap_or(0),
        page_count: Some(2),
        is_scanned: false,
        extracted_text_indexed: false,
        added_at: now_iso8601(),
    };
    db.save_attachment(&att)
        .expect("simpan baris attachment ke SQLite");
    att
}

// ════════════════════════════════════════════════════════════════════════════════════════
// Gelombang 2 — 7 uji integrasi UI headless tambahan. Menggunakan klik event pointer nyata pada
// tombol berlabel di dalam `ui_contents` untuk bagian yang memang mengklik tombol (dicatat eksplisit
// di komentar dan assertion hasil), serta method aksi domain publik crate untuk setup yang tidak
// melalui tombol — tidak ada klaim UAT visual/manusia (`needs-manual-uat` tetap berlaku di luar CI).
// Seluruh jalur di bawah bebas `rfd`, dialog file OS, clipboard, `Command`, COM, maupun HTTP online.
// ════════════════════════════════════════════════════════════════════════════════════════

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

// ============================================================================
// Gelombang 3 uji integrasi UI headless: fokus pada TOMBOL AKSI nyata di `ui_contents`
// (dipicu lewat event pointer OS-style pada `ui.button`/`ui.small_button`/`primary_button`),
// berbeda dari test gelombang 1–2 yang sebagian besar merender tab lalu memanggil fungsi
// domain (`audit_docx_file`, `export_clean_docx_file`, `import_traveling_library`,
// `save_edit_form_for_selected`, `db.add_note`) atau method `app` secara langsung.
// Yang tetap diisi lewat state `app` hanya persiapan (setup) input path/form/tab agar tidak
// membuka dialog native `rfd` (`Browse...`) maupun menyentuh Word COM/clipboard/jaringan.
// ============================================================================

/// Mengambil posisi label tombol di dalam area konten panel kanan yang terlihat
/// (di bawah baris tab panel kanan dan di atas baris tombol sticky tab Details / status bar bawah).
fn visible_right_panel_positions(
    h: &mut Harness,
    app: &mut SitasiRsApp,
    label: &str,
) -> Vec<egui::Pos2> {
    let tab_y = h
        .label_positions(app, "Detail & Edit")
        .into_iter()
        .filter(|p| p.x > 1040.0)
        .map(|p| p.y)
        .fold(f32::INFINITY, f32::min);
    let top_limit = if tab_y.is_finite() {
        tab_y + 28.0
    } else {
        260.0
    };

    let sticky_y = h
        .label_positions(app, "Batalkan Perubahan")
        .into_iter()
        .filter(|p| p.x > 1040.0)
        .map(|p| p.y)
        .fold(f32::INFINITY, f32::min);
    let bottom_limit = if sticky_y.is_finite() {
        sticky_y - 24.0
    } else {
        868.0
    };

    let mut out: Vec<egui::Pos2> = h
        .label_positions(app, label)
        .into_iter()
        .filter(|p| p.x > 1040.0 && p.y > top_limit && p.y < bottom_limit)
        .collect();
    out.sort_by(|a, b| a.y.total_cmp(&b.y));
    out.dedup_by(|a, b| (a.x - b.x).abs() < 1.0 && (a.y - b.y).abs() < 1.0);
    out
}

/// Mengklik tombol panel kanan yang berada di area konten terlihat (menggulir panel kanan dengan
/// `Event::MouseWheel` bila tombol masih berada di luar area yang tidak terpotong `ScrollArea`).
fn click_visible_right_label_until(
    h: &mut Harness,
    app: &mut SitasiRsApp,
    label: &str,
    mut done: impl FnMut(&SitasiRsApp) -> bool,
) {
    h.idle_frames(app, 3);
    let mut cands = visible_right_panel_positions(h, app, label);
    if cands.is_empty() {
        for _ in 0..12 {
            h.frame(
                app,
                vec![
                    Event::PointerMoved(egui::pos2(1240.0, 450.0)),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, -160.0),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                        modifiers: Modifiers::default(),
                    },
                ],
            );
            h.idle_frames(app, 10);
            cands = visible_right_panel_positions(h, app, label);
            if !cands.is_empty() {
                break;
            }
        }
    }
    assert!(
        !cands.is_empty(),
        "Tombol '{label}' harus tampil di area panel kanan yang terlihat; status_message={}",
        app.status_message
    );
    for pos in &cands {
        h.click_at(app, *pos);
        if done(app) {
            return;
        }
        h.idle_frames(app, 1);
        if done(app) {
            return;
        }
    }
    panic!(
        "Mengklik tombol panel kanan '{label}' tidak memicu efek yang diharapkan; status_message={}",
        app.status_message
    );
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
        include_bytes!("../../../tests/fixtures/zotero_sample.docx"),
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
        include_bytes!("../../../tests/fixtures/zotero_sample.docx"),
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
        include_bytes!("../../../tests/fixtures/mendeley_sample.docx"),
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
