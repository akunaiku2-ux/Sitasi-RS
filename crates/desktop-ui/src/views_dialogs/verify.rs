//! Verifikasi metadata (`show_verify_window`).

use super::*;

impl SitasiRsApp {
    pub(crate) fn show_verify_window(&mut self, ctx: &egui::Context) {
        if !self.verify.open {
            return;
        }
        if !self.verify.tex_attempted {
            self.verify.tex_attempted = true;
            if let Some(p) = &self.verify.source_pdf {
                if let Ok(bytes) = std::fs::read(p) {
                    if let Ok(bitmaps) =
                        sitasirs_pdf_pipeline::render_pages_from_bytes(&bytes, &[0], 420)
                    {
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
                                "verify_pdf_page1_tex",
                                img,
                                egui::TextureOptions::LINEAR,
                            );
                            self.verify.pdf_tex = Some(tex);
                        }
                    }
                }
            }
        }

        let l = &self.verify.left_local;
        let r = &self.verify.right_cand;
        let authors_l = crate::authors_short_text(l);
        let authors_r = crate::authors_short_text(r);
        let left_vals = [
            l.title.clone(),
            authors_l,
            l.year.map(|y| y.to_string()).unwrap_or_default(),
            l.container_title.clone(),
            l.volume.clone(),
            l.issue.clone(),
            l.pages.clone(),
            l.doi.clone(),
            l.publisher.clone(),
            l.abstract_text.clone(),
        ];
        let right_vals = [
            r.title.clone(),
            authors_r,
            r.year.map(|y| y.to_string()).unwrap_or_default(),
            r.container_title.clone(),
            r.volume.clone(),
            r.issue.clone(),
            r.pages.clone(),
            r.doi.clone(),
            r.publisher.clone(),
            r.abstract_text.clone(),
        ];
        let labels = [
            "Judul",
            "Penulis",
            "Tahun",
            "Jurnal / Wadah",
            "Volume",
            "Issue",
            "Halaman",
            "DOI",
            "Penerbit",
            "Abstrak",
        ];
        let mut rows_data: Vec<(String, String, String, bool)> = Vec::new();
        for i in 0..10_usize {
            rows_data.push((
                labels[i].to_string(),
                left_vals[i].clone(),
                right_vals[i].clone(),
                choice_at(&self.verify.choices, i),
            ));
        }

        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let title = tr(lang, "Verifikasi Metadata (Side-by-Side)");
        let mut open = self.verify.open;
        let mut to_toggle: Vec<(usize, bool)> = Vec::new();
        let mut set_all_right = false;
        let mut save_clicked = false;
        let mut fetch_online_now = false;
        let mut new_cand_idx: Option<usize> = None;

        let vp = ctx.viewport_rect();
        let modal_w = (vp.width() - 64.0).clamp(640.0, 960.0);
        let modal_max_h = (vp.height() - 108.0).clamp(420.0, 660.0);
        let has_pdf_preview = self.verify.source_pdf.is_some();

        egui::Window::new(title)
            .id(egui::Id::unique("win_verify_side_by_side"))
            .title_bar(false)
            .resizable(false)
            .movable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .fixed_size(egui::vec2(modal_w, modal_max_h))
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::dialog_header(ui, &pal, title, &mut open);
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 7.0;
                    if !self.verify.note.trim().is_empty() {
                        ui.label(
                            egui::RichText::new(&self.verify.note)
                                .size(12.0)
                                .color(pal.text_secondary),
                        );
                    }
                    ui.horizontal(|ui| {
                        crate::icons::paint_status_dot(
                            ui,
                            crate::theme::verification_color(&pal, &self.verify.left_local),
                            4.0,
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {} (Skor {})",
                                tr(lang, "Status saat ini"),
                                tr(
                                    lang,
                                    crate::theme::verification_status_label(&self.verify.left_local)
                                ),
                                self.verify.left_local.confidence_score
                            ))
                            .size(12.0)
                            .color(pal.text_main),
                        );
                        if self.verify.is_new_item {
                            ui.colored_label(pal.accent, tr(lang, "(Item baru — belum tersimpan)"));
                        }
                    });
                    if self.verify.is_scanned {
                        ui.colored_label(
                            pal.needs_review,
                            tr(
                                lang,
                                "PDF terdeteksi hasil pindai (scan) — cocokkan metadata secara manual.",
                            ),
                        );
                    }

                    if !self.verify.candidates.is_empty() {
                        let mut chosen = self
                            .verify
                            .cand_index
                            .min(self.verify.candidates.len() - 1);
                        let cb_w = (modal_w - 40.0).max(260.0);
                        egui::ComboBox::from_id_salt("verify_cand_cb")
                            .width(cb_w)
                            .truncate()
                            .selected_text(format!(
                                "Kandidat #{}: {}",
                                chosen + 1,
                                self.verify.candidates[chosen].title
                            ))
                            .show_ui(ui, |ui| {
                                for (i, c) in self.verify.candidates.iter().enumerate() {
                                    let lbl = format!(
                                        "#{} — {} ({}) {}",
                                        i + 1,
                                        c.title,
                                        c.year
                                            .map(|y| y.to_string())
                                            .unwrap_or_else(|| "-".to_string()),
                                        c.doi
                                    );
                                    ui.selectable_value(&mut chosen, i, lbl);
                                }
                            });
                        if chosen != self.verify.cand_index {
                            new_cand_idx = Some(chosen);
                        }
                    }

                    ui.horizontal(|ui| {
                        if secondary_button(
                            ui,
                            &pal,
                            tr(lang, "Ambil Metadata Online"),
                            true,
                        )
                        .clicked()
                        {
                            fetch_online_now = true;
                        }
                        if secondary_button(ui, &pal, tr(lang, "Pilih Semua Online"), true)
                            .clicked()
                        {
                            set_all_right = true;
                        }
                        if has_pdf_preview {
                            ui.checkbox(
                                &mut self.verify.attach_pdf_after,
                                tr(lang, "Salin PDF ke folder pdfs/ & tautkan"),
                            );
                        }
                    });
                    ui.separator();

                    let body_h = (modal_max_h - 210.0).max(220.0);
                    let draw_fields = |ui: &mut egui::Ui,
                                       avail_w: f32,
                                       to_toggle: &mut Vec<(usize, bool)>| {
                        let col_check = 26.0;
                        let col_field = 92.0;
                        let col_val = ((avail_w - col_check - col_field - 42.0) * 0.5).max(130.0);

                        egui::ScrollArea::vertical()
                            .id_salt("verify_fields_grid_scroll")
                            .max_height(body_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui::Grid::new("verify_fields_grid")
                                    .num_columns(4)
                                    .spacing([10.0, 8.0])
                                    .striped(true)
                                    .min_col_width(24.0)
                                    .show(ui, |ui| {
                                        // Ikon vektor, bukan glif teks (audit U-P3-02).
                                        let (ir, _) = ui.allocate_exact_size(
                                            egui::Vec2::new(12.0, 12.0),
                                            egui::Sense::hover(),
                                        );
                                        paint_icon(
                                            ui.painter(),
                                            ir,
                                            IconKind::Check,
                                            pal.text_secondary,
                                        );
                                        ui.label(
                                            egui::RichText::new("Bidang")
                                                .size(11.5)
                                                .strong()
                                                .color(pal.text_secondary),
                                        );
                                        ui.label(
                                            egui::RichText::new("Lokal")
                                                .size(11.5)
                                                .strong()
                                                .color(pal.text_secondary),
                                        );
                                        ui.label(
                                            egui::RichText::new("Online")
                                                .size(11.5)
                                                .strong()
                                                .color(pal.accent),
                                        );
                                        ui.end_row();

                                        for (i, item) in rows_data.iter().enumerate() {
                                            let mut v = item.3;
                                            if ui.checkbox(&mut v, "").changed() {
                                                to_toggle.push((i, v));
                                            }
                                            ui.add_sized(
                                                [col_field, 18.0],
                                                egui::Label::new(
                                                    egui::RichText::new(&item.0)
                                                        .size(11.5)
                                                        .strong()
                                                        .color(pal.text_secondary),
                                                )
                                                .wrap(),
                                            );
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(col_val, 0.0),
                                                egui::Layout::top_down(egui::Align::LEFT),
                                                |ui| {
                                                    let txt = if item.1.is_empty() {
                                                        "—"
                                                    } else {
                                                        item.1.as_str()
                                                    };
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(txt)
                                                                .size(12.0)
                                                                .color(pal.text_main),
                                                        )
                                                        .wrap(),
                                                    );
                                                },
                                            );
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(col_val, 0.0),
                                                egui::Layout::top_down(egui::Align::LEFT),
                                                |ui| {
                                                    let txt = if item.2.is_empty() {
                                                        "—"
                                                    } else {
                                                        item.2.as_str()
                                                    };
                                                    let color = if v {
                                                        pal.accent
                                                    } else {
                                                        pal.text_secondary
                                                    };
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(txt)
                                                                .size(12.0)
                                                                .color(color),
                                                        )
                                                        .wrap(),
                                                    );
                                                },
                                            );
                                            ui.end_row();
                                        }
                                    });
                            });
                    };

                    if has_pdf_preview {
                        let pdf_w = ((modal_w - 48.0) * 0.36).max(220.0);
                        let field_w = (modal_w - 48.0 - pdf_w - 16.0).max(360.0);
                        ui.horizontal_top(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(pdf_w, body_h),
                                egui::Layout::top_down(egui::Align::LEFT),
                                |ui| {
                                    egui::ScrollArea::vertical()
                                        .id_salt("verify_left_pdf_scroll")
                                        .max_height(body_h)
                                        .show(ui, |ui| {
                                            if let Some(tex) = &self.verify.pdf_tex {
                                                let sz = tex.resolution_vec2();
                                                let scale = (pdf_w / sz.x.max(1.0)).min(1.0);
                                                ui.add(egui::Image::new(
                                                    egui::load::SizedTexture::new(
                                                        tex.id(),
                                                        sz * scale,
                                                    ),
                                                ));
                                            } else {
                                                ui.colored_label(
                                                    pal.needs_review,
                                                    tr(
                                                        lang,
                                                        "Pratinjau PDF belum tersedia untuk berkas ini.",
                                                    ),
                                                );
                                            }
                                            if let Some(src) = &self.verify.source_pdf {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{} ({} hal.)",
                                                        src.file_name()
                                                            .and_then(|s| s.to_str())
                                                            .unwrap_or("PDF"),
                                                        self.verify.page_count
                                                    ))
                                                    .size(11.0)
                                                    .color(pal.text_secondary),
                                                );
                                            }
                                        });
                                },
                            );
                            ui.separator();
                            ui.allocate_ui_with_layout(
                                egui::vec2(field_w, body_h),
                                egui::Layout::top_down(egui::Align::LEFT),
                                |ui| {
                                    draw_fields(ui, field_w, &mut to_toggle);
                                },
                            );
                        });
                    } else {
                        draw_fields(ui, modal_w - 32.0, &mut to_toggle);
                    }

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);
                    let save_lbl = if has_pdf_preview {
                        tr(lang, "Terapkan & Lampirkan PDF")
                    } else {
                        tr(lang, "Terapkan Perubahan")
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if primary_button(ui, &pal, save_lbl, true).clicked() {
                            save_clicked = true;
                        }
                        if secondary_button(ui, &pal, tr(lang, "Batalkan"), true).clicked() {
                            self.verify.open = false;
                        }
                    });
                });
            });

        for (idx, val) in to_toggle {
            set_choice_by_idx(&mut self.verify.choices, idx, val);
        }
        if set_all_right {
            self.verify.choices = FieldChoices::all_right();
        }
        if let Some(idx) = new_cand_idx {
            self.verify.cand_index = idx;
            if let Some(c) = self.verify.candidates.get(idx).cloned() {
                self.verify.right_cand = c;
            }
        }
        if fetch_online_now {
            self.worker.submit(WorkerJob::VerifyOnline {
                reference: self.verify.left_local.clone(),
                creds: self.lookup_creds(),
                max_http_response_mb: self.cfg.max_http_response_mb,
                http_timeout_seconds: self.cfg.http_timeout_seconds,
            });
        }
        self.verify.open = open && self.verify.open;
        if save_clicked {
            self.save_verify_result();
        }
    }
}
