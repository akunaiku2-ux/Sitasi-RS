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

mod dialogs;
mod import_export;
mod library;
mod navigation;
mod pdf;
mod render;
mod tools;
