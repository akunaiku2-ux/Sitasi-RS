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
    Author, ItemType, Note, Reference, RetractionStatus, SmartFilter, Theme, UiLanguage,
    VerificationStatus, now_iso8601,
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

    fn run_with(
        &mut self,
        app: &mut SitasiRsApp,
        customize: impl FnOnce(&mut egui::RawInput),
    ) -> usize {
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
        let mut input = egui::RawInput {
            screen_rect: Some(screen),
            viewports,
            time: Some(self.time),
            focused: true,
            ..egui::RawInput::default()
        };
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
                n > 50,
                "frame utama dwibahasa {lang:?} {theme:?} menggambar penuh"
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
