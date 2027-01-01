use std::path::{Path, PathBuf};

use sitasirs_auditor::{
    RetractionWatchIndex, audit_docx_file, execute_merge, preview_duplicate_merges,
    render_audit_report_docx,
};
use sitasirs_core_model::{HotkeyPreset, Theme, UiLanguage};
use sitasirs_csl_engine::CslEngine;
use sitasirs_formats::{ReferenceFormat, export_to_path};
use sitasirs_storage::ListScope;
use sitasirs_word_protocol::{
    WordDocumentPort, export_clean_docx_file, import_traveling_library, inspect_docx,
};

use crate::app::SitasiRsApp;
use crate::file_picker::{pick_file, save_file, supports_native_dialog};
use crate::i18n::tr;
use crate::icons::{IconKind, paint_icon};
use crate::state::{FieldChoices, PickerMode, ToolsTab};
use crate::theme::palette_for;
use crate::views_right::render_edit_form_fields;
use crate::widgets::{primary_button, secondary_button, segmented_choice};
use crate::word_ops::{BridgeWordTarget, format_inputs_for, insert_citations_in_port};
use crate::worker::{SqliteSource, WorkerJob};

fn default_clean_dest(input: &Path) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "dokumen".to_string());
    parent.join(format!("{stem}_clean.docx"))
}

fn set_choice_by_idx(c: &mut FieldChoices, idx: usize, v: bool) {
    match idx {
        0 => c.title = v,
        1 => c.authors = v,
        2 => c.year = v,
        3 => c.container = v,
        4 => c.volume = v,
        5 => c.issue = v,
        6 => c.pages = v,
        7 => c.doi = v,
        8 => c.publisher = v,
        _ => c.abstract_text = v,
    }
}

fn choice_at(c: &FieldChoices, idx: usize) -> bool {
    match idx {
        0 => c.title,
        1 => c.authors,
        2 => c.year,
        3 => c.container,
        4 => c.volume,
        5 => c.issue,
        6 => c.pages,
        7 => c.doi,
        8 => c.publisher,
        _ => c.abstract_text,
    }
}

impl SitasiRsApp {
    pub(crate) fn show_manual_add_window(&mut self, ctx: &egui::Context) {
        if !self.manual_add_open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let mut open = self.manual_add_open;
        let scroll_h = (crate::widgets::modal_bounds(ctx).height() - 130.0).clamp(160.0, 480.0);
        let mut save_now = false;

        egui::Window::new(tr(lang, "Tambah Referensi Manual"))
            .id(egui::Id::unique("win_manual_add"))
            .title_bar(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(580.0)
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::dialog_header(
                    ui,
                    &pal,
                    tr(lang, "Tambah Referensi Manual"),
                    &mut open,
                );
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tr(
                            lang,
                            "Isi minimal Judul atau DOI. Simpan untuk menambahkan ke pustaka.",
                        ))
                        .size(11.5)
                        .color(pal.text_secondary),
                    );
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt("manual_add_scroll")
                        .max_height(scroll_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            render_edit_form_fields(
                                ui,
                                &mut self.manual_form,
                                "manual_add_form",
                                lang,
                            );
                        });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if primary_button(ui, &pal, tr(lang, "Simpan Referensi"), true).clicked() {
                            save_now = true;
                        }
                        if ui.button(tr(lang, "Batalkan")).clicked() {
                            if self.manual_form.terisi() {
                                // Draf berisi: minta konfirmasi sekali lagi (audit U-P3-11).
                                self.manual_cancel_confirm = true;
                            } else {
                                self.manual_add_open = false;
                            }
                        }
                        if self.manual_cancel_confirm {
                            ui.label(
                                egui::RichText::new(tr(
                                    lang,
                                    "Draf belum disimpan. Klik Batalkan lagi untuk membuang.",
                                ))
                                .size(11.5)
                                .color(pal.text_secondary),
                            );
                            if secondary_button(ui, &pal, tr(lang, "Buang draf"), true).clicked() {
                                self.manual_cancel_confirm = false;
                                self.manual_add_open = false;
                            }
                        }
                    });
                });
            });
        self.manual_add_open = open && self.manual_add_open;
        if !self.manual_add_open {
            self.manual_cancel_confirm = false;
        }
        if save_now {
            self.save_manual_form();
        }
    }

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

    pub(crate) fn show_merger_window(&mut self, ctx: &egui::Context) {
        if !self.merger_open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let sugs = self.merger_sugs.clone();
        let mut open = self.merger_open;
        let mut merge_pairs: Vec<(String, String)> = Vec::new();
        let mut merge_all_flag = false;

        egui::Window::new(tr(lang, "Gabungkan Duplikat"))
            .id(egui::Id::unique("win_smart_duplicate_merger"))
            .title_bar(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_size(egui::vec2(760.0, 500.0))
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::dialog_header(ui, &pal, tr(lang, "Gabungkan Duplikat"), &mut open);
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    ui.colored_label(
                        pal.text_secondary,
                        tr(
                            lang,
                            "Item duplikat dipindahkan ke Sampah. Tag, catatan, dan lampiran PDF digabung ke item utama dan dapat diurungkan (Undo).",
                        ),
                    );
                        if !sugs.is_empty()
                            && primary_button(
                                ui,
                                &pal,
                                tr(lang, "Gabungkan Semua Pasangan"),
                                true,
                            )
                            .clicked()
                        {
                        merge_all_flag = true;
                    }
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(420.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for s in &sugs {
                                ui.group(|ui| {
                                    ui.label(format!("KEEP: {}", s.keep_title));
                                    ui.label(format!("MERGE -> Trash: {}", s.merge_title));
                                    ui.colored_label(
                                        pal.text_secondary,
                                        format!("Alasan duplikat: {}", s.reason),
                                    );
                                    if !s.fields_enriched_from_other.is_empty() {
                                        ui.label(format!(
                                            "Field yang akan diperkaya dari item lain: {}",
                                            s.fields_enriched_from_other.join(", ")
                                        ));
                                    }
                                    if ui.button(tr(lang, "Gabungkan ke Item Kiri")).clicked() {
                                        merge_pairs.push((s.keep_id.clone(), s.merge_id.clone()));
                                    }
                                });
                            }
                            if sugs.is_empty() {
                                ui.label(tr(
                                    lang,
                                    "Tidak ada saran penggabungan duplikat saat ini.",
                                ));
                            }
                        });
                });
            });

        let mut run_list = merge_pairs;
        if merge_all_flag {
            run_list = sugs
                .iter()
                .map(|s| (s.keep_id.clone(), s.merge_id.clone()))
                .collect();
        }
        if !run_list.is_empty() {
            let mut ok_cnt = 0_usize;
            let mut last_err = String::new();
            for (keep, merge_id) in &run_list {
                match execute_merge(&mut self.db, keep, merge_id) {
                    Ok(()) => ok_cnt += 1,
                    Err(e) => last_err = e.to_string(),
                }
            }
            self.merger_sugs = preview_duplicate_merges(&self.db).unwrap_or_default();
            self.refresh_library_view();
            self.status_message = format!(
                "{ok_cnt} pasangan duplikat digabung (item lain dipindahkan ke Trash & dapat di-Undo). {}",
                last_err
            );
        }
        self.merger_open = open;
    }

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

impl SitasiRsApp {
    /// Dialog pembuatan Smart Folder kustom dengan preset filter bawaan `SmartFilter`.
    pub(crate) fn show_smart_folder_dialog(&mut self, ctx: &egui::Context) {
        if !self.smart_folder_dialog_open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let presets: [(&str, sitasirs_core_model::SmartFilter); 7] = [
            (
                "Tanpa Lampiran PDF",
                sitasirs_core_model::SmartFilter::WithoutPdf,
            ),
            (
                "Perlu Verifikasi",
                sitasirs_core_model::SmartFilter::NeedsVerification,
            ),
            (
                "Peringatan Retraksi",
                sitasirs_core_model::SmartFilter::RetractionAlert,
            ),
            (
                "Potensi Duplikat",
                sitasirs_core_model::SmartFilter::Duplicates,
            ),
            ("Belum Dibaca", sitasirs_core_model::SmartFilter::Unread),
            (
                "5 Tahun Terakhir",
                sitasirs_core_model::SmartFilter::RecentYears { years: 5 },
            ),
            (
                "Ditambahkan 30 Hari Terakhir",
                sitasirs_core_model::SmartFilter::AddedLastDays { days: 30 },
            ),
        ];

        let mut open = self.smart_folder_dialog_open;
        let mut create_clicked = false;
        let mut cancel_clicked = false;

        egui::Window::new(tr(lang, "Smart Folder Baru"))
            .id(egui::Id::unique("sitasirs_new_smart_folder_modal"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .fixed_size(egui::vec2(400.0, 236.0))
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::dialog_header(ui, &pal, tr(lang, "Smart Folder Baru"), &mut open);
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.label(
                        egui::RichText::new(tr(lang, "Nama Smart Folder"))
                            .size(12.5)
                            .color(pal.text_main),
                    );
                    let te = ui.add(
                        egui::TextEdit::singleline(&mut self.smart_folder_name_input)
                            .hint_text(tr(lang, "Contoh: Referensi Belum Punya PDF"))
                            .desired_width(ui.available_width()),
                    );
                    if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        create_clicked = true;
                    }
                    if self.smart_folder_name_input.trim().is_empty() {
                        crate::widgets::validation_hint(
                            ui,
                            &pal,
                            tr(lang, "Nama Smart Folder wajib diisi."),
                        );
                    }

                    ui.label(
                        egui::RichText::new(tr(lang, "Aturan Filter"))
                            .size(12.5)
                            .color(pal.text_main),
                    );
                    let cur_idx = self.smart_folder_preset_idx.min(presets.len() - 1);
                    egui::ComboBox::from_id_salt("smart_folder_preset_combo")
                        .width(ui.available_width())
                        .selected_text(tr(lang, presets[cur_idx].0))
                        .show_ui(ui, |ui| {
                            for (i, (lbl, _)) in presets.iter().enumerate() {
                                ui.selectable_value(
                                    &mut self.smart_folder_preset_idx,
                                    i,
                                    tr(lang, lbl),
                                );
                            }
                        });

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if primary_button(
                                ui,
                                &pal,
                                tr(lang, "Buat Smart Folder"),
                                !self.smart_folder_name_input.trim().is_empty(),
                            )
                            .clicked()
                            {
                                create_clicked = true;
                            }
                            if secondary_button(ui, &pal, tr(lang, "Batal"), true).clicked() {
                                cancel_clicked = true;
                            }
                        });
                    });
                });
            });

        if create_clicked {
            let name = self.smart_folder_name_input.trim().to_string();
            if !name.is_empty() {
                let idx = self.smart_folder_preset_idx.min(presets.len() - 1);
                let filter = presets[idx].1.clone();
                match self.db.create_smart_folder(&name, &filter) {
                    Ok(sf) => {
                        self.refresh_library_view();
                        self.navigate_to(crate::state::NavSelection::Smart(sf.id));
                        self.show_toast(format!("{} '{name}'.", tr(lang, "Smart Folder dibuat:")));
                        self.smart_folder_dialog_open = false;
                    }
                    Err(e) => {
                        self.show_toast(format!("{} {e}", tr(lang, "Gagal membuat Smart Folder:")));
                    }
                }
            }
        } else if cancel_clicked || !open {
            self.smart_folder_dialog_open = false;
        }
    }
}
