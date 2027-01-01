//! Implementasi aksi bersama aplikasi (dipakai menu bar, toolbar utama, pintasan keyboard,
//! tombol kontekstual pada baris, dan panel kanan) — seluruhnya memanggil fungsionalitas nyata aplikasi.

use std::path::PathBuf;

use sitasirs_core_model::{ReadingStatus, Reference, RetractionStatus, Theme, save_config};
use sitasirs_csl_engine::CslEngine;
use sitasirs_formats::{ReferenceFormat, export_to_path};
use sitasirs_storage::ListScope;

use crate::app::SitasiRsApp;
use crate::file_picker::{pick_file, pick_files, pick_save_file, supports_native_dialog};
use crate::i18n::tr;
use crate::logic::{is_biblio_path, is_pdf_path};
use crate::state::{EditForm, NavSelection, PickerMode, StatusFilter, ToolsTab};
use crate::word_ops::{BridgeWordTarget, insert_citations_in_port, refresh_bib_in_port};
use crate::worker::WorkerJob;

impl SitasiRsApp {
    pub(crate) fn navigate_to(&mut self, nav: NavSelection) {
        self.nav = nav;
        self.filter_dirty = true;
        self.reload_scope_refs();
        self.recompute_visible();
    }

    pub(crate) fn current_nav_title(&self) -> String {
        match &self.nav {
            NavSelection::All => "Semua Referensi".to_string(),
            NavSelection::Collection(cid) => self
                .collections
                .iter()
                .find(|c| &c.id == cid)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Koleksi".to_string()),
            NavSelection::Unfiled => "Belum Dikoleksikan".to_string(),
            NavSelection::Recent => "Terakhir Ditambahkan".to_string(),
            NavSelection::Trash => "Sampah".to_string(),
            NavSelection::Tag(tag) => format!("Tag: {tag}"),
            NavSelection::Retractions => "Retraksi & Peringatan".to_string(),
            NavSelection::Smart(sid) => self
                .smart_folders
                .iter()
                .find(|sf| &sf.id == sid)
                .map(|sf| sf.name.clone())
                .unwrap_or_else(|| "Smart Folder".to_string()),
        }
    }

    pub(crate) fn current_nav_icon(&self) -> crate::icons::IconKind {
        match &self.nav {
            NavSelection::All => crate::icons::IconKind::Library,
            NavSelection::Collection(_) => crate::icons::IconKind::FolderOpen,
            NavSelection::Unfiled => crate::icons::IconKind::Inbox,
            NavSelection::Recent => crate::icons::IconKind::Clock,
            NavSelection::Trash => crate::icons::IconKind::Trash,
            NavSelection::Tag(_) => crate::icons::IconKind::Tag,
            NavSelection::Retractions => crate::icons::IconKind::ShieldAlert,
            NavSelection::Smart(_) => crate::icons::IconKind::Filter,
        }
    }

    pub(crate) fn has_active_filters(&self) -> bool {
        !self.search_query.trim().is_empty() || self.status_filter != StatusFilter::All
    }

    /// Mereset penyaring dan mengarahkan ke koleksi tempat `ref_id` benar-benar berada agar item
    /// baru tidak pernah tersembunyi karena filter koleksi/tag/status/query lama.
    pub(crate) fn reveal_added_item(&mut self, ref_id: &str, preferred_col: Option<String>) {
        self.search_query.clear();
        self.status_filter = StatusFilter::All;
        self.checked_ids.clear();

        let col_target = preferred_col.or_else(|| {
            self.db
                .reference_collection_ids(ref_id)
                .ok()
                .and_then(|ids| ids.into_iter().next())
        });
        self.nav = match col_target {
            Some(cid) => {
                self.expand_collection_ancestors(&cid);
                self.expanded_collection_ids.insert(cid.clone());
                NavSelection::Collection(cid)
            }
            None => NavSelection::All,
        };
        self.filter_dirty = true;
        self.refresh_library_view();
        if !self.visible_refs.iter().any(|r| r.id == ref_id)
            && !matches!(self.nav, NavSelection::All)
        {
            self.nav = NavSelection::All;
            self.refresh_library_view();
        }
        self.select_reference(Some(ref_id.to_string()));
        self.checked_ids.insert(ref_id.to_string());
        if let Some(idx) = self.visible_refs.iter().position(|r| r.id == ref_id) {
            self.pending_scroll_row = Some(idx);
            self.sel_anchor = Some(idx);
        }
    }

    pub(crate) fn expand_collection_ancestors(&mut self, cid: &str) {
        let mut cur = self
            .collections
            .iter()
            .find(|c| c.id == cid)
            .and_then(|c| c.parent_id.clone());
        let mut guard = 0;
        while let Some(pid) = cur {
            guard += 1;
            if guard > 64 {
                break;
            }
            self.expanded_collection_ids.insert(pid.clone());
            cur = self
                .collections
                .iter()
                .find(|c| c.id == pid)
                .and_then(|c| c.parent_id.clone());
        }
    }

    pub(crate) fn reset_filters(&mut self) {
        self.search_query.clear();
        self.status_filter = StatusFilter::All;
        self.filter_dirty = true;
        self.recompute_visible();
    }

    pub(crate) fn open_manual_add_window(&mut self) {
        self.manual_form = EditForm::blank();
        self.manual_add_open = true;
    }

    pub(crate) fn open_quick_add_modal(&mut self, target_col: Option<String>) {
        self.quick_add_target_col = target_col.or_else(|| self.target_collection_for_insert());
        self.quick_add_dialog_open = true;
        self.focus_quick_add_requested = true;
    }

    pub(crate) fn open_new_collection_dialog(&mut self, parent: Option<String>) {
        self.new_collection_name.clear();
        self.new_collection_parent = parent;
        self.new_collection_dialog_open = true;
    }

    pub(crate) fn create_new_collection(&mut self) {
        let name = self.new_collection_name.trim().to_string();
        if name.is_empty() {
            self.status_message =
                tr(self.cfg.language, "Nama koleksi tidak boleh kosong.").to_string();
            return;
        }
        match self
            .db
            .create_collection(&name, self.new_collection_parent.as_deref())
        {
            Ok(col) => {
                self.expanded_collection_ids.insert(col.id.clone());
                if let Some(pid) = &self.new_collection_parent {
                    self.expanded_collection_ids.insert(pid.clone());
                }
                self.status_message = format!(
                    "{} '{name}'.",
                    tr(self.cfg.language, "Koleksi berhasil dibuat:")
                );
                self.new_collection_name.clear();
                self.new_collection_dialog_open = false;
                self.new_collection_parent = None;
                self.refresh_sidebar();
                self.navigate_to(NavSelection::Collection(col.id));
            }
            Err(e) => {
                self.status_message = format!(
                    "{} '{name}': {e}",
                    tr(self.cfg.language, "Gagal membuat koleksi:")
                );
            }
        }
    }

    pub(crate) fn commit_rename_collection(&mut self) {
        let Some(id) = self.rename_collection_id.clone() else {
            self.rename_collection_open = false;
            return;
        };
        let name = self.rename_collection_input.trim().to_string();
        if name.is_empty() {
            self.status_message =
                tr(self.cfg.language, "Nama koleksi tidak boleh kosong.").to_string();
            return;
        }
        match self.db.rename_collection(&id, &name) {
            Ok(()) => {
                self.status_message = format!(
                    "{} '{name}'.",
                    tr(self.cfg.language, "Koleksi diganti nama menjadi:")
                );
                self.rename_collection_open = false;
                self.rename_collection_id = None;
                self.refresh_sidebar();
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal mengganti nama koleksi:")
                );
            }
        }
    }

    /// Menghapus koleksi saja. Referensi TIDAK dihapus; anak di-reparent oleh `delete_collection`.
    pub(crate) fn execute_delete_collection(&mut self, cid: &str) {
        let col_name = self
            .collections
            .iter()
            .find(|c| c.id == cid)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| cid.to_string());
        match self.db.delete_collection(cid) {
            Ok(()) => {
                self.status_message = format!(
                    "Koleksi '{col_name}' dihapus. Semua referensi di dalamnya tetap aman di pustaka."
                );
                if matches!(&self.nav, NavSelection::Collection(active) if active == cid) {
                    self.navigate_to(NavSelection::All);
                }
                self.delete_collection_confirm = None;
                self.refresh_library_view();
            }
            Err(e) => {
                self.status_message = format!(
                    "{} '{col_name}': {e}",
                    tr(self.cfg.language, "Gagal menghapus koleksi:")
                );
            }
        }
    }

    pub(crate) fn action_ids(&self) -> Vec<String> {
        let visible_ids: Vec<String> = self.visible_refs.iter().map(|r| r.id.clone()).collect();
        crate::logic::resolve_action_ids(
            &visible_ids,
            &self.checked_ids,
            self.selected_id.as_deref(),
        )
    }

    pub(crate) fn collect_refs_by_ids(&self, ids: &[String]) -> Vec<Reference> {
        let mut out = Vec::new();
        for id in ids {
            if let Ok(Some(r)) = self.db.get_reference(id) {
                out.push(r);
            }
        }
        out
    }

    pub(crate) fn action_references(&self) -> Vec<Reference> {
        let mut refs = self.collect_refs_by_ids(&self.action_ids());
        if refs.is_empty() {
            if let Some(r) = &self.selected_ref {
                refs.push(r.clone());
            }
        }
        refs
    }

    pub(crate) fn copy_citation_to_clipboard(&mut self, ctx: &egui::Context) {
        let refs = self.action_references();
        self.copy_refs_citation_to_clipboard(ctx, refs);
    }

    pub(crate) fn copy_refs_citation_to_clipboard(
        &mut self,
        ctx: &egui::Context,
        refs: Vec<Reference>,
    ) {
        if refs.is_empty() {
            self.status_message = tr(
                self.cfg.language,
                "Pilih minimal satu referensi untuk menyalin sitasi.",
            )
            .to_string();
            return;
        }
        match CslEngine::load(
            &self.cfg.csl_style_id,
            Some(self.layout.csl_styles_dir().as_path()),
            &self.cfg.csl_locale,
        ) {
            Ok(engine) => match engine.format_bibliography(&refs) {
                Ok(b) => {
                    let text = b
                        .items
                        .iter()
                        .map(|it| it.plain.as_str())
                        .collect::<Vec<_>>()
                        .join("\n\n");
                    ctx.copy_text(text);
                    self.status_message = format!(
                        "Sitasi {} referensi (gaya {}) disalin ke papan klip.",
                        refs.len(),
                        self.preview_kind_label()
                    );
                }
                Err(e) => {
                    self.status_message =
                        format!("{} {e}", tr(self.cfg.language, "Gagal memformat sitasi:"));
                }
            },
            Err(e) => {
                self.status_message =
                    format!("{} {e}", tr(self.cfg.language, "Gagal memuat gaya CSL:"));
            }
        }
    }

    pub(crate) fn copy_doi_list_to_clipboard(&mut self, ctx: &egui::Context) {
        let refs = self.action_references();
        self.copy_refs_doi_to_clipboard(ctx, refs);
    }

    pub(crate) fn copy_refs_doi_to_clipboard(&mut self, ctx: &egui::Context, refs: Vec<Reference>) {
        let dois: Vec<String> = refs
            .iter()
            .map(|r| r.doi.trim())
            .filter(|d| !d.is_empty())
            .map(str::to_string)
            .collect();
        if dois.is_empty() {
            self.status_message =
                tr(self.cfg.language, "Referensi terpilih tidak memiliki DOI.").to_string();
            return;
        }
        ctx.copy_text(dois.join("\n"));
        self.status_message = format!(
            "{} {}",
            dois.len(),
            tr(self.cfg.language, "DOI disalin ke papan klip.")
        );
    }

    pub(crate) fn open_selected_doi_in_browser(&mut self, ctx: &egui::Context) {
        let refs = self.action_references();
        self.open_refs_url_in_browser(ctx, refs);
    }

    pub(crate) fn open_refs_url_in_browser(&mut self, ctx: &egui::Context, refs: Vec<Reference>) {
        if let Some(first) = refs.first() {
            let doi = first.doi.trim();
            let url = if doi.is_empty() {
                first.url.trim().to_string()
            } else {
                format!("https://doi.org/{doi}")
            };
            if url.is_empty() {
                self.status_message =
                    "Referensi terpilih tidak memiliki DOI maupun URL artikel.".to_string();
                return;
            }
            ctx.open_url(egui::OpenUrl::new_tab(url.clone()));
            self.status_message =
                format!("{} {url}", tr(self.cfg.language, "Membuka di peramban:"));
        } else {
            self.status_message =
                tr(self.cfg.language, "Pilih referensi terlebih dahulu.").to_string();
        }
    }

    pub(crate) fn export_ids_to_file(&mut self, ids: &[String], fmt: ReferenceFormat) {
        let refs = self.collect_refs_by_ids(ids);
        self.export_refs_to_dialog(&refs, fmt, "referensi-terpilih");
    }

    pub(crate) fn export_filtered_to_file(&mut self, fmt: ReferenceFormat) {
        let ids: Vec<String> = self.visible_refs.iter().map(|r| r.id.clone()).collect();
        self.export_ids_to_file(&ids, fmt);
    }

    pub(crate) fn export_all_library_to_file(&mut self, fmt: ReferenceFormat) {
        let ids: Vec<String> = self
            .db
            .list_references(ListScope::All)
            .unwrap_or_default()
            .into_iter()
            .map(|r| r.id)
            .collect();
        self.export_ids_to_file(&ids, fmt);
    }

    fn export_refs_to_dialog(
        &mut self,
        refs: &[Reference],
        fmt: ReferenceFormat,
        default_stem: &str,
    ) {
        if refs.is_empty() {
            self.status_message =
                tr(self.cfg.language, "Tidak ada referensi untuk diekspor.").to_string();
            return;
        }
        let ext = fmt.extension();
        if supports_native_dialog() {
            let Some(path) = pick_save_file(
                &format!("Ekspor {} referensi", refs.len()),
                fmt.label(),
                ext,
            ) else {
                self.status_message =
                    tr(self.cfg.language, "Ekspor dibatalkan oleh pengguna.").to_string();
                return;
            };
            match export_to_path(refs, fmt, &path) {
                Ok(()) => {
                    self.status_message = format!(
                        "Berhasil mengekspor {} referensi ({}). Berkas tersimpan.",
                        refs.len(),
                        fmt.label()
                    );
                    self.tools.export_status = format!(
                        "{} {}",
                        tr(self.cfg.language, "File tersimpan di:"),
                        path.display()
                    );
                }
                Err(e) => {
                    self.status_message = format!(
                        "{} {}: {e}",
                        tr(self.cfg.language, "Gagal mengekspor ke"),
                        path.display()
                    );
                }
            }
        } else {
            let dir = self.layout.exports_dir();
            let _ = std::fs::create_dir_all(&dir);
            let file_name = format!("{default_stem}.{ext}");
            let dest = dir.join(&file_name);
            match export_to_path(refs, fmt, &dest) {
                Ok(()) => {
                    self.status_message = format!(
                        "Ekspor berhasil: {} referensi tersimpan ke {} ({}).",
                        refs.len(),
                        dest.display(),
                        fmt.label()
                    );
                    self.tools.export_path = dest.display().to_string();
                    self.tools.export_status = self.status_message.clone();
                }
                Err(e) => {
                    self.status_message = format!(
                        "{} {}: {e}",
                        tr(self.cfg.language, "Gagal mengekspor ke"),
                        dest.display()
                    );
                }
            }
        }
    }

    pub(crate) fn export_backup_json(&mut self) {
        let default_name = format!("sitasirs-backup-{}.json", now_date_slug());
        let dest = if supports_native_dialog() {
            crate::file_picker::save_file("Simpan Cadangan Pustaka (JSON)", &default_name)
        } else {
            let dir = self.data_root.join("backups");
            let _ = std::fs::create_dir_all(&dir);
            Some(dir.join(default_name))
        };
        let Some(path) = dest else {
            self.status_message =
                tr(self.cfg.language, "Pembuatan cadangan dibatalkan.").to_string();
            return;
        };
        match self.db.write_backup_to_file(&path) {
            Ok(()) => {
                self.status_message =
                    format!("Cadangan pustaka berhasil disimpan ke {}", path.display());
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {}: {e}",
                    tr(self.cfg.language, "Gagal membuat cadangan ke"),
                    path.display()
                );
            }
        }
    }

    pub(crate) fn restore_backup_from_picker(&mut self) {
        if !supports_native_dialog() {
            self.status_message = tr(
                self.cfg.language,
                "Pemulihan cadangan lewat pemilih file tersedia di Windows. Anda juga dapat membuka Tools > Impor untuk jalur berkas.",
            )
            .to_string();
            return;
        }
        let Some(p) = pick_file(
            "Pilih berkas cadangan SitasiRS",
            "Cadangan JSON SitasiRS",
            &["json"],
        ) else {
            return;
        };
        match std::fs::read_to_string(&p) {
            Ok(text) => match self.db.import_backup_json(&text, false) {
                Ok(n) => {
                    self.status_message = format!(
                        "Pemulihan cadangan selesai: {n} entri dipulihkan/digabungkan ke pustaka (tanpa menghapus data lama)."
                    );
                    self.navigate_to(NavSelection::All);
                    self.refresh_library_view();
                }
                Err(e) => {
                    self.status_message = format!(
                        "{} {e}",
                        tr(self.cfg.language, "Gagal memulihkan cadangan:")
                    );
                }
            },
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal membaca file cadangan:")
                );
            }
        }
    }

    pub(crate) fn import_reference_file(&mut self, p: PathBuf) {
        self.tools.import_status = format!(
            "{} '{}'...",
            tr(self.cfg.language, "Mengimpor di latar belakang:"),
            p.display()
        );
        self.status_message = format!(
            "{} '{}'...",
            tr(self.cfg.language, "Mengimpor berkas referensi:"),
            p.display()
        );
        self.worker.submit(WorkerJob::ImportFile { path: p });
    }

    pub(crate) fn open_import_reference_picker(&mut self) {
        if supports_native_dialog() {
            if let Some(p) = pick_file(
                "Impor berkas referensi",
                "File Referensi (BibTeX, RIS, EndNote, MEDLINE, CSL-JSON, YAML)",
                &["bib", "ris", "enw", "nbib", "json", "yml", "yaml"],
            ) {
                self.import_reference_file(p);
            }
        } else {
            self.tools.import_path.clear();
            self.tools.tab = ToolsTab::ImportMigrate;
            self.tools.open = true;
            self.tools.import_status = tr(
                self.cfg.language,
                "Ketik atau tempel path file .bib/.ris/.enw/.nbib/.json/.yml di kolom path lalu klik 'Impor Berkas' (atau seret & letakkan berkas langsung ke jendela SitasiRS).",
            )
            .to_string();
        }
    }

    pub(crate) fn open_import_pdf_picker(&mut self) {
        if supports_native_dialog() {
            let paths = pick_files("Impor satu atau beberapa PDF", "Dokumen PDF", &["pdf"]);
            if !paths.is_empty() {
                self.enqueue_pdf_paths(&paths);
            }
        } else {
            self.tools.import_path.clear();
            self.tools.tab = ToolsTab::ImportMigrate;
            self.tools.open = true;
            self.tools.import_status = tr(
                self.cfg.language,
                "Ketik/tempel path file .pdf lalu klik 'Impor Berkas', atau seret & letakkan file PDF langsung ke jendela SitasiRS.",
            )
            .to_string();
        }
    }

    pub(crate) fn enqueue_pdf_paths(&mut self, paths: &[PathBuf]) {
        let mut added = 0_usize;
        for p in paths {
            if !is_pdf_path(p) {
                continue;
            }
            if !self.pdf_import_queue.contains(p) {
                self.pdf_import_queue.push_back(p.clone());
                added += 1;
            }
        }
        if added > 0 {
            self.status_message = format!(
                "{added} PDF masuk antrean. SitasiRS menganalisis satu per satu agar Anda dapat meninjau metadata-nya."
            );
        }
        self.pump_pdf_import_queue();
    }

    pub(crate) fn pump_pdf_import_queue(&mut self) {
        while let Some(next) = self.pdf_import_queue.front().cloned() {
            if self.pdf_analyze_in_flight || self.verify.open {
                // Antrean tidak boleh macet tanpa penjelasan (audit U-P2-12): beri tahu sekali
                // per periode jeda, bukan setiap frame.
                if !self.pdf_queue_pause_reported {
                    self.pdf_queue_pause_reported = true;
                    let sisa = self.pdf_import_queue.len();
                    self.status_message = if self.verify.open {
                        format!(
                            "{} ({sisa} berkas menunggu).",
                            tr(
                                self.cfg.language,
                                "Antrean impor dijeda: dialog verifikasi terbuka"
                            )
                        )
                    } else {
                        format!(
                            "{} ({sisa} berkas menunggu).",
                            tr(
                                self.cfg.language,
                                "Antrean impor dijeda: analisis PDF masih berjalan"
                            )
                        )
                    };
                    self.status_message_at = std::time::Instant::now();
                }
                break;
            }
            self.pdf_queue_pause_reported = false;
            self.pdf_import_queue.pop_front();
            self.submit_pdf_import(next);
        }
    }

    pub(crate) fn route_dropped_paths(&mut self, paths: Vec<PathBuf>) {
        let mut pdfs = Vec::new();
        let mut bibs = Vec::new();
        let mut skipped = 0_usize;
        for p in paths {
            if is_pdf_path(&p) {
                pdfs.push(p);
            } else if is_biblio_path(&p) {
                bibs.push(p);
            } else {
                skipped += 1;
            }
        }
        for b in bibs {
            self.import_reference_file(b);
        }
        if !pdfs.is_empty() {
            self.enqueue_pdf_paths(&pdfs);
        }
        if skipped > 0 {
            self.status_message = format!(
                "{skipped} berkas dilewati (format tidak dikenal). Dukung: .pdf, .bib, .ris, .enw, .nbib, .json, .yml, .yaml."
            );
        }
    }

    pub(crate) fn update_file_drop_overlay(&mut self, ctx: &egui::Context) {
        let hovered = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if hovered {
            let pal = crate::theme::palette_for(self.cfg.theme);
            let bg = pal.bg_main;
            let mut tint = egui::Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), 222);
            tint = crate::widgets::mix_color(tint, pal.accent, 0.07);
            let screen = ctx.content_rect();
            egui::Area::new(egui::Id::unique("sitasi_drop_overlay"))
                .order(egui::Order::Foreground)
                .interactable(false)
                .show(ctx, |ui| {
                    let r = screen;
                    ui.painter().rect_filled(r, 0.0, tint);
                    ui.painter().rect_stroke(
                        r.shrink(6.0),
                        6_u8,
                        egui::Stroke::new(2.5, pal.accent),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        "Lepaskan file di sini — PDF dianalisis otomatis, BibTeX/RIS langsung diimpor",
                        egui::FontId::proportional(15.0),
                        pal.text_main,
                    );
                });
        }
        if !dropped.is_empty() {
            self.route_dropped_paths(dropped);
        }
    }

    pub(crate) fn insert_refs_into_word(&mut self, refs: &[Reference]) {
        if refs.is_empty() {
            self.status_message =
                "Pilih minimal satu referensi untuk disisipkan ke Microsoft Word.".to_string();
            return;
        }
        let style = self.cfg.csl_style_id.clone();
        let loc = self.cfg.csl_locale.clone();
        let custom = self.layout.csl_styles_dir();
        match CslEngine::load(&style, Some(custom.as_path()), &loc) {
            Ok(engine) => {
                let mut target = BridgeWordTarget {
                    bridge: &mut self.word_bridge,
                };
                match insert_citations_in_port(
                    &mut target,
                    &engine,
                    refs,
                    PickerMode::Normal,
                    "",
                    "",
                    "",
                ) {
                    Ok(cit) => {
                        self.status_message = format!(
                            "Sitasi {} referensi berhasil dimasukkan ke dokumen Word: {}",
                            refs.len(),
                            cit
                        );
                    }
                    Err(e) => {
                        self.status_message = format!(
                            "Sisip ke Word gagal: {e} — pastikan Microsoft Word sedang terbuka dan kursor berada di dokumen."
                        );
                    }
                }
            }
            Err(e) => {
                self.status_message = format!(
                    "{} '{style}': {e}",
                    tr(self.cfg.language, "Gagal memuat gaya CSL:")
                );
            }
        }
    }

    pub(crate) fn insert_selected_into_word(&mut self) {
        let refs = self.action_references();
        self.insert_refs_into_word(&refs);
    }

    pub(crate) fn refresh_word_bibliography(&mut self) {
        let style = self.cfg.csl_style_id.clone();
        let loc = self.cfg.csl_locale.clone();
        let custom = self.layout.csl_styles_dir();
        match CslEngine::load(&style, Some(custom.as_path()), &loc) {
            Ok(engine) => {
                let mut target = BridgeWordTarget {
                    bridge: &mut self.word_bridge,
                };
                match refresh_bib_in_port(&mut target, &engine) {
                    Ok((c, b)) => {
                        self.status_message = format!(
                            "Word diperbarui: {c} sitasi & daftar pustaka {b} entri (gaya {style})."
                        );
                    }
                    Err(e) => {
                        self.status_message = format!(
                            "Refresh Word gagal: {e} — buka Microsoft Word terlebih dahulu."
                        );
                    }
                }
            }
            Err(e) => {
                self.status_message =
                    format!("{} {e}", tr(self.cfg.language, "Gagal memuat gaya CSL:"));
            }
        }
    }

    pub(crate) fn move_ids_to_trash(&mut self, ids: &[String]) {
        if ids.is_empty() {
            self.status_message =
                "Tidak ada referensi terpilih untuk dipindah ke Sampah.".to_string();
            return;
        }
        // Satu entri undo untuk seluruh operasi massal (audit U-P1-03).
        let ok = self.db.trash_references(ids).unwrap_or(0);
        self.checked_ids.retain(|id| !ids.contains(id));
        if self.selected_id.as_ref().is_some_and(|s| ids.contains(s)) {
            self.select_reference(None);
        }
        self.status_message =
            format!("{ok} referensi dipindah ke Sampah (dapat dipulihkan lewat menu Sampah).");
        self.refresh_library_view();
    }

    pub(crate) fn restore_ids_from_trash(&mut self, ids: &[String]) {
        // Satu entri undo untuk seluruh operasi massal (audit U-P1-03).
        let ok = self.db.restore_references(ids).unwrap_or(0);
        self.status_message = format!(
            "{ok} {}",
            tr(
                self.cfg.language,
                "referensi berhasil dipulihkan dari Sampah."
            )
        );
        self.refresh_library_view();
    }

    pub(crate) fn permanently_delete_ids(&mut self, ids: &[String]) {
        // Hapus baris DB + berkas lampiran dalam satu langkah agar tidak ada PDF yatim (audit A-P0-03).
        let mut ok = 0_usize;
        let mut berkas = 0_usize;
        for id in ids {
            if let Ok(paths) = self.db.purge_reference(id) {
                ok += 1;
                for path in paths {
                    if std::fs::remove_file(&path).is_ok() {
                        berkas += 1;
                    }
                }
            }
        }
        self.checked_ids.retain(|id| !ids.contains(id));
        self.status_message = format!(
            "{ok} {} ({berkas} {})",
            tr(
                self.cfg.language,
                "referensi dihapus permanen dari database."
            ),
            tr(self.cfg.language, "berkas PDF dibersihkan.")
        );
        self.refresh_library_view();
    }

    pub(crate) fn empty_trash_now(&mut self) {
        match self.db.empty_trash() {
            Ok(n) => {
                self.status_message =
                    format!("Sampah dikosongkan ({n} referensi dihapus permanen).");
                self.empty_trash_confirm_open = false;
                self.refresh_library_view();
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal mengosongkan Sampah:")
                );
            }
        }
    }

    pub(crate) fn remove_ids_from_collection(&mut self, ids: &[String], cid: &str) {
        if ids.is_empty() {
            return;
        }
        match self.db.remove_from_collections(ids, cid) {
            Ok(()) => {
                self.status_message = format!(
                    "{} referensi dikeluarkan dari koleksi ini. Item tetap tersimpan di pustaka (Semua Referensi).",
                    ids.len()
                );
                self.refresh_library_view();
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal mengeluarkan dari koleksi:")
                );
            }
        }
    }

    pub(crate) fn add_ids_to_collection(&mut self, ids: &[String], cid: &str) {
        if ids.is_empty() {
            return;
        }
        let cid_owned = cid.to_string();
        match self
            .db
            .add_to_collections(ids, std::slice::from_ref(&cid_owned))
        {
            Ok(()) => {
                let name = self
                    .collections
                    .iter()
                    .find(|c| c.id == cid)
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "koleksi".to_string());
                self.status_message = format!(
                    "Referensi ditambahkan ke koleksi '{name}' (item lama tidak digandakan)."
                );
                self.refresh_library_view();
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal memasukkan ke koleksi:")
                );
            }
        }
    }

    pub(crate) fn open_tools_tab(&mut self, tab: ToolsTab) {
        self.tools.tab = tab;
        self.tools.open = true;
    }

    pub(crate) fn open_settings_modal(&mut self) {
        self.settings_draft = self.cfg.clone();
        self.settings_epoch = self.settings_epoch.wrapping_add(1);
        self.settings_open = true;
    }

    pub(crate) fn persist_cfg(&mut self) {
        if let Err(e) = save_config(&self.data_root, &self.cfg) {
            self.status_message = format!(
                "{} {e}",
                tr(self.cfg.language, "Gagal menyimpan pengaturan:")
            );
        }
    }

    pub(crate) fn set_theme(&mut self, theme: Theme) {
        self.cfg.theme = theme;
        self.persist_cfg();
    }

    pub(crate) fn set_csl_style_id(&mut self, style_id: &str) {
        self.cfg.csl_style_id = style_id.to_string();
        self.preview_cache_key.clear();
        self.persist_cfg();
        let pretty = self
            .available_styles
            .iter()
            .find(|(id, _)| id == style_id)
            .map(|(_, label)| label.as_str())
            .unwrap_or(style_id);
        let msg = format!("Gaya sitasi diubah ke {pretty}");
        self.show_toast(msg);
    }

    pub(crate) fn set_items_reading_status(&mut self, ids: &[String], status: ReadingStatus) {
        let mut changed = 0_usize;
        for id in ids {
            if self.db.set_reading_status(id, status).is_ok() {
                changed += 1;
            }
        }
        if changed > 0 {
            self.status_message = format!(
                "{} {changed}",
                tr(self.cfg.language, "Status baca diperbarui:")
            );
            self.refresh_library_view();
        }
    }

    pub(crate) fn set_items_retraction_status(
        &mut self,
        ids: &[String],
        status: RetractionStatus,
        note: &str,
    ) {
        let mut changed = 0_usize;
        for id in ids {
            if self.db.set_retraction_status(id, status, note).is_ok() {
                changed += 1;
            }
        }
        if changed > 0 {
            self.status_message = format!(
                "{} {changed}",
                tr(self.cfg.language, "Status retraksi diperbarui:")
            );
            self.refresh_library_view();
        }
    }

    pub(crate) fn undo_action(&mut self) {
        match self.db.undo() {
            Ok(Some(label)) => {
                self.status_message = format!("Undo: {label}");
                self.refresh_library_view();
            }
            Ok(None) => {
                self.status_message =
                    tr(self.cfg.language, "Tidak ada aksi untuk di-Undo.").to_string();
            }
            Err(e) => {
                self.status_message =
                    format!("{} {e}", tr(self.cfg.language, "Gagal menjalankan Undo:"));
            }
        }
    }

    pub(crate) fn redo_action(&mut self) {
        match self.db.redo() {
            Ok(Some(label)) => {
                self.status_message = format!("Redo: {label}");
                self.refresh_library_view();
            }
            Ok(None) => {
                self.status_message =
                    tr(self.cfg.language, "Tidak ada aksi untuk di-Redo.").to_string();
            }
            Err(e) => {
                self.status_message =
                    format!("{} {e}", tr(self.cfg.language, "Gagal menjalankan Redo:"));
            }
        }
    }

    pub(crate) fn open_verify_for_ids(&mut self, ids: &[String]) {
        if let Some(first) = ids.first() {
            self.select_reference(Some(first.clone()));
            self.open_verify_for_selected();
        } else {
            self.status_message = tr(
                self.cfg.language,
                "Pilih minimal satu referensi untuk diverifikasi.",
            )
            .to_string();
        }
    }
}

pub(crate) fn now_date_slug() -> String {
    let iso = sitasirs_core_model::now_iso8601();
    iso.chars()
        .take(19)
        .map(|c| if c == ':' { '-' } else { c })
        .collect()
}
