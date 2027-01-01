//! Alat SitasiRS (`show_tools_window` + `render_tools_body`).

use super::*;

impl SitasiRsApp {
    pub(crate) fn show_tools_window(&mut self, ctx: &egui::Context) {
        if !self.tools.open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let mut open = self.tools.open;

        egui::Window::new(tr(lang, "Alat SitasiRS"))
            .id(egui::Id::unique("win_tools_sitasirs"))
            .title_bar(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_size(egui::vec2(820.0, 590.0))
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::dialog_header(ui, &pal, tr(lang, "Alat SitasiRS"), &mut open);
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    self.render_tools_body(ui, &pal, lang);
                });
            });
        self.tools.open = open && self.tools.open;
    }

    fn render_tools_body(
        &mut self,
        ui: &mut egui::Ui,
        pal: &crate::theme::AppPalette,
        lang: sitasirs_core_model::UiLanguage,
    ) {
        egui::ScrollArea::horizontal()
            .id_salt("tools_tabs_scroll")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (t_val, lbl) in [
                        (ToolsTab::AuditDocx, tr(lang, "Audit .docx")),
                        (ToolsTab::CleanCopy, tr(lang, "Ekspor Clean Copy (.docx)")),
                        (ToolsTab::TravelingLibrary, "Traveling Library"),
                        (
                            ToolsTab::Retractions,
                            tr(lang, "Cek Retraksi (CSV Retraction Watch Lokal)"),
                        ),
                        (ToolsTab::ImportMigrate, tr(lang, "Impor Berkas")),
                        (ToolsTab::ExportLibrary, tr(lang, "Ekspor Pustaka")),
                    ] {
                        ui.selectable_value(&mut self.tools.tab, t_val, lbl);
                    }
                });
            });
        ui.separator();

        let tools_body_h =
            (crate::widgets::modal_bounds(ui.ctx()).height() - 180.0).clamp(200.0, 480.0);
        egui::ScrollArea::vertical()
            .id_salt("tools_body_scroll")
            .max_height(tools_body_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                match self.tools.tab {
            ToolsTab::AuditDocx => {
                ui.label(tr(lang, "Laporan Audit Kesehatan .docx"));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.audit_path)
                            .hint_text(tr(lang, "Path lengkap file .docx yang akan diaudit"))
                            .desired_width(420.0),
                    );
                    if supports_native_dialog() && ui.button(tr(lang, "Browse...")).clicked() {
                        if let Some(p) = pick_file("Pilih .docx", "Word Document", &["docx"]) {
                            self.tools.audit_path = p.display().to_string();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button(tr(lang, "Jalankan Audit .docx")).clicked() {
                        let p = PathBuf::from(self.tools.audit_path.trim());
                        let lib_refs = self.db.list_references(ListScope::All).unwrap_or_default();
                        let rw_path = PathBuf::from(self.tools.rw_csv_path.trim());
                        let rw = if rw_path.is_file() {
                            RetractionWatchIndex::from_csv_path(&rw_path).ok()
                        } else {
                            None
                        };
                        match audit_docx_file(&p, &lib_refs, rw.as_ref()) {
                            Ok(rep) => {
                                self.status_message = format!(
                                    "{} '{}' — {}: {}",
                                    tr(lang, "Audit selesai:"),
                                    rep.document_name,
                                    tr(lang, "field sitasi ditemukan"),
                                    rep.total_citations_found
                                );
                                self.tools.audit_report = Some(rep);
                            }
                            Err(e) => self.status_message =
                                format!("{} {e}", tr(lang, "Audit gagal:")),
                        }
                    }
                    if self.tools.audit_report.is_some() && ui.button(tr(lang, "Simpan Laporan (.docx)")).clicked() {
                        if let Some(rep) = &self.tools.audit_report {
                            let dest = self
                                .layout
                                .exports_dir()
                                .join("Laporan_Audit_SitasiRS.docx");
                            match render_audit_report_docx(rep, &dest) {
                                Ok(saved) => {
                                    self.status_message = format!(
                                        "{} {}",
                                        tr(lang, "Laporan audit .docx ditulis ke"),
                                        saved.display()
                                    );
                                }
                                Err(e) => {
                                    self.status_message = format!(
                                        "{} {e}",
                                        tr(lang, "Gagal menulis laporan .docx:")
                                    );
                                }
                            }
                        }
                    }
                });
                if let Some(rep) = &self.tools.audit_report {
                    ui.colored_label(
                        pal.accent,
                        format!(
                            "{} {} | {}: {} | {}: {} | {}: {} | {}: {}",
                            tr(lang, "Ringkasan sitasi/field:"),
                            rep.total_citations_found,
                            tr(lang, "retraksi dikutip"),
                            rep.retracted_cited.len(),
                            tr(lang, "belum dikutip"),
                            rep.uncited_references.len(),
                            tr(lang, "kurang metadata"),
                            rep.missing_metadata.len(),
                            tr(lang, "field Zotero/Mendeley lama"),
                            rep.legacy_zotero_mendeley_fields.len()
                        ),
                    );
                    let mut txt = rep.to_plain_text();
                    egui::ScrollArea::vertical()
                        .max_height(350.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut txt)
                                    .desired_rows(18)
                                    .desired_width(ui.available_width()),
                            );
                        });
                }
            }

            ToolsTab::CleanCopy => {
                ui.label(tr(lang, "Export Clean Copy dari Berkas .docx"));
                ui.colored_label(
                    pal.text_secondary,
                    tr(
                        lang,
                        "Menghasilkan salinan *_clean.docx tanpa field ADDIN (Zotero/Mendeley/SitasiRS di-unlink) sambil mempertahankan italic jurnal dan teks hasil. File asli tidak diubah.",
                    ),
                );
                ui.horizontal(|ui| {
                    ui.label(tr(lang, "File .docx sumber:"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.clean_input)
                            .desired_width(370.0),
                    );
                    if supports_native_dialog() && ui.button(tr(lang, "Browse...")).clicked() {
                        if let Some(p) = pick_file("Pilih .docx", "Word Document", &["docx"]) {
                            let dest = default_clean_dest(&p);
                            self.tools.clean_output = dest.display().to_string();
                            self.tools.clean_input = p.display().to_string();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(tr(lang, "Tujuan .docx:"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.clean_output)
                            .desired_width(390.0),
                    );
                    if supports_native_dialog() && ui.button(tr(lang, "Simpan ke...")).clicked() {
                        if let Some(p) = save_file("Simpan Clean Copy sebagai", "Dokumen_clean.docx") {
                            self.tools.clean_output = p.display().to_string();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button(tr(lang, "Buat Clean Copy (.docx)")).clicked() {
                        let inp = PathBuf::from(self.tools.clean_input.trim());
                        let outp = if self.tools.clean_output.trim().is_empty() {
                            default_clean_dest(&inp)
                        } else {
                            PathBuf::from(self.tools.clean_output.trim())
                        };
                        match export_clean_docx_file(&inp, &outp) {
                            Ok(n) => {
                                self.tools.clean_status = format!(
                                    "{} '{}' ({} {}).",
                                    tr(lang, "Clean Copy berhasil dibuat di"),
                                    outp.display(),
                                    n,
                                    tr(
                                        lang,
                                        "field ADDIN di-unlink, italic & teks hasil tetap utuh"
                                    )
                                );
                            }
                            Err(e) => {
                                self.tools.clean_status = format!(
                                    "{} {e}",
                                    tr(lang, "Gagal membuat Clean Copy:")
                                );
                            }
                        }
                    }
                    if ui
                        .button(tr(lang, "Dari Word yang Sedang Terbuka (via Snapshot)"))
                        .clicked()
                    {
                        let exp_dir = self.layout.exports_dir();
                        let snap = exp_dir.join("snapshot_kerja_sitasisrs.docx");
                        let clean_p = exp_dir.join("Dokumen_Sedang_Dibuka_clean.docx");
                        match self.word_bridge.save_snapshot_docx(&snap) {
                            Ok(()) => match export_clean_docx_file(&snap, &clean_p) {
                                Ok(n) => {
                                    self.tools.clean_status = format!(
                                        "{} '{}' → '{}' ({} {}).",
                                        tr(lang, "Clean Copy dari Word aktif tersimpan:"),
                                        self.word_bridge.document_name(),
                                        clean_p.display(),
                                        n,
                                        tr(lang, "field di-unlink")
                                    );
                                }
                                Err(e) => {
                                    self.tools.clean_status =
                                        format!("{} {e}", tr(lang, "Gagal strip field snapshot:"));
                                }
                            },
                            Err(e) => {
                                self.tools.clean_status = format!(
                                    "{} {e}",
                                    tr(
                                        lang,
                                        "Gagal menyimpan salinan dokumen dari Word (pastikan Microsoft Word terbuka):",
                                    )
                                );
                            }
                        }
                    }
                });
                ui.separator();
                ui.label(&self.tools.clean_status);
            }

            ToolsTab::TravelingLibrary => {
                ui.label(tr(
                    lang,
                    "Impor Traveling Library dari Berkas .docx (Zotero, Mendeley Desktop, atau SitasiRS)",
                ));
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tr(
                            lang,
                            "Membaca metadata sitasi tertanam di dalam berkas .docx sehingga daftar literatur tetap dapat diimpor tanpa database asli penulis.",
                        ))
                        .color(pal.text_secondary),
                    );
                    crate::widgets::info_help_dot(
                        ui,
                        pal,
                        tr(
                            lang,
                            "Mendukung field sitasi standar dari Zotero, Mendeley Desktop, dan SitasiRS (itemData / CSL JSON).",
                        ),
                    );
                });
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.travel_input)
                            .hint_text(tr(lang, "Path file .docx teman/kolega"))
                            .desired_width(420.0),
                    );
                    if supports_native_dialog() && ui.button(tr(lang, "Browse...")).clicked() {
                        if let Some(p) = pick_file("Pilih .docx Traveling Library", "Word Document", &["docx"]) {
                            self.tools.travel_input = p.display().to_string();
                        }
                    }
                });
                if ui.button(tr(lang, "Impor .docx (Traveling Library)")).clicked() {
                    let p = PathBuf::from(self.tools.travel_input.trim());
                    let existing = self.db.list_references(ListScope::All).unwrap_or_default();
                    match inspect_docx(&p) {
                        Ok(insp) => {
                            let imp = import_traveling_library(&insp.fields, &existing);
                            match self.db.import_references_batch(&imp.new_references, None) {
                                Ok(sum) => {
                                    self.tools.travel_status = format!(
                                        "{} '{}' ({}: {}, {}: {}, {}: {}).",
                                        tr(lang, "Traveling Library berhasil dibaca:"),
                                        p.display(),
                                        tr(lang, "field diperiksa"),
                                        insp.fields.len(),
                                        tr(lang, "referensi baru"),
                                        sum.inserted,
                                        tr(lang, "duplikat dilewati"),
                                        imp.duplicates_skipped
                                    );
                                    self.status_message = self.tools.travel_status.clone();
                                    self.refresh_library_view();
                                }
                                Err(e) => {
                                    self.tools.travel_status = format!(
                                        "{} {e}",
                                        tr(lang, "Gagal menyimpan referensi hasil traveling library:")
                                    );
                                }
                            }
                        }
                        Err(e) => {
                            self.tools.travel_status = format!(
                                "{} '{}': {e}",
                                tr(lang, "Gagal membaca file .docx sebagai OOXML:"),
                                p.display()
                            );
                        }
                    }
                }
                ui.separator();
                ui.label(&self.tools.travel_status);
            }

            ToolsTab::Retractions => {
                ui.label(tr(lang, "Cek Retraksi (CSV Retraction Watch Lokal)"));
                ui.colored_label(
                    pal.text_secondary,
                    tr(
                        lang,
                        "100% offline & deterministik: gunakan snapshot CSV Retraction Watch milik Anda sendiri. CSV ditempatkan di folder retraction_watch/ di bawah folder data.",
                    ),
                );
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.rw_csv_path)
                            .hint_text(tr(lang, "Path file retraction-watch.csv"))
                            .desired_width(420.0),
                    );
                    if supports_native_dialog() && ui.button(tr(lang, "Browse...")).clicked() {
                        if let Some(p) = pick_file("Pilih CSV Retraction Watch", "CSV", &["csv"]) {
                            self.tools.rw_csv_path = p.display().to_string();
                        }
                    }
                });
                let rw_dir = self.layout.retraction_watch_dir();
                ui.colored_label(
                    pal.text_secondary,
                    format!("{} {}", tr(lang, "Folder lokal:"), rw_dir.display()),
                );
                if let Ok(rd) = std::fs::read_dir(&rw_dir) {
                    let mut found_csvs: Vec<PathBuf> = rd
                        .filter_map(std::result::Result::ok)
                        .map(|e| e.path())
                        .filter(|p| {
                            p.extension()
                                .and_then(|s| s.to_str())
                                .is_some_and(|e| e.eq_ignore_ascii_case("csv"))
                        })
                        .collect();
                    found_csvs.sort();
                    for fp in found_csvs {
                        let lbl = fp
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        if ui.button(format!("Gunakan CSV lokal: {lbl}")).clicked() {
                            self.tools.rw_csv_path = fp.display().to_string();
                        }
                    }
                }
                if ui.button(tr(lang, "Jalankan Cek Retraksi")).clicked() {
                    let p = PathBuf::from(self.tools.rw_csv_path.trim());
                    match RetractionWatchIndex::from_csv_path(&p) {
                        Ok(idx) => {
                            let n_index = idx.len();
                            let mut all = self.db.list_references(ListScope::All).unwrap_or_default();
                            match idx.apply_and_save(&mut all, &mut self.db) {
                                Ok(rep) => {
                                    self.tools.rw_status = format!(
                                        "Index CSV memuat {} DOI unik (file '{}'). Diperiksa {} referensi pustaka — {} berstatus Retracted/EoC/Corrected dan diperbarui di database (diberi tanda di kolom status).",
                                        n_index,
                                        p.display(),
                                        rep.checked_count,
                                        rep.matched_count
                                    );
                                    self.status_message = self.tools.rw_status.clone();
                                    self.refresh_library_view();
                                }
                                Err(e) => {
                                    self.tools.rw_status = format!(
                                        "{} {e}",
                                        tr(lang, "Gagal menyimpan status retraksi:")
                                    );
                                }
                            }
                        }
                        Err(e) => {
                            self.tools.rw_status = format!(
                                    "{} {e}",
                                    tr(lang, "Gagal memuat CSV Retraction Watch:")
                                );
                        }
                    }
                }
                ui.separator();
                ui.label(&self.tools.rw_status);
            }

            ToolsTab::ImportMigrate => {
                ui.label(tr(lang, "Impor Berkas"));
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tr(
                            lang,
                            "Format didukung: BibTeX (.bib), RIS (.ris), EndNote (.enw), PubMed (.nbib), JSON (.json), YAML (.yml/.yaml), serta PDF (.pdf).",
                        ))
                        .color(pal.text_secondary),
                    );
                    crate::widgets::info_help_dot(
                        ui,
                        pal,
                        tr(
                            lang,
                            "Mendukung CSL-JSON (.json) dan Hayagriva YAML (.yml/.yaml) untuk alur kerja Pandoc/Typst.",
                        ),
                    );
                });
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.import_path)
                            .hint_text(tr(
                                lang,
                                "Path file .bib/.ris/.enw/.nbib/.json/.yml atau .pdf",
                            ))
                            .desired_width(420.0),
                    );
                    if supports_native_dialog() && ui.button(tr(lang, "Browse...")).clicked() {
                        if let Some(p) = pick_file(
                            "Pilih berkas referensi atau PDF",
                            "Referensi / PDF",
                            &["bib", "ris", "enw", "nbib", "json", "yml", "yaml", "pdf"],
                        ) {
                            self.tools.import_path = p.display().to_string();
                        }
                    }
                });
                if ui.button(tr(lang, "Impor Berkas")).clicked() {
                    let p = PathBuf::from(self.tools.import_path.trim());
                    let is_pdf = p
                        .extension()
                        .and_then(|s| s.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
                    if is_pdf {
                        self.tools.import_status =
                            "File .pdf diteruskan ke alur PDF Verifikasi — jendela Verify Metadata akan muncul sebentar lagi.".to_string();
                        self.submit_pdf_import(p);
                    } else {
                        self.tools.import_status = format!(
                            "{} '{}'...",
                            tr(lang, "Mengimpor di latar belakang:"),
                            p.display()
                        );
                        let target_collection = self.target_collection_for_insert();
                        self.worker.submit(WorkerJob::ImportAndSave {
                            path: p,
                            data_root: self.data_root.clone(),
                            target_collection,
                        });
                    }
                }

                ui.separator();
                ui.label(tr(lang, "Impor dari Zotero/Mendeley (.sqlite)"));
                ui.colored_label(
                    pal.text_secondary,
                    tr(
                        lang,
                        "Dibaca READ-ONLY dari salinan sementara — database asli Zotero/Mendeley Anda tidak pernah diubah maupun dibuka langsung.",
                    ),
                );
                ui.horizontal(|ui| {
                    ui.label("zotero.sqlite:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.zotero_sqlite_path)
                            .desired_width(330.0),
                    );
                    if supports_native_dialog() && ui.button(tr(lang, "Browse...")).clicked() {
                        if let Some(p) = pick_file("Pilih zotero.sqlite", "SQLite", &["sqlite"]) {
                            self.tools.zotero_sqlite_path = p.display().to_string();
                        }
                    }
                    if ui.button(tr(lang, "Impor Zotero")).clicked() {
                        if self.tools.zotero_sqlite_path.trim().is_empty() {
                            self.tools.import_status =
                                tr(lang, "Isi path zotero.sqlite terlebih dahulu.").to_string();
                        } else {
                            self.worker.submit(WorkerJob::MigrateSqlite {
                                path: PathBuf::from(self.tools.zotero_sqlite_path.trim()),
                                source: SqliteSource::Zotero,
                            });
                            self.tools.import_status = tr(
                                lang,
                                "Membaca salinan zotero.sqlite di latar belakang...",
                            )
                            .to_string();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Mendeley .sqlite:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.mendeley_sqlite_path)
                            .desired_width(330.0),
                    );
                    if supports_native_dialog() && ui.button(tr(lang, "Browse...")).clicked() {
                        if let Some(p) = pick_file("Pilih database Mendeley .sqlite", "SQLite", &["sqlite"]) {
                            self.tools.mendeley_sqlite_path = p.display().to_string();
                        }
                    }
                    if ui.button(tr(lang, "Impor Mendeley")).clicked() {
                        if self.tools.mendeley_sqlite_path.trim().is_empty() {
                            self.tools.import_status = tr(
                                lang,
                                "Isi path database .sqlite Mendeley Desktop terlebih dahulu.",
                            )
                            .to_string();
                        } else {
                            self.worker.submit(WorkerJob::MigrateSqlite {
                                path: PathBuf::from(self.tools.mendeley_sqlite_path.trim()),
                                source: SqliteSource::Mendeley,
                            });
                            self.tools.import_status = tr(
                                lang,
                                "Membaca salinan database Mendeley di latar belakang...",
                            )
                            .to_string();
                        }
                    }
                });
                ui.separator();
                ui.label(&self.tools.import_status);
            }

            ToolsTab::ExportLibrary => {
                ui.label(tr(lang, "Ekspor Pustaka"));
                ui.checkbox(
                    &mut self.tools.export_all,
                    tr(
                        lang,
                        "Ekspor seluruh pustaka aktif (jika tidak dicentang: ekspor yang dicentang/terpilih)",
                    ),
                );
                ui.horizontal(|ui| {
                    ui.label(tr(lang, "Format:"));
                    egui::ComboBox::from_id_salt("export_fmt_cb")
                        .selected_text(self.tools.export_fmt.label())
                        .show_ui(ui, |ui| {
                            for f in [
                                ReferenceFormat::Bibtex,
                                ReferenceFormat::Ris,
                                ReferenceFormat::EndNoteTagged,
                                ReferenceFormat::Nbib,
                                ReferenceFormat::CslJson,
                                ReferenceFormat::HayagrivaYaml,
                            ] {
                                ui.selectable_value(&mut self.tools.export_fmt, f, f.label());
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label(tr(lang, "File tujuan:"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tools.export_path)
                            .desired_width(380.0),
                    );
                    if supports_native_dialog()
                        && ui.button(tr(lang, "Simpan sebagai...")).clicked()
                    {
                        let fname = format!("references.{}", self.tools.export_fmt.extension());
                        if let Some(p) = save_file("Simpan ekspor sebagai", &fname) {
                            self.tools.export_path = p.display().to_string();
                        }
                    }
                });
                if ui.button(tr(lang, "Ekspor Pustaka")).clicked() {
                    let refs = if self.tools.export_all {
                        self.db.list_references(ListScope::All).unwrap_or_default()
                    } else if !self.checked_ids.is_empty() {
                        let mut v = Vec::new();
                        for cid in &self.checked_ids {
                            if let Ok(Some(r)) = self.db.get_reference(cid) {
                                v.push(r);
                            }
                        }
                        v
                    } else if let Some(sr) = &self.selected_ref {
                        vec![sr.clone()]
                    } else {
                        self.scope_refs.clone()
                    };
                    let dest = if self.tools.export_path.trim().is_empty() {
                        self.layout.exports_dir().join(format!(
                            "references.{}",
                            self.tools.export_fmt.extension()
                        ))
                    } else {
                        PathBuf::from(self.tools.export_path.trim())
                    };
                    match export_to_path(&refs, self.tools.export_fmt, &dest) {
                        Ok(()) => {
                            self.tools.export_status = format!(
                                "{} {} → {} ({})",
                                tr(lang, "Berhasil mengekspor referensi:"),
                                refs.len(),
                                dest.display(),
                                self.tools.export_fmt.label()
                            );
                        }
                        Err(e) => {
                            self.tools.export_status = format!("{} {e}", tr(lang, "Ekspor gagal:"));
                        }
                    }
                }

                ui.separator();
                ui.label(
                    egui::RichText::new(tr(
                        lang,
                        "Auto-Sync Bibliografi untuk LaTeX / Pandoc / Typst:",
                    ))
                    .strong(),
                );
                ui.label(
                    egui::RichText::new(tr(
                        lang,
                        "Salinan bibliografi diperbarui otomatis sesuai opsi di bawah setiap kali pustaka berubah.",
                    ))
                    .size(11.0)
                    .color(pal.text_secondary),
                );
                if ui
                    .checkbox(
                        &mut self.cfg.auto_sync_bib,
                        tr(lang, "Auto-sync BibTeX (.bib) ke exports/"),
                    )
                    .changed()
                {
                    self.persist_cfg();
                    self.trigger_auto_sync(false);
                }
                if ui
                    .checkbox(
                        &mut self.cfg.auto_sync_yml,
                        tr(lang, "Auto-sync Hayagriva (.yml) ke exports/"),
                    )
                    .changed()
                {
                    self.persist_cfg();
                    self.trigger_auto_sync(false);
                }
                if self.sync_in_flight {
                    self.tools.export_status = tr(
                        lang,
                        "Sedang menyinkronkan bibliografi di latar belakang...",
                    )
                    .to_string();
                }
                if ui
                    .add_enabled(
                        !self.sync_in_flight,
                        egui::Button::new(tr(
                            lang,
                            "Sinkronkan references.bib & references.yml Sekarang",
                        )),
                    )
                    .clicked()
                {
                    self.trigger_auto_sync(true);
                }
                ui.separator();
                ui.label(&self.tools.export_status);
            }
                }
            });
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(tr(lang, "Tutup")).clicked() {
                self.tools.open = false;
            }
        });
    }
}
