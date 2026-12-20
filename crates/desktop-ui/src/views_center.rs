use egui::Ui;
use egui_extras::{Column, TableBuilder};
use sitasirs_core_model::{Reference, RetractionStatus};

use crate::app::SitasiRsApp;
use crate::file_picker::{pick_file, supports_native_dialog};
use crate::i18n::tr;
use crate::state::{EditForm, NavSelection, PickerMode, SortCol, StatusFilter, ToolsTab};
use crate::theme::{palette_for, verification_color, verification_status_label};
use crate::word_ops::BridgeWordTarget;
use crate::word_ops::{insert_citations_in_port, refresh_bib_in_port};

impl SitasiRsApp {
    pub(crate) fn refs_for_word_insert(&self) -> Vec<Reference> {
        let mut out: Vec<Reference> = Vec::new();
        for id in &self.checked_ids {
            if let Ok(Some(r)) = self.db.get_reference(id) {
                out.push(r);
            }
        }
        if out.is_empty() {
            if let Some(r) = &self.selected_ref {
                out.push(r.clone());
            }
        }
        out
    }

    pub(crate) fn ui_center_panel(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(tr(lang, "Tambah DOI/PMID/ISBN/URL"));
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.quick_add_input)
                        .hint_text("10.xxxx/..., PMID, ISBN, arXiv")
                        .desired_width(245.0),
                );
                let enter_pressed = edit.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button(tr(lang, "Tambah")).clicked() || enter_pressed {
                    self.submit_quick_add();
                }
                if ui.button("+ Manual").clicked() {
                    self.manual_form = EditForm::blank();
                    self.manual_add_open = true;
                }
                if ui.button(tr(lang, "Impor PDF")).clicked() {
                    if let Some(p) = pick_file(tr(lang, "Impor PDF"), "PDF Files", &["pdf"]) {
                        self.submit_pdf_import(p);
                    } else if !supports_native_dialog() {
                        self.tools.import_path.clear();
                        self.tools.tab = ToolsTab::ImportMigrate;
                        self.tools.open = true;
                        self.tools.import_status =
                            "Ketik atau tempel path file .pdf Anda di kolom 'Impor Berkas' di bawah lalu klik Impor."
                                .to_string();
                    }
                }
            });

            ui.horizontal(|ui| {
                if ui.button(tr(lang, "Quick Picker")).clicked() {
                    self.open_quick_picker();
                }
                let refs_to_cite = self.refs_for_word_insert();
                if ui.button(tr(lang, "Sisipkan ke Word")).clicked() {
                    let style = self.cfg.csl_style_id.clone();
                    let loc = self.cfg.csl_locale.clone();
                    let custom = self.layout.csl_styles_dir();
                    if refs_to_cite.is_empty() {
                        self.status_message = "Pilih minimal satu referensi (klik judul atau centang) sebelum menyisipkan ke Word."
                            .to_string();
                    } else {
                        let engine_res = sitasirs_csl_engine::CslEngine::load(&style, Some(custom.as_path()), &loc);
                        match engine_res {
                            Ok(engine) => {
                                let mut target = BridgeWordTarget {
                                    bridge: &mut self.word_bridge,
                                };
                                match insert_citations_in_port(
                                    &mut target,
                                    &engine,
                                    &refs_to_cite,
                                    PickerMode::Normal,
                                    "",
                                    "",
                                    "",
                                ) {
                                    Ok(cit) => {
                                        self.status_message = format!(
                                            "Sitasi {} field CSL ditambahkan ke Word (1 UndoRecord): {}",
                                            refs_to_cite.len(),
                                            cit
                                        );
                                    }
                                    Err(e) => self.status_message = format!("Sisip ke Word gagal: {e}"),
                                }
                            }
                            Err(e) => self.status_message = format!("Gagal memuat gaya CSL: {e}"),
                        }
                    }
                }
                if ui.button("Refresh Word").clicked() {
                    let style = self.cfg.csl_style_id.clone();
                    let loc = self.cfg.csl_locale.clone();
                    let custom = self.layout.csl_styles_dir();
                    match sitasirs_csl_engine::CslEngine::load(&style, Some(custom.as_path()), &loc) {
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
                                Err(e) => self.status_message = format!("Refresh Word gagal: {e}"),
                            }
                        }
                        Err(e) => self.status_message = format!("Gagal memuat gaya CSL: {e}"),
                    }
                }
                if ui.button(tr(lang, "Audit .docx")).clicked() {
                    self.tools.tab = ToolsTab::AuditDocx;
                    self.tools.open = true;
                }
                if ui.button(tr(lang, "Duplikat")).clicked() {
                    self.load_duplicates_into_merger();
                }
                if ui.button(tr(lang, "Impor Berkas")).clicked() {
                    self.tools.tab = ToolsTab::ImportMigrate;
                    self.tools.open = true;
                }
                if ui.button(tr(lang, "Ekspor Pustaka")).clicked() {
                    self.tools.tab = ToolsTab::ExportLibrary;
                    self.tools.open = true;
                }
                if ui.button(tr(lang, "Pengaturan")).clicked() {
                    self.settings_draft = self.cfg.clone();
                    self.settings_open = true;
                }
            });
        });

        ui.horizontal(|ui| {
            if ui.button(tr(lang, "Undo (Batalkan Aksi)")).clicked() {
                if self.db.can_undo() {
                    match self.db.undo() {
                        Ok(label) => {
                            self.status_message = format!(
                                "Undo dilakukan: {}",
                                label.unwrap_or_else(|| "aksi terakhir".to_string())
                            );
                            self.refresh_library_view();
                        }
                        Err(e) => self.status_message = format!("Undo gagal: {e}"),
                    }
                } else {
                    self.status_message = "Tidak ada aksi yang dapat di-Undo.".to_string();
                }
            }
            if ui.button(tr(lang, "Redo (Ulangi Aksi)")).clicked() {
                if self.db.can_redo() {
                    match self.db.redo() {
                        Ok(label) => {
                            self.status_message = format!(
                                "Redo dilakukan: {}",
                                label.unwrap_or_else(|| "aksi berikutnya".to_string())
                            );
                            self.refresh_library_view();
                        }
                        Err(e) => self.status_message = format!("Redo gagal: {e}"),
                    }
                } else {
                    self.status_message = "Tidak ada aksi yang dapat di-Redo.".to_string();
                }
            }
            if self.nav == NavSelection::Trash {
                if ui.button(tr(lang, "Pulihkan dari Trash")).clicked() {
                    let ids: Vec<String> = if !self.checked_ids.is_empty() {
                        self.checked_ids.iter().cloned().collect()
                    } else if let Some(s) = &self.selected_id {
                        vec![s.clone()]
                    } else {
                        Vec::new()
                    };
                    let mut n = 0;
                    for id in ids {
                        if self.db.restore_from_trash(&id).is_ok() {
                            n += 1;
                        }
                    }
                    self.status_message = format!("{n} item dipulihkan dari Trash.");
                    self.refresh_library_view();
                }
                if ui.button(tr(lang, "Kosongkan Trash (Permanen)")).clicked() {
                    match self.db.empty_trash() {
                        Ok(n) => {
                            self.status_message =
                                format!("Trash dikosongkan ({n} item dihapus permanen).");
                            self.checked_ids.clear();
                            self.select_reference(None);
                            self.refresh_library_view();
                        }
                        Err(e) => self.status_message = format!("Gagal mengosongkan Trash: {e}"),
                    }
                }
            } else {
                if ui.button(tr(lang, "Hapus ke Trash")).clicked() {
                    let ids: Vec<String> = if !self.checked_ids.is_empty() {
                        self.checked_ids.iter().cloned().collect()
                    } else if let Some(s) = &self.selected_id {
                        vec![s.clone()]
                    } else {
                        Vec::new()
                    };
                    let mut n = 0;
                    for id in ids {
                        if self.db.trash_reference(&id).is_ok() {
                            n += 1;
                        }
                    }
                    self.checked_ids.clear();
                    if n > 0 {
                        self.select_reference(None);
                    }
                    self.status_message =
                        format!("{n} item dipindahkan ke Trash (non-destruktif, dapat di-Undo).");
                    self.refresh_library_view();
                }
            }
        });

        ui.horizontal(|ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .id(egui::Id::unique("main_quick_search_input"))
                    .hint_text(tr(
                        lang,
                        "Cari judul, penulis, DOI, citekey, tag... (Ctrl+K)",
                    ))
                    .desired_width(290.0),
            );
            if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K)) {
                resp.request_focus();
            }
            if resp.changed() {
                self.filter_dirty = true;
            }
            ui.label("Status:");
            let before_st = self.status_filter;
            egui::ComboBox::from_id_salt("status_filter_cb")
                .selected_text(match self.status_filter {
                    StatusFilter::All => tr(lang, "Semua"),
                    StatusFilter::Verified => tr(lang, "Terverifikasi"),
                    StatusFilter::NeedsReview => tr(lang, "Perlu Cek"),
                    StatusFilter::Unresolved => tr(lang, "Belum Jelas"),
                })
                .show_ui(ui, |ui| {
                    for (val, lbl) in [
                        (StatusFilter::All, tr(lang, "Semua")),
                        (StatusFilter::Verified, tr(lang, "Terverifikasi")),
                        (StatusFilter::NeedsReview, tr(lang, "Perlu Cek")),
                        (StatusFilter::Unresolved, tr(lang, "Belum Jelas")),
                    ] {
                        ui.selectable_value(&mut self.status_filter, val, lbl);
                    }
                });
            if self.status_filter != before_st {
                self.filter_dirty = true;
            }

            ui.label("Urut:");
            let before_sort = self.sort_col;
            egui::ComboBox::from_id_salt("sort_col_cb")
                .selected_text(match self.sort_col {
                    SortCol::Title => "Judul",
                    SortCol::Authors => "Penulis",
                    SortCol::Year => "Tahun",
                    SortCol::Citekey => "Citekey",
                })
                .show_ui(ui, |ui| {
                    for (col, lbl) in [
                        (SortCol::Title, "Judul"),
                        (SortCol::Authors, "Penulis"),
                        (SortCol::Year, "Tahun"),
                        (SortCol::Citekey, "Citekey"),
                    ] {
                        ui.selectable_value(&mut self.sort_col, col, lbl);
                    }
                });
            if ui
                .button(if self.sort_asc { "Naik" } else { "Turun" })
                .clicked()
            {
                self.sort_asc = !self.sort_asc;
                self.filter_dirty = true;
            }
            if self.sort_col != before_sort {
                self.filter_dirty = true;
            }
        });

        ui.horizontal(|ui| {
            ui.colored_label(
                pal.text_secondary,
                format!("{} item ditampilkan", self.visible_refs.len()),
            );
            if self.worker.pending > 0 {
                ui.colored_label(
                    pal.accent,
                    format!(
                        "{} proses latar belakang sedang berjalan...",
                        self.worker.pending
                    ),
                );
            }
            if !self.checked_ids.is_empty() {
                ui.colored_label(
                    pal.accent,
                    format!("{} dicentang untuk sitasi massal", self.checked_ids.len()),
                );
            }
        });
        ui.separator();

        let row_h = if self.cfg.compact_rows { 25.0 } else { 29.0 };
        let mut clicked_id: Option<String> = None;
        let mut toggle_check: Option<(String, bool)> = None;
        let visible_len = self.visible_refs.len();

        if visible_len == 0 {
            ui.add_space(16.0);
            ui.colored_label(
                pal.text_main,
                "Belum ada referensi yang cocok pada tampilan ini.",
            );
            ui.colored_label(
                pal.text_secondary,
                "Pilih salah satu aksi nyata berikut untuk mengisi pustaka Anda:",
            );
            ui.horizontal(|ui| {
                if ui
                    .button("1. Tambah via DOI / PMID / Judul")
                    .on_hover_text("Gunakan teks di kolom Tambah DOI di bagian atas (atau klik untuk melihat petunjuk).")
                    .clicked()
                {
                    self.submit_quick_add();
                }
                if ui.button("2. Impor PDF dari Komputer").clicked() {
                    if let Some(p) = pick_file("Impor PDF", "PDF Files", &["pdf"]) {
                        self.submit_pdf_import(p);
                    } else {
                        self.tools.tab = ToolsTab::ImportMigrate;
                        self.tools.open = true;
                        self.tools.import_status =
                            "Ketik path lengkap file .pdf Anda pada kolom impor di bawah lalu klik Impor."
                                .to_string();
                    }
                }
                if ui.button("3. Impor BibTeX / RIS / EndNote").clicked() {
                    self.tools.tab = ToolsTab::ImportMigrate;
                    self.tools.open = true;
                }
            });
            ui.colored_label(
                pal.text_secondary,
                "Pintasan keyboard: Ctrl+K fokus ke pencarian, Alt+M Quick Picker di Word.",
            );
        } else {
            TableBuilder::new(ui)
                .striped(true)
                .column(Column::exact(30.0))
                .column(Column::initial(330.0).at_least(160.0).resizable(true))
                .column(Column::initial(160.0).at_least(100.0).resizable(true))
                .column(Column::exact(58.0))
                .column(Column::initial(120.0).at_least(90.0).resizable(true))
                .header(26.0, |mut header| {
                    header.col(|ui| {
                        ui.label("");
                    });
                    header.col(|ui| {
                        ui.label(tr(lang, "Judul"));
                    });
                    header.col(|ui| {
                        ui.label("Penulis");
                    });
                    header.col(|ui| {
                        ui.label("Thn");
                    });
                    header.col(|ui| {
                        ui.label("Status");
                    });
                })
                .body(|body| {
                    body.rows(row_h, visible_len, |mut row| {
                        let idx = row.index();
                        let Some(r) = self.visible_refs.get(idx) else {
                            return;
                        };
                        let selected = self.selected_id.as_deref() == Some(r.id.as_str());
                        row.col(|ui| {
                            let mut chk = self.checked_ids.contains(&r.id);
                            if ui.checkbox(&mut chk, "").changed() {
                                toggle_check = Some((r.id.clone(), chk));
                            }
                        });
                        row.col(|ui| {
                            if ui.selectable_label(selected, &r.title).clicked() {
                                clicked_id = Some(r.id.clone());
                            }
                        });
                        row.col(|ui| {
                            ui.label(crate::authors_short_text(r));
                        });
                        row.col(|ui| {
                            ui.label(
                                r.year
                                    .map(|y| y.to_string())
                                    .unwrap_or_else(|| "-".to_string()),
                            );
                        });
                        row.col(|ui| {
                            let c = verification_color(&pal, r);
                            ui.colored_label(c, verification_status_label(r));
                            if r.retraction_status != RetractionStatus::None {
                                ui.colored_label(pal.unresolved, "Retraksi/EoC");
                            }
                        });
                    });
                });
        }

        if let Some((rid, chk)) = toggle_check {
            if chk {
                self.checked_ids.insert(rid);
            } else {
                self.checked_ids.remove(&rid);
            }
        }
        if let Some(cid) = clicked_id {
            self.select_reference(Some(cid));
        }

        ui.separator();
        ui.label(&self.status_message);
    }
}
