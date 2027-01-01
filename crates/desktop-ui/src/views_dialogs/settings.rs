//! Dialog Pengaturan (`show_settings_window`) beserta tata letak barisnya.

use super::*;

impl SitasiRsApp {
    pub(crate) fn show_settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let styles = self.available_styles.clone();
        let style_label_for = |id: &str| -> String {
            styles
                .iter()
                .find(|(sid, _)| sid == id)
                .map(|(_, lbl)| lbl.as_str())
                .unwrap_or(id)
                .to_string()
        };

        let bounds = crate::widgets::modal_bounds(ctx);
        let scroll_h = ((bounds.height() - 204.0).clamp(192.0, 464.0) / 4.0).floor() * 4.0;

        let frame = egui::Frame::NONE
            .fill(pal.bg_main)
            .stroke(egui::Stroke::new(1.0, pal.border))
            .corner_radius(6_u8)
            .inner_margin(egui::Margin::same(SETTINGS_PAD));

        let mut save_clicked = false;
        let mut cancel_clicked = false;
        // Lebar dialog mengikuti viewport sehingga tidak menutupi hampir seluruh layar pada
        // jendela 960 px (audit U-P3-10).
        let lebar = SETTINGS_INNER_W.min((ctx.viewport_rect().width() - 56.0).max(420.0));

        egui::Window::new(tr(lang, "Pengaturan Aplikasi"))
            .id(egui::Id::unique("sitasirs_settings_modal_v2"))
            .title_bar(false)
            .collapsible(false)
            .resizable(true)
            .movable(false)
            .default_width(lebar)
            .max_width(lebar)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(bounds.center())
            .constrain_to(bounds)
            .frame(frame)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.set_min_width(lebar);

                // ── Header modal dalam padding 22px: judul kiri, tombol tutup kanan ──
                let (hdr, _) = ui.allocate_exact_size(
                    egui::vec2(lebar, 28.0),
                    egui::Sense::hover(),
                );
                ui.painter().text(
                    egui::pos2(hdr.left(), hdr.center().y),
                    egui::Align2::LEFT_CENTER,
                    tr(lang, "Pengaturan Aplikasi"),
                    egui::FontId::proportional(15.5),
                    pal.text_main,
                );
                let close_box = egui::Rect::from_center_size(
                    egui::pos2(hdr.right() - 14.0, hdr.center().y),
                    egui::vec2(28.0, 28.0),
                );
                let close_resp = ui.interact(
                    close_box,
                    egui::Id::unique("settings_modal_close_btn"),
                    egui::Sense::click(),
                );
                if close_resp.hovered() {
                    ui.painter().rect_filled(close_box, 5_u8, pal.row_hover);
                }
                crate::icons::paint_icon(
                    ui.painter(),
                    egui::Rect::from_center_size(close_box.center(), egui::vec2(14.0, 14.0)),
                    crate::icons::IconKind::Close,
                    pal.text_main,
                );
                if close_resp.on_hover_text(tr(lang, "Tutup")).clicked() {
                    cancel_clicked = true;
                }

                settings_divider_row(ui, &pal, lebar, 24.0);

                // ── Isi pengaturan di area scroll terbatas; footer tetap di bawah scroll ──
                egui::ScrollArea::vertical()
                    .id_salt(("settings_scroll_main", self.settings_epoch))
                    .min_scrolled_height(scroll_h)
                    .max_height(scroll_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_width(lebar - 20.0);

                        // 1. Tampilan & Bahasa
                        settings_section_header(
                            ui,
                            &pal,
                            tr(lang, "Tampilan & Bahasa"),
                        );
                        egui::Grid::new("settings_grid_appearance")
                            .num_columns(2)
                            .spacing(egui::vec2(24.0, 12.0))
                            .show(ui, |ui| {
                                settings_label_cell(ui, &pal, tr(lang, "Bahasa antarmuka"));
                                if let Some(v) = segmented_choice(
                                    ui,
                                    &pal,
                                    "ui_lang",
                                    self.settings_draft.language,
                                    &[
                                        (UiLanguage::Indonesian, "Indonesia".to_string()),
                                        (UiLanguage::English, "English".to_string()),
                                    ],
                                    SETTINGS_FIELD_W,
                                ) {
                                    self.settings_draft.language = v;
                                }
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Tema Warna"));
                                if let Some(v) = segmented_choice(
                                    ui,
                                    &pal,
                                    "ui_theme",
                                    self.settings_draft.theme,
                                    &[
                                        (Theme::Light, tr(lang, "Terang")),
                                        (Theme::Dark, tr(lang, "Gelap")),
                                        (Theme::Sepia, tr(lang, "Kertas Sepia")),
                                    ],
                                    SETTINGS_FIELD_W,
                                ) {
                                    self.settings_draft.theme = v;
                                }
                                ui.end_row();
                            });
                        settings_note(
                            ui,
                            &pal,
                            tr(lang, "Perubahan tampilan berlaku setelah disimpan."),
                        );

                        egui::Grid::new("settings_grid_appearance2")
                            .num_columns(2)
                            .spacing(egui::vec2(24.0, 12.0))
                            .show(ui, |ui| {
                                settings_label_cell(ui, &pal, tr(lang, "Tampilan baris padat"));
                                bool_setting_cell(
                                    ui,
                                    &pal,
                                    "compact_rows",
                                    &mut self.settings_draft.compact_rows,
                                    true,
                                    lang,
                                );
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Tautan DOI aktif"));
                                bool_setting_cell(
                                    ui,
                                    &pal,
                                    "doi_as_url",
                                    &mut self.settings_draft.doi_as_url,
                                    true,
                                    lang,
                                );
                                ui.end_row();
                            });
                        settings_note(
                            ui,
                            &pal,
                            tr(lang, "Pilihan DOI hanya mengubah tampilan teks di pratinjau."),
                        );

                        // 2. Gaya Sitasi
                        settings_section_header(ui, &pal, tr(lang, "Gaya Sitasi"));
                        egui::Grid::new("settings_grid_citation")
                            .num_columns(2)
                            .spacing(egui::vec2(24.0, 12.0))
                            .show(ui, |ui| {
                                settings_label_cell(ui, &pal, tr(lang, "Gaya daftar pustaka"));
                                let cur_lbl = style_label_for(&self.settings_draft.csl_style_id);
                                egui::ComboBox::from_id_salt("settings_style_cb")
                                    .width(SETTINGS_FIELD_W)
                                    .truncate()
                                    .selected_text(egui::RichText::new(crate::widgets::ellipsize_text(ui.painter(), &cur_lbl, &egui::FontId::proportional(12.0), SETTINGS_FIELD_W - 48.0)).size(12.0))
                                    .show_ui(ui, |ui| {
                                        ui.set_min_width(SETTINGS_FIELD_W);
                                        for (id, label) in &styles {
                                            ui.selectable_value(
                                                &mut self.settings_draft.csl_style_id,
                                                id.clone(),
                                                label.as_str(),
                                            );
                                        }
                                    });
                                ui.end_row();

                                // Katalog 10.876 gaya CSL tersambung ke UI (audit A-P3-01).
                                settings_label_cell(
                                    ui,
                                    &pal,
                                    tr(lang, "Cari gaya di katalog (10.876)"),
                                );
                                ui.vertical(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.catalog_query)
                                            .hint_text(tr(lang, "mis. apa, ieee, nature"))
                                            .desired_width(SETTINGS_FIELD_W),
                                    );
                                    if self.catalog_hits_key != self.catalog_query {
                                        self.catalog_hits_key = self.catalog_query.clone();
                                        self.catalog_hits =
                                            sitasirs_csl_engine::search_catalog(&self.catalog_query, 8);
                                    }
                                    if !self.catalog_hits.is_empty() {
                                        let hits = self.catalog_hits.clone();
                                        for hit in hits {
                                            let bawaan =
                                                sitasirs_csl_engine::is_bundled(&hit.id);
                                            let label = if bawaan {
                                                format!("{} ✓", hit.title)
                                            } else {
                                                hit.title.clone()
                                            };
                                            let resp = ui.selectable_label(
                                                self.settings_draft.csl_style_id == hit.id,
                                                label,
                                            );
                                            resp.clone().on_hover_text(if bawaan {
                                                tr(lang, "Tersedia di dalam aplikasi").to_string()
                                            } else {
                                                format!(
                                                    "{} {}",
                                                    tr(lang, "Belum diunduh. Sediakan berkas .csl untuk id:"),
                                                    hit.id
                                                )
                                            });
                                            if resp.clicked() && bawaan {
                                                self.settings_draft.csl_style_id = hit.id.clone();
                                            }
                                        }
                                    } else if !self.catalog_query.trim().is_empty() {
                                        ui.label(
                                            egui::RichText::new(tr(lang, "Tidak ada gaya yang cocok."))
                                                .size(11.0)
                                                .color(pal.text_secondary),
                                        );
                                    }
                                });
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Bahasa istilah sitasi"));
                                let loc_label = if self.settings_draft.csl_locale.starts_with("id") {
                                    "Bahasa Indonesia".to_string()
                                } else {
                                    "English (US)".to_string()
                                };
                                egui::ComboBox::from_id_salt("settings_locale_cb")
                                    .width(SETTINGS_FIELD_W)
                                    .truncate()
                                    .selected_text(egui::RichText::new(crate::widgets::ellipsize_text(ui.painter(), &loc_label, &egui::FontId::proportional(12.0), SETTINGS_FIELD_W - 48.0)).size(12.0))
                                    .show_ui(ui, |ui| {
                                        ui.set_min_width(SETTINGS_FIELD_W);
                                        ui.selectable_value(
                                            &mut self.settings_draft.csl_locale,
                                            "id-ID".to_string(),
                                            "Bahasa Indonesia",
                                        );
                                        ui.selectable_value(
                                            &mut self.settings_draft.csl_locale,
                                            "en-US".to_string(),
                                            "English (US)",
                                        );
                                    });
                                ui.end_row();
                            });
                        settings_note(
                            ui,
                            &pal,
                            tr(lang, "Dipakai untuk format kutipan di pratinjau dan dokumen."),
                        );

                        // 3. Penamaan & Penyimpanan PDF
                        settings_section_header(
                            ui,
                            &pal,
                            tr(lang, "Penamaan & Penyimpanan PDF"),
                        );
                        egui::Grid::new("settings_grid_pdf")
                            .num_columns(2)
                            .spacing(egui::vec2(24.0, 12.0))
                            .show(ui, |ui| {
                                settings_label_cell(ui, &pal, tr(lang, "Pola nama file PDF"));
                                ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.settings_draft.pdf_rename_template,
                                    )
                                    .desired_width(SETTINGS_FIELD_W)
                                    .margin(egui::Margin::symmetric(8, 5))
                                    .hint_text("{year}_{first_author}"),
                                )
                                .on_hover_text(
                                    tr(
                                        lang,
                                        "Pola nama file PDF tanpa .pdf — contoh: {first_author}_{year}.",
                                    ),
                                );
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Contoh cepat pola"));
                                settings_chips_row(ui, &pal, lang, &mut self.settings_draft.pdf_rename_template);
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Ubah nama PDF otomatis"));
                                bool_setting_cell(
                                    ui,
                                    &pal,
                                    "auto_rename_pdf",
                                    &mut self.settings_draft.auto_rename_pdf,
                                    true,
                                    lang,
                                );
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Kelompokkan PDF per tahun"));
                                bool_setting_cell(
                                    ui,
                                    &pal,
                                    "pdf_subfolder_by_year",
                                    &mut self.settings_draft.pdf_subfolder_by_year,
                                    true,
                                    lang,
                                );
                                ui.end_row();
                            });
                        settings_note(
                            ui,
                            &pal,
                            tr(lang, "Token pola: {year}, {first_author}, {short_title}, {citekey}"),
                        );

                        // 4. Microsoft Word & Perilaku Jendela
                        settings_section_header(ui, &pal, tr(lang, "Word & Jendela"));
                        egui::Grid::new("settings_grid_word")
                            .num_columns(2)
                            .spacing(egui::vec2(24.0, 12.0))
                            .show(ui, |ui| {
                                settings_label_cell(ui, &pal, tr(lang, "Pintasan di Microsoft Word"));
                                egui::ComboBox::from_id_salt("settings_hotkey_cb")
                                    .width(SETTINGS_FIELD_W)
                                    .truncate()
                                    .selected_text(egui::RichText::new(crate::widgets::ellipsize_text(ui.painter(), self.settings_draft.word_hotkey.label(), &egui::FontId::proportional(12.0), SETTINGS_FIELD_W - 48.0)).size(12.0))
                                    .show_ui(ui, |ui| {
                                        ui.set_min_width(SETTINGS_FIELD_W);
                                        for hk in [
                                            HotkeyPreset::AltM,
                                            HotkeyPreset::AltShiftM,
                                            HotkeyPreset::CtrlShiftM,
                                            HotkeyPreset::F9,
                                        ] {
                                            ui.selectable_value(
                                                &mut self.settings_draft.word_hotkey,
                                                hk,
                                                hk.label(),
                                            );
                                        }
                                    });
                                ui.end_row();

                                settings_label_cell(
                                    ui,
                                    &pal,
                                    tr(lang, "Minimalkan ke baki sistem"),
                                );
                                #[cfg(target_os = "windows")]
                                bool_setting_cell(
                                    ui,
                                    &pal,
                                    "minimize_to_tray",
                                    &mut self.settings_draft.minimize_to_tray,
                                    true,
                                    lang,
                                );
                                #[cfg(not(target_os = "windows"))]
                                bool_setting_cell(
                                    ui,
                                    &pal,
                                    "minimize_to_tray",
                                    &mut self.settings_draft.minimize_to_tray,
                                    false,
                                    lang,
                                );
                                ui.end_row();
                            });
                        #[cfg(target_os = "windows")]
                        settings_note(
                            ui,
                            &pal,
                            tr(lang, "Saat ditutup aplikasi tetap di baki; klik ikon baki untuk membuka."),
                        );
                        #[cfg(not(target_os = "windows"))]
                        settings_note(ui, &pal, tr(lang, "Baki sistem khusus perangkat Windows."));
                        settings_note(
                            ui,
                            &pal,
                            tr(lang, "Pintasan Word baru berlaku setelah pengaturan disimpan."),
                        );
                        // Catatan: `mini_floating_toolbar` sengaja tetap disembunyikan dari UI.

                        // 5. Sinkronisasi Ekspor Otomatis
                        settings_section_header(
                            ui,
                            &pal,
                            tr(lang, "Sinkronisasi Otomatis"),
                        );
                        egui::Grid::new("settings_grid_sync")
                            .num_columns(2)
                            .spacing(egui::vec2(24.0, 12.0))
                            .show(ui, |ui| {
                                settings_label_cell(ui, &pal, tr(lang, "Auto-sync BibTeX (.bib)"));
                                bool_setting_cell(
                                    ui,
                                    &pal,
                                    "auto_sync_bib",
                                    &mut self.settings_draft.auto_sync_bib,
                                    true,
                                    lang,
                                );
                                ui.end_row();

                                settings_label_tip_cell(
                                    ui,
                                    &pal,
                                    tr(lang, "Auto-sync YAML (.yml)"),
                                    "Format bibliografi YAML (Hayagriva) yang kompatibel dengan Typst dan Pandoc.",
                                );
                                bool_setting_cell(
                                    ui,
                                    &pal,
                                    "auto_sync_yml",
                                    &mut self.settings_draft.auto_sync_yml,
                                    true,
                                    lang,
                                );
                                ui.end_row();
                            });
                        settings_note(
                            ui,
                            &pal,
                            tr(lang, "Memperbarui berkas ekspor saat metadata referensi berubah."),
                        );

                        // 6. Layanan Metadata & Koneksi
                        settings_section_header(ui, &pal, tr(lang, "Layanan Metadata"));
                        egui::Grid::new("settings_grid_network")
                            .num_columns(2)
                            .spacing(egui::vec2(24.0, 12.0))
                            .show(ui, |ui| {
                                settings_label_cell(ui, &pal, tr(lang, "Email layanan katalog"));
                                ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.settings_draft.polite_pool_email,
                                    )
                                    .desired_width(SETTINGS_FIELD_W)
                                    .margin(egui::Margin::symmetric(8, 5))
                                    .hint_text("nama@institusi.ac.id"),
                                )
                                .on_hover_text(
                                    tr(
                                        lang,
                                        "Opsional: dipakai sebagai identitas permintaan ramah ke layanan metadata akademik.",
                                    ),
                                );
                                ui.end_row();

                                settings_label_cell(ui, &pal, "OpenAlex API");
                                ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.settings_draft.openalex_api_key,
                                    )
                                    .password(true)
                                    .desired_width(SETTINGS_FIELD_W)
                                    .margin(egui::Margin::symmetric(8, 5)),
                                )
                                .on_hover_text(
                                    tr(
                                        lang,
                                        "Opsional: kunci API OpenAlex untuk kuota pencarian yang lebih tinggi.",
                                    ),
                                );
                                ui.end_row();

                                settings_label_cell(ui, &pal, "Semantic Scholar API");
                                ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.settings_draft.semantic_scholar_api_key,
                                    )
                                    .password(true)
                                    .desired_width(SETTINGS_FIELD_W)
                                    .margin(egui::Margin::symmetric(8, 5)),
                                )
                                .on_hover_text(
                                    tr(
                                        lang,
                                        "Opsional: kunci API Semantic Scholar untuk kuota pencarian yang lebih tinggi.",
                                    ),
                                );
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Batas ukuran respons web"));
                                number_setting_u32(
                                    ui,
                                    &pal,
                                    &mut self.settings_draft.max_http_response_mb,
                                    1..=64,
                                    tr(lang, "1–64 MB"),
                                );
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Batas waktu tunggu"));
                                number_setting_u64(
                                    ui,
                                    &pal,
                                    &mut self.settings_draft.http_timeout_seconds,
                                    1..=120,
                                    tr(lang, "1–120 detik"),
                                );
                                ui.end_row();

                                settings_label_cell(ui, &pal, tr(lang, "Batas unduh PDF"));
                                number_setting_u32(
                                    ui,
                                    &pal,
                                    &mut self.settings_draft.max_pdf_download_mb,
                                    10..=500,
                                    tr(lang, "10–500 MB"),
                                );
                                ui.end_row();
                            });
                        settings_note(
                            ui,
                            &pal,
                            tr(lang, "Email bersifat opsional dan tidak pernah ditampilkan di dokumen."),
                        );
                    });

                settings_divider_row(ui, &pal, lebar, 24.0);

                // ── Footer tombol jelas di luar ScrollArea (selalu terlihat di dalam modal) ──
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.spacing_mut().interact_size.y = 30.0;
                    if primary_button(ui, &pal, tr(lang, "Simpan Pengaturan"), true).clicked() {
                        save_clicked = true;
                    }
                    if secondary_button(ui, &pal, tr(lang, "Batal"), true).clicked() {
                        cancel_clicked = true;
                    }
                    ui.add_space(12.0);
                    let esc_hint = tr(lang, "Esc untuk batal");
                    let font_hint = egui::FontId::proportional(11.0);
                    let hw = ui.painter().layout_no_wrap(
                        esc_hint.to_string(),
                        font_hint.clone(),
                        pal.text_secondary,
                    ).size().x + 8.0;
                    let (r_hint, _) = ui.allocate_exact_size(
                        egui::vec2(hw, 24.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().text(
                        egui::pos2(r_hint.left(), r_hint.center().y),
                        egui::Align2::LEFT_CENTER,
                        esc_hint,
                        font_hint,
                        pal.text_secondary,
                    );
                });
            });

        if save_clicked && !cancel_clicked {
            self.save_settings_draft();
        } else if cancel_clicked {
            self.settings_open = false;
            self.settings_draft = self.cfg.clone();
        }
    }
}

const SETTINGS_PAD: i8 = 22;
const SETTINGS_LABEL_W: f32 = 240.0;
const SETTINGS_FIELD_W: f32 = 252.0;
const SETTINGS_ROW_H: f32 = 28.0;
const SETTINGS_INNER_W: f32 = 552.0;

fn settings_label_cell(ui: &mut egui::Ui, pal: &crate::theme::AppPalette, text: &str) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(SETTINGS_LABEL_W, SETTINGS_ROW_H),
        egui::Sense::hover(),
    );
    ui.painter().text(
        egui::pos2(rect.left(), rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(12.5),
        pal.text_main,
    );
}

fn settings_label_tip_cell(
    ui: &mut egui::Ui,
    pal: &crate::theme::AppPalette,
    text: &str,
    tooltip: &str,
) {
    ui.allocate_ui_with_layout(
        egui::vec2(SETTINGS_LABEL_W, SETTINGS_ROW_H),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(egui::RichText::new(text).size(12.5).color(pal.text_main));
            crate::widgets::info_help_dot(ui, pal, tooltip);
        },
    );
}

fn settings_note(ui: &mut egui::Ui, pal: &crate::theme::AppPalette, text: &str) {
    ui.add_space(4.0);
    let max_w = SETTINGS_LABEL_W + 24.0 + SETTINGS_FIELD_W;
    let (rect, r) = ui.allocate_exact_size(egui::vec2(max_w, 16.0), egui::Sense::hover());
    let font = egui::FontId::proportional(11.0);
    let shown = crate::widgets::ellipsize_text(ui.painter(), text, &font, max_w);
    let is_truncated = shown.as_str() != text;
    ui.painter().text(
        egui::pos2(rect.left(), rect.center().y),
        egui::Align2::LEFT_CENTER,
        shown,
        font,
        pal.text_secondary,
    );
    if is_truncated {
        r.on_hover_text(text);
    }
    ui.add_space(4.0);
}

fn settings_section_header(ui: &mut egui::Ui, pal: &crate::theme::AppPalette, title: &str) {
    ui.add_space(12.0);
    let max_w = SETTINGS_LABEL_W + 24.0 + SETTINGS_FIELD_W;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(max_w, 24.0), egui::Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left(), rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(13.0),
        pal.accent,
    );
    ui.add_space(4.0);
}

fn settings_divider_row(ui: &mut egui::Ui, pal: &crate::theme::AppPalette, width: f32, row_h: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, row_h), egui::Sense::hover());
    ui.painter().line_segment(
        [
            egui::pos2(rect.left(), rect.center().y),
            egui::pos2(rect.right(), rect.center().y),
        ],
        egui::Stroke::new(1.0, pal.border),
    );
}

fn bool_setting_cell(
    ui: &mut egui::Ui,
    pal: &crate::theme::AppPalette,
    salt: &str,
    value: &mut bool,
    enabled: bool,
    lang: UiLanguage,
) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(SETTINGS_FIELD_W, SETTINGS_ROW_H),
        egui::Sense::hover(),
    );
    let track = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - 10.0),
        egui::vec2(38.0, 20.0),
    );
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let resp = ui.interact(track, ui.scope_id().with(("bool_switch", salt)), sense);
    if resp.clicked() && enabled {
        *value = !*value;
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("anim"), *value, 0.14);
    let off_col = crate::widgets::mix_color(pal.bg_sidebar, pal.text_secondary, 0.45);
    let on_col = if enabled {
        pal.accent
    } else {
        pal.text_secondary
    };
    ui.painter()
        .rect_filled(track, 10_u8, crate::widgets::mix_color(off_col, on_col, t));
    let knob_x = track.left() + 10.0 + (track.width() - 20.0) * t;
    ui.painter().circle_filled(
        egui::pos2(knob_x, track.center().y),
        7.0,
        egui::Color32::WHITE,
    );
    let caption = if *value {
        tr(lang, "Aktif")
    } else {
        tr(lang, "Nonaktif")
    };
    ui.painter().text(
        egui::pos2(track.right() + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        caption,
        egui::FontId::proportional(11.5),
        if enabled {
            pal.text_main
        } else {
            pal.text_secondary
        },
    );
}

fn number_setting_u32(
    ui: &mut egui::Ui,
    pal: &crate::theme::AppPalette,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    hint_range: &str,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        ui.spacing_mut().interact_size.y = 26.0;
        ui.add(
            egui::DragValue::new(value)
                .range(range)
                .clamp_existing_to_range(false)
                .speed(1.0),
        );
        ui.label(
            egui::RichText::new(hint_range)
                .size(11.0)
                .color(pal.text_secondary),
        );
    });
}

fn number_setting_u64(
    ui: &mut egui::Ui,
    pal: &crate::theme::AppPalette,
    value: &mut u64,
    range: std::ops::RangeInclusive<u64>,
    hint_range: &str,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        ui.spacing_mut().interact_size.y = 26.0;
        ui.add(
            egui::DragValue::new(value)
                .range(range)
                .clamp_existing_to_range(false)
                .speed(1.0),
        );
        ui.label(
            egui::RichText::new(hint_range)
                .size(11.0)
                .color(pal.text_secondary),
        );
    });
}

fn settings_chips_row(
    ui: &mut egui::Ui,
    pal: &crate::theme::AppPalette,
    lang: UiLanguage,
    target: &mut String,
) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(SETTINGS_FIELD_W, SETTINGS_ROW_H),
        egui::Sense::hover(),
    );
    let presets = [
        (
            "preset_author",
            tr(lang, "Penulis_Tahun"),
            "{first_author}_{year}",
        ),
        ("preset_citekey", tr(lang, "Citekey"), "{citekey}"),
        (
            "preset_default",
            tr(lang, "Bawaan"),
            "{year}_{first_author}_{short_title}",
        ),
    ];
    let mut x = rect.left();
    for (salt, lbl, pat) in presets {
        let font = egui::FontId::proportional(11.0);
        let tw = ui
            .painter()
            .layout_no_wrap(lbl.to_string(), font.clone(), pal.text_main)
            .size()
            .x;
        let w = tw + 14.0;
        let btn_rect = egui::Rect::from_min_max(
            egui::pos2(x, rect.center().y - 13.0),
            egui::pos2(x + w, rect.center().y + 13.0),
        );
        x += w + 8.0;
        let resp = ui.interact(btn_rect, ui.scope_id().with(salt), egui::Sense::click());
        let bg = if resp.hovered() {
            pal.row_hover
        } else {
            pal.bg_sidebar
        };
        ui.painter().rect_filled(btn_rect, 4_u8, bg);
        ui.painter().rect_stroke(
            btn_rect,
            4_u8,
            egui::Stroke::new(1.0, pal.border),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            btn_rect.center(),
            egui::Align2::CENTER_CENTER,
            lbl,
            font,
            pal.text_main,
        );
        if resp.clicked() {
            *target = pat.to_string();
        }
    }
}
