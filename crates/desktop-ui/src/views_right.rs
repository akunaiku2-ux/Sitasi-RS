use std::path::PathBuf;

use egui::Ui;
use sitasirs_core_model::{RetractionStatus, UiLanguage};

use crate::app::SitasiRsApp;
use crate::file_picker::{pick_file, supports_native_dialog};
use crate::i18n::tr;
use crate::state::{EditForm, PICKABLE_ITEM_TYPES, PreviewKind, RightTab};
use crate::theme::{palette_for, verification_color, verification_status_label};
use crate::worker::WorkerJob;

fn form_row(ui: &mut Ui, label: &str, val: &mut String) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::TextEdit::singleline(val).desired_width(195.0));
    });
}

pub(crate) fn render_edit_form_fields(
    ui: &mut Ui,
    form: &mut EditForm,
    id_salt: &str,
    lang: UiLanguage,
) {
    ui.label(tr(lang, "Judul"));
    ui.add(
        egui::TextEdit::multiline(&mut form.title)
            .desired_rows(2)
            .desired_width(ui.available_width()),
    );

    ui.add_space(4.0);
    ui.label("Penulis (1 per baris: 'Keluarga, Depan' atau satu nama tunggal seperti 'Masroni')");
    ui.add(
        egui::TextEdit::multiline(&mut form.authors_text)
            .desired_rows(3)
            .desired_width(ui.available_width()),
    );

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(tr(lang, "Jenis Referensi"));
        egui::ComboBox::from_id_salt(format!("{id_salt}_item_type"))
            .selected_text(form.item_type.as_str())
            .show_ui(ui, |ui| {
                for it in PICKABLE_ITEM_TYPES {
                    ui.selectable_value(&mut form.item_type, *it, it.as_str());
                }
            });
    });

    form_row(ui, tr(lang, "Tahun"), &mut form.year_text);
    form_row(
        ui,
        tr(lang, "Jurnal / Buku / Konferensi"),
        &mut form.container_title,
    );
    form_row(ui, tr(lang, "Volume"), &mut form.volume);
    form_row(ui, tr(lang, "Nomor (Issue)"), &mut form.issue);
    form_row(ui, tr(lang, "Halaman"), &mut form.pages);
    form_row(ui, tr(lang, "Penerbit"), &mut form.publisher);
    form_row(ui, tr(lang, "DOI"), &mut form.doi);
    form_row(ui, tr(lang, "ISBN"), &mut form.isbn);
    form_row(ui, tr(lang, "URL"), &mut form.url);
    form_row(ui, tr(lang, "Citekey"), &mut form.citekey);
    form_row(ui, "Bahasa (mis. id / en)", &mut form.language);
    form_row(ui, "Tag (pisahkan dengan koma)", &mut form.tags_text);

    ui.label(tr(lang, "Abstrak"));
    ui.add(
        egui::TextEdit::multiline(&mut form.abstract_text)
            .desired_rows(3)
            .desired_width(ui.available_width()),
    );
}

impl SitasiRsApp {
    pub(crate) fn ui_right_panel(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);

        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.right_tab,
                RightTab::Preview,
                tr(lang, "Pratinjau"),
            );
            ui.selectable_value(&mut self.right_tab, RightTab::Notes, tr(lang, "Catatan"));
            ui.selectable_value(
                &mut self.right_tab,
                RightTab::Details,
                tr(lang, "Detail & Edit"),
            );
        });
        ui.separator();

        let Some(r) = self.selected_ref.clone() else {
            ui.label(tr(lang, "Tidak ada referensi terpilih."));
            ui.colored_label(
                pal.text_secondary,
                "Pilih referensi di daftar tengah (klik judul) untuk melihat pratinjau sitasi/daftar pustaka, menulis catatan per halaman PDF, atau mengedit metadata.",
            );
            return;
        };

        ui.horizontal(|ui| {
            crate::icons::paint_status_dot(ui, verification_color(&pal, &r), 4.5);
            ui.colored_label(verification_color(&pal, &r), verification_status_label(&r));
            ui.colored_label(pal.text_secondary, format!("Skor {}", r.confidence_score));
        });
        ui.label(&r.title);
        if !r.doi.is_empty() {
            ui.hyperlink_to(
                format!("https://doi.org/{}", r.doi),
                format!("https://doi.org/{}", r.doi),
            );
        }
        if r.retraction_status != RetractionStatus::None {
            ui.colored_label(
                pal.unresolved,
                format!("PERINGATAN RETRAKSI: {}", r.retraction_note),
            );
        }
        ui.separator();

        match self.right_tab {
            RightTab::Preview => {
                let before_kind = self.preview_kind;
                egui::ComboBox::from_id_salt("preview_kind_cb")
                    .selected_text(self.preview_kind_label())
                    .show_ui(ui, |ui| {
                        for (k, lbl) in [
                            (PreviewKind::Citation, "Sitasi (in-text)"),
                            (PreviewKind::Bibliography, "Daftar Pustaka"),
                            (PreviewKind::BibTeX, "BibTeX"),
                            (PreviewKind::RIS, "RIS"),
                        ] {
                            ui.selectable_value(&mut self.preview_kind, k, lbl);
                        }
                    });
                if self.preview_kind != before_kind {
                    self.preview_cache_key.clear();
                }
                self.rebuild_preview_cache(&r);
                let mut text_buf = self.preview_text.clone();
                egui::ScrollArea::vertical()
                    .id_salt("preview_text_scroll")
                    .max_height(215.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut text_buf)
                                .desired_width(ui.available_width())
                                .desired_rows(9),
                        );
                    });
                ui.horizontal(|ui| {
                    if ui.button("Salin Teks").clicked() {
                        ui.ctx().copy_text(self.preview_text.clone());
                        self.status_message = "Teks pratinjau disalin ke clipboard.".to_string();
                    }
                    ui.colored_label(
                        pal.text_secondary,
                        "Word memakai italic jurnal & indentasi 1,27 cm",
                    );
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Verifikasi Metadata").clicked() {
                        self.open_verify_for_selected();
                    }
                    if ui.button(tr(lang, "Buka PDF")).clicked() {
                        self.open_pdf_for_selected();
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("Unduh PDF Open Access").clicked() {
                        if r.doi.trim().is_empty() {
                            self.status_message = "Referensi ini belum memiliki DOI — tidak dapat mencari PDF Open Access via Unpaywall/OpenAlex."
                                .to_string();
                        } else {
                            let dir = self.layout.cache_dir().join("oa_download");
                            let _ = std::fs::create_dir_all(&dir);
                            let stem = if r.citekey.trim().is_empty() {
                                "oa".to_string()
                            } else {
                                sitasirs_pdf_pipeline::sanitize_windows_stem(&r.citekey)
                            };
                            let dest_pdf = dir.join(format!("{}.pdf", stem));
                            self.status_message = "Mencari & mengunduh PDF Open Access legal (Unpaywall → OpenAlex → halaman artikel) di latar belakang...".to_string();
                            self.worker.submit(WorkerJob::DownloadOa {
                                reference: r.clone(),
                                creds: self.lookup_creds(),
                                max_pdf_mb: self.cfg.max_pdf_download_mb,
                                dest_pdf,
                            });
                        }
                    }
                });

                ui.add_space(6.0);
                ui.colored_label(pal.text_secondary, "Tag: ");
                if r.tags.is_empty() {
                    ui.label("(belum ada tag — ubah di tab Detail & Edit)");
                } else {
                    ui.label(r.tags.join(", "));
                }
                if !self.collections.is_empty() {
                    ui.label("Masukkan ke koleksi:");
                    let cols = self.collections.clone();
                    for col in cols.into_iter().take(12) {
                        if ui.button(&col.name).clicked() {
                            match self.db.add_to_collections(
                                std::slice::from_ref(&r.id),
                                std::slice::from_ref(&col.id),
                            ) {
                                Ok(()) => {
                                    self.status_message = format!(
                                        "'{}' dimasukkan ke koleksi '{}'.",
                                        r.title, col.name
                                    );
                                    self.refresh_library_view();
                                }
                                Err(e) => {
                                    self.status_message = format!("Gagal menautkan koleksi: {e}")
                                }
                            }
                        }
                    }
                }
            }

            RightTab::Notes => {
                ui.horizontal(|ui| {
                    if ui.button(tr(lang, "Buka PDF")).clicked() {
                        self.open_pdf_for_selected();
                    }
                    if self.pdf_reader.open {
                        ui.colored_label(
                            pal.accent,
                            format!("PDF terbuka: hal. {}", self.pdf_reader.current_page_1),
                        );
                        if ui.button("Pakai halaman PDF aktif").clicked() {
                            self.note_page_input = self.pdf_reader.current_page_1;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(tr(lang, "Halaman PDF"));
                    ui.add(egui::DragValue::new(&mut self.note_page_input).range(0..=1_000_000));
                });
                ui.label(tr(lang, "Teks kutipan dari PDF (opsional)"));
                ui.add(
                    egui::TextEdit::multiline(&mut self.note_quote_input)
                        .desired_rows(2)
                        .desired_width(ui.available_width()),
                );
                ui.label(tr(lang, "Tulis catatan Markdown sederhana..."));
                ui.add(
                    egui::TextEdit::multiline(&mut self.note_text_input)
                        .desired_rows(4)
                        .desired_width(ui.available_width()),
                );
                ui.horizontal(|ui| {
                    let lbl = if self.note_edit_id.is_some() {
                        "Simpan Edit Catatan"
                    } else {
                        tr(lang, "Simpan Catatan")
                    };
                    if ui.button(lbl).clicked() {
                        self.save_current_note();
                    }
                    if self.note_edit_id.is_some() && ui.button(tr(lang, "Batalkan")).clicked() {
                        self.note_edit_id = None;
                        self.note_text_input.clear();
                        self.note_quote_input.clear();
                    }
                });
                ui.separator();

                let notes = self.notes_cache.clone();
                let mut del_id: Option<String> = None;
                let mut copy_note = None;
                egui::ScrollArea::vertical()
                    .id_salt("notes_list_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if notes.is_empty() {
                            ui.colored_label(
                                pal.text_secondary,
                                "Belum ada catatan untuk referensi ini. Catatan juga ikut terindeks di pencarian FTS5!",
                            );
                        }
                        for n in &notes {
                            ui.group(|ui| {
                                let p_lbl = n
                                    .page_number
                                    .map(|p| format!("Halaman {}", p))
                                    .unwrap_or_else(|| "Umum (tanpa halaman)".to_string());
                                ui.colored_label(pal.accent, p_lbl);
                                if let Some(q) = &n.quoted_text {
                                    ui.colored_label(pal.text_secondary, format!("\"{}\"", q));
                                }
                                ui.label(&n.content_md);
                                ui.horizontal(|ui| {
                                    if ui.button(tr(lang, "Salin Kutipan + Sitasi")).clicked() {
                                        copy_note = Some(n.clone());
                                    }
                                    if ui.button("Edit").clicked() {
                                        self.start_edit_note(n);
                                    }
                                    if ui.button(tr(lang, "Hapus")).clicked() {
                                        del_id = Some(n.id.clone());
                                    }
                                });
                            });
                        }
                    });
                if let Some(cn) = copy_note {
                    match self.note_quote_with_citation(&cn) {
                        Ok(text) => {
                            ui.ctx().copy_text(text.clone());
                            self.status_message =
                                format!("Kutipan + sitasi disalin ke clipboard: {text}");
                        }
                        Err(e) => self.status_message = e,
                    }
                }
                if let Some(id) = del_id {
                    self.delete_note_by_id(&id);
                }
            }

            RightTab::Details => {
                let sel_id_now = self.selected_id.clone();
                if self.edit_form_for != sel_id_now {
                    self.edit_form = EditForm::from_reference(&r);
                    self.edit_form_for = sel_id_now;
                }
                egui::ScrollArea::vertical()
                    .id_salt("right_details_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        render_edit_form_fields(ui, &mut self.edit_form, "details_form", lang);
                        ui.add_space(6.0);
                        if ui.button(tr(lang, "Simpan Perubahan")).clicked() {
                            self.save_edit_form_for_selected();
                        }
                        ui.separator();
                        ui.label("Lampirkan file PDF dari disk ke referensi ini:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.attach_pdf_path_input)
                                .hint_text("Path lengkap file .pdf")
                                .desired_width(ui.available_width()),
                        );
                        ui.horizontal(|ui| {
                            if supports_native_dialog() && ui.button("Browse...").clicked() {
                                if let Some(p) = pick_file("Pilih PDF", "PDF", &["pdf"]) {
                                    self.attach_pdf_path_input = p.display().to_string();
                                }
                            }
                            if ui.button("Lampirkan PDF").clicked() {
                                if self.attach_pdf_path_input.trim().is_empty() {
                                    self.status_message =
                                        "Isi path file PDF terlebih dahulu.".to_string();
                                } else {
                                    let p = PathBuf::from(self.attach_pdf_path_input.trim());
                                    self.attach_pdf_to_selected(&p);
                                }
                            }
                        });
                    });
            }
        }
    }
}
