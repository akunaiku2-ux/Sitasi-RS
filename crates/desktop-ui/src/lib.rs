//! `sitasirs_desktop_ui` — Aplikasi desktop SitasiRS (`egui`/`eframe`), layar 3-panel virtualisasi, modal
//! *Verify Metadata* side-by-side, *Quick Citation Picker* `Alt+M`, *PDF Reader* + catatan halaman,
//! *Smart Duplicate Merger*, *Audit `.docx`*, *Export Clean Copy*, *Auto-Sync*, dan CLI headless
//! `--version` / `--self-check` yang dapat diverifikasi di CI Windows.

pub mod theme;

mod actions;
mod app;
mod file_picker;
mod i18n;
mod icons;
mod logic;
mod state;
mod tray;
mod views_center;
mod views_dialogs;
mod views_extras;
mod views_left;
mod views_menu;
mod views_right;
mod widgets;
mod word_ops;
mod worker;

use std::path::{Path, PathBuf};

use sitasirs_core_model::{Author, DataLayout, Reference};
use sitasirs_csl_engine::{CitationInput, CslEngine};
use sitasirs_formats::{ReferenceFormat, export_references};
use sitasirs_storage::LibraryDb;

pub use app::SitasiRsApp;

#[derive(Debug, Clone)]
pub struct SelfCheckOutcome {
    pub success: bool,
    pub report_path: PathBuf,
    pub lines: Vec<String>,
}

/// Menjalankan uji mandiri headless (`--self-check`) tanpa membuka jendela `eframe`.
/// Memeriksa:
/// - Struktur direktori data portabel (`DataLayout::ensure_initialized`) dan penulisan berkas;
/// - SQLite (`LibraryDb::open` WAL) + indeks penuh teks **FTS5** (`search` menemukan token unik uji);
/// - Render CSL `hayagriva` gaya **APA** dan **IEEE** (`CslEngine::load` + `format_citation` + `format_bibliography`);
/// - Inisialisasi **PDFium** (`global_pdfium()` — statis di dalam exe pada Windows, `libpdfium.so` di Linux).
///
/// Hasil ditulis secara atomik ke `<data_root>/self-check-report.txt` (paling aman untuk smoke test CI Windows).
pub fn run_self_check(root: &Path, require_pdfium: bool) -> SelfCheckOutcome {
    let mut lines: Vec<String> = Vec::new();
    let layout = DataLayout::new(root);
    let mut all_ok = true;

    let layout_ok = layout.ensure_initialized().is_ok();
    if layout_ok {
        lines.push("Portable data directory: OK".to_string());
    } else {
        lines.push("Portable data directory: FAIL".to_string());
        all_ok = false;
    }

    let mut sqlite_ok = false;
    if layout_ok {
        match LibraryDb::open(&layout.root) {
            Ok(mut db) => {
                let mut probe = Reference {
                    title: "Uji Mandiri SitasiRS SitasiUnikTokenFTS5123".to_string(),
                    citekey: "selfchecktokenfts5123".to_string(),
                    year: Some(2026),
                    authors: vec![Author::person("Pemeriksa", "Otomatis")],
                    ..Reference::default()
                };
                let saved = db.save_reference(&mut probe);
                let found = saved.is_ok()
                    && db
                        .search("selfchecktokenfts5123", 5)
                        .map(|hits| hits.iter().any(|r| r.id == probe.id))
                        .unwrap_or(false);
                if found {
                    let _ = db.delete_reference_permanently(&probe.id);
                    sqlite_ok = true;
                }
                let _ = db.checkpoint_wal();
            }
            Err(e) => {
                lines.push(format!("SQLite detail error: {e}"));
            }
        }
    }
    if sqlite_ok {
        lines.push("SQLite FTS5: OK".to_string());
    } else {
        lines.push("SQLite FTS5: FAIL".to_string());
        all_ok = false;
    }

    let sample_refs = {
        let mut r = Reference {
            title: "Analisis Sistem Sitasi Otomatis di Perguruan Tinggi".to_string(),
            container_title: "Jurnal Komputasi Akademik".to_string(),
            volume: "9".to_string(),
            issue: "2".to_string(),
            pages: "101-118".to_string(),
            doi: "10.1234/jka.9.2".to_string(),
            year: Some(2025),
            citekey: "pemeriksa2025analisis".to_string(),
            ..Reference::default()
        };
        r.authors = vec![
            Author::person("Pemeriksa", "Rina"),
            Author::person("Hartono", "Budi"),
        ];
        vec![r]
    };

    let mut apa_ok = false;
    if let Ok(engine) = CslEngine::load("apa", None, "id-ID") {
        let ft = engine.format_citation(&[CitationInput::new(&sample_refs[0])]);
        let bib = engine.format_bibliography(&sample_refs);
        if ft.map(|t| !t.plain.trim().is_empty()).unwrap_or(false)
            && bib.map(|b| b.items.len() == 1).unwrap_or(false)
        {
            apa_ok = true;
        }
    }
    if apa_ok {
        lines.push("CSL APA: OK".to_string());
    } else {
        lines.push("CSL APA: FAIL".to_string());
        all_ok = false;
    }

    let mut ieee_ok = false;
    if let Ok(engine) = CslEngine::load("ieee", None, "en-US") {
        let ft = engine.format_citation(&[CitationInput::new(&sample_refs[0])]);
        let bib = engine.format_bibliography(&sample_refs);
        if ft.map(|t| !t.plain.trim().is_empty()).unwrap_or(false)
            && bib.map(|b| b.items.len() == 1).unwrap_or(false)
        {
            ieee_ok = true;
        }
    }
    if ieee_ok {
        lines.push("CSL IEEE: OK".to_string());
    } else {
        lines.push("CSL IEEE: FAIL".to_string());
        all_ok = false;
    }

    let pdfium_ok = sitasirs_pdf_pipeline::global_pdfium().is_ok();
    if pdfium_ok {
        lines.push("PDFium loaded: OK".to_string());
    } else {
        lines.push("PDFium loaded: FAIL".to_string());
        if require_pdfium {
            all_ok = false;
        }
    }

    let report_path = root.join("self-check-report.txt");
    let mut report_body = format!(
        "SitasiRS Self-Check Report (v{})\n",
        env!("CARGO_PKG_VERSION")
    );
    for l in &lines {
        report_body.push_str(l);
        report_body.push('\n');
    }
    report_body.push_str(&format!(
        "Status keseluruhan: {}\n",
        if all_ok { "LULUS" } else { "GAGAL" }
    ));
    if let Err(e) = sitasirs_core_model::atomic_write_text(&report_path, &report_body) {
        lines.push(format!("Gagal menulis self-check-report.txt: {e}"));
        all_ok = false;
    }

    SelfCheckOutcome {
        success: all_ok,
        report_path,
        lines,
    }
}

/// Filter teks lokal di memori (`title`, penulis lengkap, citekey, DOI termasuk URL penuh, tag, tahun, ISBN) —
/// cocok dipakai untuk penyaringan instan di UI. Mendukung query `https://doi.org/...` dan `doi:...`.
pub fn filter_references_local(refs: &[Reference], query: &str) -> Vec<Reference> {
    crate::logic::filter_references_by_query(refs, query)
}

/// Mengubah referensi menjadi preview BibTeX teks polos untuk panel kanan ("BibTeX / RIS").
pub fn preview_bibtex_for(r: &Reference) -> String {
    export_references(std::slice::from_ref(r), ReferenceFormat::Bibtex)
        .unwrap_or_else(|_| format!("Tidak dapat membentuk BibTeX untuk '{}'", r.title))
}

/// Preview RIS untuk panel kanan.
pub fn preview_ris_for(r: &Reference) -> String {
    export_references(std::slice::from_ref(r), ReferenceFormat::Ris)
        .unwrap_or_else(|_| "Tidak dapat membentuk RIS".to_string())
}

pub fn authors_short_text(r: &Reference) -> String {
    let auths: Vec<&Author> = r.authors_only();
    if auths.is_empty() {
        return "Tanpa penulis".to_string();
    }
    let first = auths[0].display_family();
    if auths.len() == 1 {
        first
    } else if auths.len() == 2 {
        format!("{} & {}", first, auths[1].display_family())
    } else {
        format!("{first} dkk.")
    }
}

/// Membuka `eframe` desktop dan menjalankan `SitasiRsApp`.
pub fn run_gui_app(data_root: PathBuf, is_portable: bool) -> Result<(), String> {
    let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
    run_gui_app_with_signal(data_root, is_portable, flag, slot)
}

/// Membuka `eframe` desktop dengan sinyal fokus lintas-instance (`SingleInstanceGuard`).
pub fn run_gui_app_with_signal(
    data_root: PathBuf,
    is_portable: bool,
    focus_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ui_ctx_slot: std::sync::Arc<std::sync::Mutex<Option<egui::Context>>>,
) -> Result<(), String> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_title("SitasiRS — Manajer Referensi & Sitasi")
            .with_inner_size(egui::vec2(1360.0, 860.0))
            .with_min_inner_size(egui::vec2(960.0, 640.0)),
        ..eframe::NativeOptions::default()
    };

    eframe::run_native(
        "SitasiRS",
        native_options,
        Box::new(move |cc| {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "JetBrainsMono".to_string(),
                std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                    "../../../assets/fonts/JetBrainsMono-Regular.ttf"
                ))),
            );
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "JetBrainsMono".to_string());
            cc.egui_ctx.set_fonts(fonts);
            if let Ok(mut guard) = ui_ctx_slot.lock() {
                *guard = Some(cc.egui_ctx.clone());
            }
            let mut app = SitasiRsApp::try_new(
                cc.egui_ctx.clone(),
                data_root.clone(),
                is_portable,
            )?;
            app.external_focus_flag = Some(focus_flag);
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod headless_ui_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use sitasirs_core_model::Theme as CoreTheme;

    fn rel_lum(c: egui::Color32) -> f32 {
        fn lin(u: u8) -> f32 {
            let f = f32::from(u) / 255.0;
            if f <= 0.03928 {
                f / 12.92
            } else {
                ((f + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }

    fn contrast_ratio(a: egui::Color32, b: egui::Color32) -> f32 {
        let la = rel_lum(a);
        let lb = rel_lum(b);
        let hi = if la > lb { la } else { lb };
        let lo = if la < lb { la } else { lb };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn theme_colors_meet_wcag_aa_for_text_and_backgrounds() {
        for th in [CoreTheme::Light, CoreTheme::Dark, CoreTheme::Sepia] {
            let p = theme::palette_for(th);
            assert_eq!(
                theme::palette_for(CoreTheme::Sepia).bg_main,
                theme::hex_color(0xF7F3E8)
            );
            assert!(
                contrast_ratio(p.text_main, p.bg_main) >= 4.5,
                "text/bg {th:?}"
            );
            assert!(
                contrast_ratio(p.text_secondary, p.bg_main) >= 4.5,
                "text2/bg {th:?}"
            );
            assert!(
                contrast_ratio(p.text_secondary, p.bg_sidebar) >= 4.5,
                "text2/sidebar {th:?}"
            );
            assert!(
                contrast_ratio(p.accent, p.bg_main) >= 4.5,
                "accent/bg {th:?}"
            );
        }
    }

    #[test]
    fn self_check_core_runs_headless_without_crashing() {
        let root = std::env::temp_dir().join(format!(
            "sitasirs_selfcheck_test_{}_{}",
            std::process::id(),
            sitasirs_core_model::generate_short_id()
        ));
        let out = run_self_check(&root, false);
        assert!(
            out.report_path.exists(),
            "file report harus dibuat di data_root"
        );
        let body = std::fs::read_to_string(&out.report_path).unwrap_or_default();
        assert!(body.contains("SQLite FTS5: OK"), "report: {body}");
        assert!(body.contains("CSL APA: OK"));
        assert!(body.contains("CSL IEEE: OK"));
        assert!(out.success);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn local_filter_and_bibtex_preview_work_without_ui() {
        let r = Reference {
            title: "Epidemiologi Penyakit Tropis di Aceh".to_string(),
            doi: "10.7777/epi.2023".to_string(),
            authors: vec![Author::person("Syahputra", "Rizal")],
            citekey: "syahputra2023epi".to_string(),
            year: Some(2023),
            ..Reference::default()
        };
        let all = vec![r];
        assert_eq!(filter_references_local(&all, "syahputra aceh").len(), 1);
        assert_eq!(filter_references_local(&all, "antartika").len(), 0);
        assert!(preview_bibtex_for(&all[0]).contains('@'));
    }

    #[test]
    fn traveling_library_from_zotero_fixture_imports_itemdata_references() {
        use sitasirs_word_protocol::{import_traveling_library, inspect_docx};
        let root = std::env::temp_dir().join(format!(
            "sitasirs_tl_fixture_{}_{}",
            std::process::id(),
            sitasirs_core_model::generate_short_id()
        ));
        std::fs::create_dir_all(&root).expect("mkdir temp tl");
        let docx_path = root.join("zotero_sample.docx");
        std::fs::write(
            &docx_path,
            include_bytes!("../../../tests/fixtures/zotero_sample.docx"),
        )
        .expect("write fixture");
        let insp = inspect_docx(&docx_path).expect("inspect zotero fixture");
        let res = import_traveling_library(&insp.fields, &[]);
        assert!(
            !res.new_references.is_empty(),
            "Zotero fixture CSL_CITATION harus membawa itemData di traveling library"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn word_ops_insert_and_refresh_via_mock_document_and_citations_schema() {
        use crate::state::PickerMode;
        use crate::word_ops::{insert_citations_in_port, refresh_bib_in_port};
        use sitasirs_core_model::ItemType;
        use sitasirs_word_protocol::{MockDocument, WD_FIELD_ADDIN, WordDocumentPort};

        let mut r = Reference {
            title: "Metaanalisis Pengobatan Hipertensi Nelayan".to_string(),
            container_title: "Jurnal Medis Nusantara".to_string(),
            volume: "11".to_string(),
            pages: "201-214".to_string(),
            year: Some(2023),
            item_type: ItemType::ArticleJournal,
            authors: vec![Author::person("Hidayat", "Rizki")],
            citekey: "hidayat2023meta".to_string(),
            ..Reference::default()
        };
        r.doi = "10.3210/jmn.11.2".to_string();
        let engine =
            sitasirs_csl_engine::CslEngine::load("apa", None, "id-ID").expect("load apa csl");
        let mut mock = MockDocument::new("Dokumen_Uji_SitasiRS.docx", &["Penelitian ini merujuk "]);
        mock.is_foreground_winword = true;
        let plain = insert_citations_in_port(
            &mut mock,
            &engine,
            std::slice::from_ref(&r),
            PickerMode::Normal,
            "",
            "",
            "",
        )
        .expect("insert citation in mock");
        assert!(
            plain.contains("2023"),
            "in-text citation contains year: {plain}"
        );
        let fields = mock.list_fields().expect("list fields");
        assert_eq!(fields.len(), 2, "1 field sitasi + 1 field daftar pustaka");
        assert!(fields.iter().all(|f| f.field_type == WD_FIELD_ADDIN));
        assert!(fields.iter().any(|f| f.code.contains("ADDIN CSL_CITATION")));
        assert!(fields.iter().any(|f| f.code.contains("CSL_BIBLIOGRAPHY")));
        let (_c, bib_count) = refresh_bib_in_port(&mut mock, &engine).expect("refresh bib");
        assert_eq!(bib_count, 1);
    }

    #[test]
    fn local_filter_handles_ten_thousand_references_cleanly() {
        let fixture: Vec<Reference> = (0..10_000_u32)
            .map(|i| {
                let mut r = Reference {
                    title: format!("Kajian Epidemiologi Penyakit Tropis Seri {i}"),
                    year: Some(2010 + i32::try_from(i % 16).unwrap_or(0)),
                    authors: vec![Author::person(&format!("Keluarga{}", i % 97), "Peneliti")],
                    ..Reference::default()
                };
                r.citekey = format!("keluarga{}-seri", i % 97);
                r
            })
            .collect();
        let hits = filter_references_local(&fixture, "epidemiologi keluarga42");
        assert!(!hits.is_empty());
        assert!(hits.iter().all(|r| r.title.contains("Seri")));
        let expected = (0..10_000_u32).filter(|i| i % 97 == 42).count();
        assert_eq!(hits.len(), expected);
        assert_eq!(filter_references_local(&fixture, "").len(), 10_000);
    }
}
