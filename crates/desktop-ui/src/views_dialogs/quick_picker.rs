//! Quick Citation Picker (`show_quick_picker_window`).

use super::*;

impl SitasiRsApp {
    pub(crate) fn show_quick_picker_window(&mut self, ctx: &egui::Context) {
        if !self.picker_open {
            return;
        }
        self.refresh_picker_results();
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let mut open = self.picker_open;
        let mut add_idx_list: Vec<usize> = Vec::new();
        let mut remove_ids: Vec<String> = Vec::new();
        let mut insert_now = false;
        let mut copy_now = false;
        let mut open_library_now = false;

        egui::Window::new(tr(lang, "Quick Citation Picker — SitasiRS"))
            .id(egui::Id::unique("win_quick_picker"))
            .title_bar(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_size(egui::vec2(680.0, 520.0))
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .order(egui::Order::Foreground)
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::dialog_header(
                    ui,
                    &pal,
                    tr(lang, "Quick Citation Picker — SitasiRS"),
                    &mut open,
                );
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    ui.colored_label(
                        pal.text_secondary,
                        tr(
                            lang,
                            "↑/↓ pilih item · Tab tambah ke multi-sitasi · Enter sisipkan ke Word · Esc tutup",
                        ),
                    );
                    ui.horizontal(|ui| {
                        ui.label(tr(lang, "Cari:"));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.picker_query)
                                .hint_text(tr(lang, "Judul, penulis, DOI, citekey..."))
                                .desired_width(320.0),
                        );
                        if !ui.ctx().memory(|m| m.focused().is_some()) {
                            r.request_focus();
                        }
                        if r.changed() {
                            self.picker_query_key.clear();
                            self.picker_cursor = 0;
                        }
                        if ui.button(tr(lang, "Cari Ulang")).clicked() {
                            self.picker_query_key.clear();
                        }
                    });
                    self.refresh_picker_results();

                    egui::ScrollArea::vertical()
                        .id_salt("picker_results_scroll")
                        .max_height(165.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let max_idx = self.picker_results.len().saturating_sub(1);
                            self.picker_cursor = self.picker_cursor.min(max_idx);
                            for (idx, r) in self.picker_results.iter().enumerate().take(200) {
                                ui.horizontal(|ui| {
                                    if ui.small_button("+").clicked() {
                                        add_idx_list.push(idx);
                                    }
                                    if ui
                                        .selectable_label(
                                            idx == self.picker_cursor,
                                            format!(
                                                "{} — {}",
                                                crate::authors_short_text(r),
                                                r.title
                                            ),
                                        )
                                        .clicked()
                                    {
                                        self.picker_cursor = idx;
                                    }
                                    if r.retraction_status
                                        != sitasirs_core_model::RetractionStatus::None
                                    {
                                        ui.colored_label(pal.unresolved, tr(lang, "Retraksi!"));
                                    }
                                });
                            }
                            if self.picker_results.is_empty() {
                                ui.label(tr(lang, "Tidak ada referensi yang cocok."));
                            }
                        });

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "{} ({})",
                            tr(lang, "Dipilih untuk sitasi"),
                            self.picker_selected.len()
                        ));
                        if ui.small_button(tr(lang, "Bersihkan pilihan")).clicked() {
                            self.picker_selected.clear();
                        }
                    });
                    let chosen = self.picker_selected.clone();
                    for r in &chosen {
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "{} ({}) — {}",
                                crate::authors_short_text(r),
                                r.year
                                    .map(|y| y.to_string())
                                    .unwrap_or_else(|| "n.d.".to_string()),
                                r.citekey
                            ));
                            if ui.small_button(tr(lang, "Hapus")).clicked() {
                                remove_ids.push(r.id.clone());
                            }
                        });
                    }

                    let any_retracted = self.picker_selected.iter().any(|r| {
                        r.retraction_status != sitasirs_core_model::RetractionStatus::None
                    });
                    if any_retracted {
                        ui.colored_label(
                            pal.unresolved,
                            tr(
                                lang,
                                "PERINGATAN: Referensi terpilih berstatus retraksi (Retracted)! Periksa sebelum mengutip.",
                            ),
                        );
                    }

                    ui.horizontal(|ui| {
                        ui.label(tr(lang, "Mode Sitasi"));
                        egui::ComboBox::from_id_salt("picker_mode_cb")
                            .selected_text(match self.picker_mode {
                                PickerMode::Normal => tr(lang, "Normal (dengan penulis)"),
                                PickerMode::Narrative => tr(lang, "Narrative (Penulis (tahun))"),
                                PickerMode::SuppressAuthor => tr(lang, "Tanpa Penulis ((tahun))"),
                            })
                            .show_ui(ui, |ui| {
                                for (m, lbl) in [
                                    (PickerMode::Normal, tr(lang, "Normal (dengan penulis)")),
                                    (
                                        PickerMode::Narrative,
                                        tr(lang, "Narrative (Penulis (tahun))"),
                                    ),
                                    (
                                        PickerMode::SuppressAuthor,
                                        tr(lang, "Tanpa Penulis ((tahun))"),
                                    ),
                                ] {
                                    ui.selectable_value(&mut self.picker_mode, m, lbl);
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.label(tr(lang, "Halaman/Bab"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.picker_locator)
                                .hint_text(tr(lang, "mis. 23 atau Bab 3"))
                                .desired_width(95.0),
                        );
                        ui.label(tr(lang, "Prefiks"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.picker_prefix)
                                .hint_text(tr(lang, "Lihat juga "))
                                .desired_width(90.0),
                        );
                        ui.label(tr(lang, "Sufiks"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.picker_suffix)
                                .hint_text(tr(lang, ", penekanan"))
                                .desired_width(90.0),
                        );
                    });

                    if !self.picker_selected.is_empty() {
                        let inputs = format_inputs_for(
                            &self.picker_selected,
                            self.picker_mode,
                            &self.picker_locator,
                            &self.picker_prefix,
                            &self.picker_suffix,
                        );
                        let style = self.cfg.csl_style_id.clone();
                        let loc = self.cfg.csl_locale.clone();
                        let custom = self.layout.csl_styles_dir();
                        if let Ok(engine) = CslEngine::load(&style, Some(custom.as_path()), &loc) {
                            if let Ok(ft) = engine.format_citation(&inputs) {
                                ui.group(|ui| {
                                    ui.colored_label(
                                        pal.text_secondary,
                                        format!("{} ({style}):", tr(lang, "Pratinjau")),
                                    );
                                    ui.label(&ft.plain);
                                });
                            }
                        }
                    }

                    ui.horizontal(|ui| {
                        if ui.button(tr(lang, "Sisipkan Sitasi")).clicked() {
                            insert_now = true;
                        }
                        if ui.button(tr(lang, "Salin Sitasi (Teks)")).clicked() {
                            copy_now = true;
                        }
                        if ui.button(tr(lang, "Buka Library Utama")).clicked() {
                            open_library_now = true;
                        }
                    });
                });
            });

        for idx in add_idx_list {
            if let Some(r) = self.picker_results.get(idx).cloned() {
                if !self.picker_selected.iter().any(|s| s.id == r.id) {
                    self.picker_selected.push(r);
                }
            }
        }
        for rid in remove_ids {
            self.picker_selected.retain(|r| r.id != rid);
        }

        let mut kb_insert = false;
        if open {
            let (up, down, enter_key, esc_key) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::ArrowDown),
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            let tab_key = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab));

            let n_res = self.picker_results.len();
            if down && n_res > 0 {
                self.picker_cursor = (self.picker_cursor + 1).min(n_res.saturating_sub(1));
            }
            if up && n_res > 0 {
                self.picker_cursor = self.picker_cursor.saturating_sub(1);
            }
            if tab_key {
                if let Some(r) = self.picker_results.get(self.picker_cursor).cloned() {
                    if !self.picker_selected.iter().any(|s| s.id == r.id) {
                        self.picker_selected.push(r);
                    }
                    if n_res > 0 {
                        self.picker_cursor = (self.picker_cursor + 1).min(n_res.saturating_sub(1));
                    }
                }
            }
            if enter_key {
                kb_insert = true;
            }
            if esc_key {
                open = false;
            }
        }

        self.picker_open = open;
        if open_library_now {
            self.picker_open = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.status_message =
                "Jendela Library Utama SitasiRS dibuka dan difokuskan.".to_string();
        }

        let refs_to_insert: Vec<sitasirs_core_model::Reference> =
            if (insert_now || kb_insert) && self.picker_selected.is_empty() {
                self.picker_results
                    .get(self.picker_cursor)
                    .cloned()
                    .into_iter()
                    .collect()
            } else if insert_now || kb_insert {
                self.picker_selected.clone()
            } else {
                Vec::new()
            };

        let style = self.cfg.csl_style_id.clone();
        let loc = self.cfg.csl_locale.clone();
        let custom = self.layout.csl_styles_dir();

        if copy_now {
            let refs_sel: Vec<sitasirs_core_model::Reference> = if self.picker_selected.is_empty() {
                self.picker_results
                    .get(self.picker_cursor)
                    .cloned()
                    .into_iter()
                    .collect()
            } else {
                self.picker_selected.clone()
            };
            if refs_sel.is_empty() {
                self.status_message = tr(
                    lang,
                    "Pilih minimal satu referensi terlebih dahulu (klik '+' atau tekan Tab).",
                )
                .to_string();
            } else {
                match CslEngine::load(&style, Some(custom.as_path()), &loc) {
                    Ok(engine) => {
                        let inputs = format_inputs_for(
                            &refs_sel,
                            self.picker_mode,
                            &self.picker_locator,
                            &self.picker_prefix,
                            &self.picker_suffix,
                        );
                        match engine.format_citation(&inputs) {
                            Ok(ft) => {
                                ctx.copy_text(ft.plain.clone());
                                self.show_toast(format!(
                                    "{} {}",
                                    tr(lang, "Sitasi disalin ke clipboard:"),
                                    ft.plain
                                ));
                            }
                            Err(e) => {
                                self.status_message =
                                    format!("{} {e}", tr(lang, "Gagal format sitasi:"));
                            }
                        }
                    }
                    Err(e) => {
                        self.status_message =
                            format!("{} '{style}': {e}", tr(lang, "Gagal memuat gaya:"));
                    }
                }
            }
        }

        if insert_now || kb_insert {
            if refs_to_insert.is_empty() {
                self.status_message = tr(
                    lang,
                    "Pilih minimal satu referensi terlebih dahulu (klik '+' atau tekan Tab).",
                )
                .to_string();
            } else {
                match CslEngine::load(&style, Some(custom.as_path()), &loc) {
                    Ok(engine) => {
                        let mut target = BridgeWordTarget {
                            bridge: &mut self.word_bridge,
                        };
                        match insert_citations_in_port(
                            &mut target,
                            &engine,
                            &refs_to_insert,
                            self.picker_mode,
                            &self.picker_locator,
                            &self.picker_prefix,
                            &self.picker_suffix,
                        ) {
                            Ok(cit) => {
                                self.status_message = format!(
                                    "{} {cit}",
                                    tr(lang, "Sitasi berhasil disisipkan ke dokumen Word:")
                                );
                                self.picker_open = false;
                            }
                            Err(e) => {
                                self.status_message =
                                    format!("{} {e}", tr(lang, "Gagal menyisipkan ke Word:"));
                            }
                        }
                    }
                    Err(e) => {
                        self.status_message =
                            format!("{} '{style}': {e}", tr(lang, "Gagal memuat gaya:"));
                    }
                }
            }
        }
    }
}
