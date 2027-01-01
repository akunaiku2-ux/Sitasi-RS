//! Pembaca PDF (`show_pdf_reader_window`).

use super::*;

impl SitasiRsApp {
    pub(crate) fn show_pdf_reader_window(&mut self, ctx: &egui::Context) {
        if !self.pdf_reader.open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let pc_init = self.pdf_reader.page_count.max(1);
        self.pdf_reader.current_page_1 = self.pdf_reader.current_page_1.clamp(1, pc_init);
        let page_at_start = self.pdf_reader.current_page_1;

        // Pintasan keyboard halaman & zoom di dalam PDF Reader (nonaktif saat mengetik di kolom teks).
        if !ctx.egui_wants_keyboard_input() {
            ctx.input(|i| {
                let cmd = i.modifiers.ctrl || i.modifiers.command;
                if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp) {
                    self.pdf_reader.current_page_1 =
                        self.pdf_reader.current_page_1.saturating_sub(1).max(1);
                } else if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::PageDown)
                {
                    self.pdf_reader.current_page_1 =
                        (self.pdf_reader.current_page_1 + 1).min(pc_init);
                } else if i.key_pressed(egui::Key::Home) {
                    self.pdf_reader.current_page_1 = 1;
                } else if i.key_pressed(egui::Key::End) {
                    self.pdf_reader.current_page_1 = pc_init;
                } else if cmd && i.key_pressed(egui::Key::Equals) {
                    self.pdf_reader.zoom_pct = (self.pdf_reader.zoom_pct + 10).min(260);
                } else if cmd && i.key_pressed(egui::Key::Minus) {
                    self.pdf_reader.zoom_pct = self.pdf_reader.zoom_pct.saturating_sub(10).max(40);
                } else if cmd && i.key_pressed(egui::Key::Num0) {
                    self.pdf_reader.zoom_pct = 100;
                }
            });
        }

        // Render halaman hanya bila halaman atau zoom berubah (tidak di dalam loop repaint kosong).
        let max_w_i32 = ((self.pdf_reader.zoom_pct as i32).clamp(40, 260) * 7).clamp(200, 2200);
        let mw_u32 = max_w_i32 as u32;
        let cur_page = self.pdf_reader.current_page_1;
        let need_render = match &self.pdf_reader.texture {
            Some((p, mw, _)) => *p != cur_page || *mw != mw_u32,
            None => true,
        };
        if need_render {
            if let Some(bytes) = self.pdf_reader.bytes.as_ref().map(|b| b.as_slice()) {
                let idx0 = cur_page.saturating_sub(1);
                match sitasirs_pdf_pipeline::render_pages_from_bytes(bytes, &[idx0], max_w_i32) {
                    Ok(bitmaps) => {
                        if let Some(bmp) = bitmaps.into_iter().next() {
                            let (rgba_px, _) = bmp.rgba.as_chunks::<4>();
                            let mut pixels: Vec<egui::Color32> = Vec::with_capacity(rgba_px.len());
                            for &[r, g, b, a] in rgba_px {
                                pixels.push(egui::Color32::from_rgba_unmultiplied(r, g, b, a));
                            }
                            let img = egui::ColorImage::new(
                                [bmp.width as usize, bmp.height as usize],
                                pixels,
                            );
                            let tex = ctx.load_texture(
                                format!("pdf_reader_page_{cur_page}"),
                                img,
                                egui::TextureOptions::LINEAR,
                            );
                            self.pdf_reader.texture = Some((cur_page, mw_u32, tex));
                            self.pdf_reader.error = None;
                        } else {
                            self.pdf_reader.error = Some(
                                "PDFium tidak menghasilkan bitmap untuk halaman ini.".to_string(),
                            );
                        }
                    }
                    Err(e) => {
                        self.pdf_reader.error =
                            Some(format!("{} {e}", tr(lang, "Render PDFium gagal:")));
                    }
                }
            }
        }

        let title = format!(
            "{} — {}",
            tr(lang, "Pembaca PDF SitasiRS"),
            self.pdf_reader.title
        );
        let mut open = self.pdf_reader.open;
        let mut run_search = false;
        let mut clear_search = false;
        let mut jump_to: Option<u32> = None;
        let mut save_note_here = false;
        let mut copy_note_idx: Option<usize> = None;
        let mut edit_note_idx: Option<usize> = None;
        let cur_page_for_notes = cur_page;
        let page_notes: Vec<sitasirs_core_model::Note> = self
            .notes_cache
            .iter()
            .filter(|n| n.page_number == Some(cur_page_for_notes))
            .cloned()
            .collect();
        let has_selected_ref = self.selected_id.is_some();

        egui::Window::new(&title)
            .id(egui::Id::unique("win_pdf_reader"))
            .title_bar(false)
            .default_size(egui::vec2(1040.0, 760.0))
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::dialog_header(ui, &pal, &title, &mut open);
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui
                            .button("<")
                            .on_hover_text(tr(lang, "Halaman sebelumnya (Panah Kiri / PgUp)"))
                            .clicked()
                            && self.pdf_reader.current_page_1 > 1
                        {
                            self.pdf_reader.current_page_1 -= 1;
                        }
                        let pc = self.pdf_reader.page_count.max(1);
                        ui.add(
                            egui::DragValue::new(&mut self.pdf_reader.current_page_1).range(1..=pc),
                        );
                        if ui
                            .button(">")
                            .on_hover_text(tr(lang, "Halaman berikutnya (Panah Kanan / PgDn)"))
                            .clicked()
                            && self.pdf_reader.current_page_1 < pc
                        {
                            self.pdf_reader.current_page_1 += 1;
                        }
                        ui.label(format!(
                            "{} {} / {}",
                            tr(lang, "Halaman"),
                            self.pdf_reader.current_page_1,
                            pc
                        ));
                        ui.separator();
                        ui.label(tr(lang, "Zoom"));
                        if ui
                            .button("-")
                            .on_hover_text(tr(lang, "Perkecil (Ctrl+-)"))
                            .clicked()
                        {
                            self.pdf_reader.zoom_pct =
                                self.pdf_reader.zoom_pct.saturating_sub(10).max(40);
                        }
                        ui.add(egui::DragValue::new(&mut self.pdf_reader.zoom_pct).range(40..=260));
                        ui.label("%");
                        if ui
                            .button("+")
                            .on_hover_text(tr(lang, "Perbesar (Ctrl+=)"))
                            .clicked()
                        {
                            self.pdf_reader.zoom_pct = (self.pdf_reader.zoom_pct + 10).min(260);
                        }
                        if ui
                            .small_button("100%")
                            .on_hover_text(tr(lang, "Reset zoom 100% (Ctrl+0)"))
                            .clicked()
                        {
                            self.pdf_reader.zoom_pct = 100;
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label(tr(lang, "Cari di PDF:"));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.pdf_reader.search_input)
                                .hint_text(tr(lang, "Kata atau frasa di dalam PDF (luring)..."))
                                .desired_width(300.0),
                        );
                        let enter_search = (r.lost_focus() || r.has_focus())
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.button(tr(lang, "Cari")).clicked() || enter_search {
                            run_search = true;
                        }
                        if ui.small_button(tr(lang, "Reset")).clicked() {
                            clear_search = true;
                        }
                        if !self.pdf_reader.search_info.is_empty() {
                            ui.colored_label(pal.text_secondary, &self.pdf_reader.search_info);
                        }
                    });
                    if !self.pdf_reader.search_hits.is_empty() {
                        let hits_snapshot = self.pdf_reader.search_hits.clone();
                        ui.horizontal_wrapped(|ui| {
                            ui.label(tr(lang, "Halaman cocok (klik untuk loncat):"));
                            for pg in hits_snapshot {
                                if ui.small_button(format!("p. {pg}")).clicked() {
                                    jump_to = Some(pg);
                                }
                            }
                        });
                    }

                    if let Some(p) = &self.pdf_reader.pdf_path {
                        ui.colored_label(pal.text_secondary, p.display().to_string());
                    }
                    if let Some(err) = &self.pdf_reader.error {
                        ui.colored_label(pal.unresolved, err);
                    }
                    ui.separator();

                    ui.columns(2, |cols| {
                        let (left_arr, right_arr) = cols.split_at_mut(1);
                        let left = &mut left_arr[0];
                        let right = &mut right_arr[0];

                        egui::ScrollArea::both()
                            .id_salt("pdf_reader_scroll")
                            .auto_shrink([false, false])
                            .max_height(590.0)
                            .show(left, |ui| {
                                if let Some((_, _, tex)) = &self.pdf_reader.texture {
                                    let sz = tex.resolution_vec2();
                                    ui.add(egui::Image::new(egui::load::SizedTexture::new(
                                        tex.id(),
                                        sz,
                                    )));
                                } else {
                                    ui.label(tr(lang, "Menyiapkan tampilan PDF..."));
                                }
                            });

                        right.strong(tr(lang, "Panel Catatan PDF (terikat nomor halaman)"));
                        right.colored_label(
                            pal.accent,
                            format!("{} {cur_page_for_notes}", tr(lang, "Halaman aktif:")),
                        );
                        if !has_selected_ref {
                            right.colored_label(
                                pal.needs_review,
                                tr(
                                    lang,
                                    "Pilih referensi pemilik PDF ini di Library Utama agar catatan tertaut ke referensi.",
                                ),
                            );
                        }
                        right.separator();

                        egui::ScrollArea::vertical()
                            .id_salt("pdf_reader_notes_scroll")
                            .max_height(230.0)
                            .auto_shrink([false, false])
                            .show(right, |ui| {
                                if page_notes.is_empty() {
                                    ui.label(tr(lang, "Belum ada catatan untuk halaman ini."));
                                }
                                for (idx, n) in page_notes.iter().enumerate() {
                                    ui.group(|ui| {
                                        if let Some(q) = &n.quoted_text {
                                            ui.colored_label(
                                                pal.text_secondary,
                                                format!("\"{q}\""),
                                            );
                                        }
                                        ui.label(&n.content_md);
                                        ui.horizontal(|ui| {
                                            if ui
                                                .small_button(tr(lang, "Salin Kutipan + Sitasi"))
                                                .clicked()
                                            {
                                                copy_note_idx = Some(idx);
                                            }
                                            if ui.small_button(tr(lang, "Edit")).clicked() {
                                                edit_note_idx = Some(idx);
                                            }
                                        });
                                    });
                                }
                            });

                        right.separator();
                        right.label(tr(lang, "Catatan baru untuk halaman ini:"));
                        right.label(tr(lang, "Nomor halaman:"));
                        right.add(
                            egui::DragValue::new(&mut self.note_page_input).range(0..=1_000_000),
                        );
                        right.label(tr(lang, "Teks kutipan dari PDF (opsional)"));
                        let rw = right.available_width();
                        right.add(
                            egui::TextEdit::multiline(&mut self.note_quote_input)
                                .desired_rows(2)
                                .desired_width(rw),
                        );
                        right.label(tr(lang, "Catatan (Markdown sederhana)"));
                        let rw2 = right.available_width();
                        right.add(
                            egui::TextEdit::multiline(&mut self.note_text_input)
                                .desired_rows(3)
                                .desired_width(rw2),
                        );
                        let save_note_lbl = if self.note_edit_id.is_some() {
                            tr(lang, "Simpan Edit Catatan")
                        } else {
                            tr(lang, "Simpan Catatan")
                        };
                        if right.button(save_note_lbl).clicked() {
                            save_note_here = true;
                        }
                        if right.small_button(tr(lang, "Hapus isian")).clicked() {
                            self.note_text_input.clear();
                            self.note_quote_input.clear();
                            self.note_edit_id = None;
                        }
                    });
                });
            });

        self.pdf_reader.open = open;
        let pc_after = self.pdf_reader.page_count.max(1);
        self.pdf_reader.current_page_1 = self.pdf_reader.current_page_1.clamp(1, pc_after);

        if clear_search {
            self.pdf_reader.search_hits.clear();
            self.pdf_reader.search_info.clear();
        }
        if run_search {
            if self.pdf_reader.search_input.trim().is_empty() {
                self.pdf_reader.search_hits.clear();
                self.pdf_reader.search_info =
                    tr(lang, "Ketik kata/frasa terlebih dahulu.").to_string();
            } else if let Some(bytes) = self.pdf_reader.bytes.as_ref() {
                match sitasirs_pdf_pipeline::search_text_in_pdf_bytes(
                    bytes,
                    &self.pdf_reader.search_input,
                ) {
                    Ok(hits) => {
                        let count = hits.len();
                        self.pdf_reader.search_hits = hits;
                        self.pdf_reader.search_info = format!(
                            "{count} {}",
                            tr(lang, "halaman mengandung kata/frasa tersebut.")
                        );
                        if count == 0 {
                            self.pdf_reader.search_info = tr(
                                lang,
                                "0 halaman cocok (teks PDF mungkin hasil scan tanpa lapisan teks).",
                            )
                            .to_string();
                        }
                    }
                    Err(e) => {
                        self.pdf_reader.search_hits.clear();
                        self.pdf_reader.search_info =
                            format!("{} {e}", tr(lang, "Pencarian gagal:"));
                    }
                }
            }
        }

        if let Some(pg) = jump_to {
            self.pdf_reader.current_page_1 = pg.clamp(1, pc_after);
        }
        let effective_cur_page = self.pdf_reader.current_page_1;
        if self.pdf_reader.current_page_1 != page_at_start {
            self.note_page_input = effective_cur_page;
        }

        if let Some(idx) = edit_note_idx {
            if let Some(n) = page_notes.get(idx) {
                self.start_edit_note(n);
            }
        }
        if save_note_here {
            if self.note_page_input == 0 {
                self.note_page_input = effective_cur_page;
            }
            self.save_current_note();
        }
        if let Some(idx) = copy_note_idx {
            if let Some(n) = page_notes.get(idx) {
                match self.note_quote_with_citation(n) {
                    Ok(text) => {
                        ctx.copy_text(text.clone());
                        self.status_message = format!(
                            "{} {text}",
                            tr(lang, "Kutipan + sitasi disalin ke clipboard:")
                        );
                    }
                    Err(e) => self.status_message = e,
                }
            }
        }
    }
}
