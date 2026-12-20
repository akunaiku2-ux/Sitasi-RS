use std::path::{Path, PathBuf};

use egui_extras::{Column, TableBuilder};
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
use crate::state::{FieldChoices, PickerMode, ToolsTab};
use crate::theme::palette_for;
use crate::views_right::{form_field, form_label, render_edit_form_fields};
use crate::widgets::primary_button;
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
            .open(&mut open)
            .default_width(560.0)
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .show(ctx, |ui| {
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
                        render_edit_form_fields(ui, &mut self.manual_form, "manual_add_form", lang);
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if primary_button(ui, &pal, tr(lang, "Simpan Perubahan"), true).clicked() {
                        save_now = true;
                    }
                    if ui.button(tr(lang, "Batalkan")).clicked() {
                        self.manual_add_open = false;
                    }
                });
            });
        self.manual_add_open = open && self.manual_add_open;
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
            .open(&mut open)
            .default_size(egui::vec2(660.0, 500.0))
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.colored_label(
                    pal.text_secondary,
                    "↑/↓ pilih item · Tab tambah ke multi-sitasi · Enter sisipkan ke Word · Esc tutup",
                );
                ui.horizontal(|ui| {
                    ui.label("Cari:");
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.picker_query)
                            .hint_text("Judul, penulis, DOI, citekey...")
                            .desired_width(320.0),
                    );
                    if !ui.ctx().memory(|m| m.focused().is_some()) {
                        r.request_focus();
                    }
                    if r.changed() {
                        self.picker_query_key.clear();
                        self.picker_cursor = 0;
                    }
                    if ui.button("Cari Ulang").clicked() {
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
                                    ui.colored_label(pal.unresolved, "Retraksi!");
                                }
                            });
                        }
                        if self.picker_results.is_empty() {
                            ui.label("Tidak ada referensi yang cocok.");
                        }
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{} ({})",
                        tr(lang, "Dipilih untuk sitasi"),
                        self.picker_selected.len()
                    ));
                    if ui.small_button("Bersihkan pilihan").clicked() {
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
                        if ui.small_button("Hapus").clicked() {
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
                        "PERINGATAN: Referensi terpilih berstatus retraksi (Retracted)! Periksa sebelum mengutip.",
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
                    ui.label("Halaman/Bab");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.picker_locator)
                            .hint_text("mis. 23 atau Bab 3")
                            .desired_width(95.0),
                    );
                    ui.label("Prefiks");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.picker_prefix)
                            .hint_text("Lihat juga ")
                            .desired_width(90.0),
                    );
                    ui.label("Sufiks");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.picker_suffix)
                            .hint_text(", penekanan")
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
                                ui.colored_label(pal.text_secondary, format!("Preview ({style}):"));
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
                    if ui.button("Buka Library Utama").clicked() {
                        open_library_now = true;
                    }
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
            let refs_sel = self.picker_selected.clone();
            if refs_sel.is_empty() {
                self.status_message =
                    "Pilih minimal satu referensi terlebih dahulu (klik '+' atau tekan Tab)."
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
                                self.status_message =
                                    format!("Sitasi disalin ke clipboard: {}", ft.plain);
                            }
                            Err(e) => self.status_message = format!("Gagal format sitasi: {e}"),
                        }
                    }
                    Err(e) => self.status_message = format!("Gagal memuat gaya '{style}': {e}"),
                }
            }
        }

        if insert_now || kb_insert {
            if refs_to_insert.is_empty() {
                self.status_message =
                    "Pilih minimal satu referensi terlebih dahulu (klik '+' atau tekan Tab)."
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
                                self.status_message =
                                    format!("Sitasi berhasil disisipkan ke dokumen Word: {cit}");
                                self.picker_open = false;
                            }
                            Err(e) => {
                                self.status_message = format!("Gagal menyisipkan ke Word: {e}");
                            }
                        }
                    }
                    Err(e) => self.status_message = format!("Gagal memuat gaya '{style}': {e}"),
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
                        self.pdf_reader.error = Some(format!("Render PDFium gagal: {e}"));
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

        egui::Window::new(title)
            .open(&mut open)
            .default_size(egui::vec2(1040.0, 760.0))
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("<").clicked() && self.pdf_reader.current_page_1 > 1 {
                        self.pdf_reader.current_page_1 -= 1;
                    }
                    let pc = self.pdf_reader.page_count.max(1);
                    ui.add(
                        egui::DragValue::new(&mut self.pdf_reader.current_page_1)
                            .range(1..=pc),
                    );
                    if ui.button(">").clicked() && self.pdf_reader.current_page_1 < pc {
                        self.pdf_reader.current_page_1 += 1;
                    }
                    ui.label(format!(
                        "Halaman {} dari {}",
                        self.pdf_reader.current_page_1, pc
                    ));
                    ui.separator();
                    ui.label(tr(lang, "Zoom"));
                    if ui.button("-").clicked() {
                        self.pdf_reader.zoom_pct = self.pdf_reader.zoom_pct.saturating_sub(10).max(40);
                    }
                    ui.add(egui::DragValue::new(&mut self.pdf_reader.zoom_pct).range(40..=260));
                    ui.label("%");
                    if ui.button("+").clicked() {
                        self.pdf_reader.zoom_pct = (self.pdf_reader.zoom_pct + 10).min(260);
                    }
                    if ui.small_button("100%").clicked() {
                        self.pdf_reader.zoom_pct = 100;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Cari di PDF:");
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.pdf_reader.search_input)
                            .hint_text("Kata atau frasa di dalam PDF (luring)...")
                            .desired_width(300.0),
                    );
                    let enter_search = r.lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button("Cari").clicked() || enter_search {
                        run_search = true;
                    }
                    if ui.small_button("Reset").clicked() {
                        clear_search = true;
                    }
                    if !self.pdf_reader.search_info.is_empty() {
                        ui.colored_label(pal.text_secondary, &self.pdf_reader.search_info);
                    }
                });
                if !self.pdf_reader.search_hits.is_empty() {
                    let hits_snapshot = self.pdf_reader.search_hits.clone();
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Halaman cocok (klik untuk loncat):");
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
                                ui.label("Menyiapkan tampilan PDF...");
                            }
                        });

                    right.strong("Panel Catatan PDF (terikat nomor halaman)");
                    right.colored_label(
                        pal.accent,
                        format!("Halaman {cur_page_for_notes} yang sedang dibuka"),
                    );
                    if !has_selected_ref {
                        right.colored_label(
                            pal.needs_review,
                            "Pilih referensi pemilik PDF ini di Library Utama agar catatan tertaut ke referensi.",
                        );
                    }
                    right.separator();

                    egui::ScrollArea::vertical()
                        .id_salt("pdf_reader_notes_scroll")
                        .max_height(230.0)
                        .auto_shrink([false, false])
                        .show(right, |ui| {
                            if page_notes.is_empty() {
                                ui.label("Belum ada catatan untuk halaman ini.");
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
                                        if ui.small_button("Edit").clicked() {
                                            edit_note_idx = Some(idx);
                                        }
                                    });
                                });
                            }
                        });

                    right.separator();
                    right.label("Catatan baru untuk halaman ini:");
                    right.label("Nomor halaman:");
                    right.add(
                        egui::DragValue::new(&mut self.note_page_input).range(0..=1_000_000),
                    );
                    right.label("Teks kutipan dari PDF (opsional)");
                    let rw = right.available_width();
                    right.add(
                        egui::TextEdit::multiline(&mut self.note_quote_input)
                            .desired_rows(2)
                            .desired_width(rw),
                    );
                    right.label("Catatan (Markdown sederhana)");
                    let rw2 = right.available_width();
                    right.add(
                        egui::TextEdit::multiline(&mut self.note_text_input)
                            .desired_rows(3)
                            .desired_width(rw2),
                    );
                    if right.button(if self.note_edit_id.is_some() {
                        "Simpan Edit Catatan"
                    } else {
                        "Simpan Catatan"
                    })
                    .clicked()
                    {
                        save_note_here = true;
                    }
                    if right.small_button("Hapus isian").clicked() {
                        self.note_text_input.clear();
                        self.note_quote_input.clear();
                        self.note_edit_id = None;
                    }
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
                self.pdf_reader.search_info = "Ketik kata/frasa terlebih dahulu.".to_string();
            } else if let Some(bytes) = self.pdf_reader.bytes.as_ref() {
                match sitasirs_pdf_pipeline::search_text_in_pdf_bytes(
                    bytes,
                    &self.pdf_reader.search_input,
                ) {
                    Ok(hits) => {
                        let count = hits.len();
                        self.pdf_reader.search_hits = hits;
                        self.pdf_reader.search_info =
                            format!("{count} halaman mengandung kata/frasa tersebut.");
                        if count == 0 {
                            self.pdf_reader.search_info =
                                "0 halaman cocok (teks PDF mungkin hasil scan tanpa lapisan teks)."
                                    .to_string();
                        }
                    }
                    Err(e) => {
                        self.pdf_reader.search_hits.clear();
                        self.pdf_reader.search_info = format!("Pencarian gagal: {e}");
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
                        self.status_message =
                            format!("Kutipan + sitasi disalin ke clipboard: {text}");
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

        egui::Window::new(title)
            .open(&mut open)
            .default_width(920.0)
            .default_height(650.0)
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .show(ctx, |ui| {
                ui.colored_label(pal.accent, &self.verify.note);
                ui.horizontal(|ui| {
                    crate::icons::paint_status_dot(
                        ui,
                        crate::theme::verification_color(&pal, &self.verify.left_local),
                        4.5,
                    );
                    ui.label(format!(
                        "Status referensi lokal saat ini: {} (Skor {})",
                        crate::theme::verification_status_label(&self.verify.left_local),
                        self.verify.left_local.confidence_score
                    ));
                    if self.verify.is_new_item {
                        ui.colored_label(pal.accent, "(Item baru — belum tersimpan di pustaka)");
                    }
                });
                if self.verify.is_scanned {
                    ui.colored_label(
                        pal.needs_review,
                        "Peringatan: PDF terdeteksi sebagai hasil pindai (scan) — teks halaman 1 sangat sedikit sehingga metadata otomatis sering rendah/kosong. Silakan cocokkan manual lewat tabel di kanan.",
                    );
                }

                if !self.verify.candidates.is_empty() {
                    let mut chosen = self.verify.cand_index.min(self.verify.candidates.len() - 1);
                    egui::ComboBox::from_id_salt("verify_cand_cb")
                        .selected_text(format!(
                            "Kandidat #{}: {}",
                            chosen + 1,
                            self.verify.candidates[chosen].title
                        ))
                        .show_ui(ui, |ui| {
                            for (i, c) in self.verify.candidates.iter().enumerate() {
                                let lbl = format!(
                                    "#{} — {} ({}) DOI: {}",
                                    i + 1,
                                    c.title,
                                    c.year.map(|y| y.to_string()).unwrap_or_else(|| "-".to_string()),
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
                    if ui.button(tr(lang, "Ambil Metadata Online")).clicked() {
                        fetch_online_now = true;
                    }
                    if ui.button(tr(lang, "Gunakan Metadata Kanan untuk Semua Field")).clicked() {
                        set_all_right = true;
                    }
                    if self.verify.source_pdf.is_some() {
                        ui.checkbox(
                            &mut self.verify.attach_pdf_after,
                            "Salin PDF ke folder pdfs/ & tautkan",
                        );
                    }
                });
                ui.separator();

                ui.columns(2, |cols| {
                    // Kolom kiri: PDF halaman 1 bila ada; jika tidak, ringkasan metadata lokal.
                    egui::ScrollArea::vertical()
                        .id_salt("verify_left_pdf_scroll")
                        .max_height(480.0)
                        .show(&mut cols[0], |ui| {
                            if self.verify.source_pdf.is_some() {
                                ui.label("Pratinjau PDF Halaman 1:");
                                if let Some(tex) = &self.verify.pdf_tex {
                                    let sz = tex.resolution_vec2();
                                    ui.add(egui::Image::new(egui::load::SizedTexture::new(
                                        tex.id(),
                                        sz,
                                    )));
                                } else {
                                    ui.colored_label(
                                        pal.needs_review,
                                        "Pratinjau halaman 1 belum dapat digambar (PDFium tidak tersedia / PDF scan terenkripsi). Metadata lokal tetap ditampilkan pada tabel.",
                                    );
                                }
                            } else {
                                ui.label("Metadata Saat Ini (Kiri):");
                                ui.label(format!("Judul: {}", l.title));
                                ui.label(format!("Penulis: {}", crate::authors_short_text(l)));
                                ui.label(format!(
                                    "Tahun: {}",
                                    l.year.map(|y| y.to_string()).unwrap_or_else(|| "-".to_string())
                                ));
                                ui.label(format!("Jurnal: {}", l.container_title));
                                ui.label(format!("DOI: {}", l.doi));
                            }
                            if let Some(src) = &self.verify.source_pdf {
                                ui.colored_label(
                                    pal.text_secondary,
                                    format!(
                                        "Sumber PDF: {}\nHalaman: {}, Scan: {}",
                                        src.display(),
                                        self.verify.page_count,
                                        self.verify.is_scanned
                                    ),
                                );
                            }
                        });

                    // Kolom kanan: pemilihan field per baris antara kiri (lokal) dan kanan (online).
                    egui::ScrollArea::vertical()
                        .id_salt("verify_right_fields_scroll")
                        .max_height(480.0)
                        .show(&mut cols[1], |ui| {
                            ui.label("Tinjau Field: Kiri = Metadata Lokal (referensi saat ini / PDF) vs Kanan = Kandidat Online");
                            ui.colored_label(pal.text_secondary, "Per baris: centang untuk mengambil nilai dari kolom Online/Kanan.");
                            TableBuilder::new(ui)
                                .striped(true)
                                .column(Column::exact(46.0))
                                .column(Column::exact(76.0))
                                .column(Column::initial(175.0).resizable(true))
                                .column(Column::initial(190.0).resizable(true))
                                .header(22.0, |mut h| {
                                    h.col(|ui| {
                                        ui.label("Online?");
                                    });
                                    h.col(|ui| {
                                        ui.label("Field");
                                    });
                                    h.col(|ui| {
                                        ui.label("Lokal");
                                    });
                                    h.col(|ui| {
                                        ui.label("Online");
                                    });
                                })
                                .body(|body| {
                                    body.rows(48.0, rows_data.len(), |mut row| {
                                        let i = row.index();
                                        let item = &rows_data[i];
                                        row.col(|ui| {
                                            let mut v = item.3;
                                            if ui.checkbox(&mut v, "").changed() {
                                                to_toggle.push((i, v));
                                            }
                                        });
                                        row.col(|ui| {
                                            ui.label(&item.0);
                                        });
                                        row.col(|ui| {
                                            ui.label(&item.1);
                                        });
                                        row.col(|ui| {
                                            ui.colored_label(pal.accent, &item.2);
                                        });
                                    });
                                });
                        });
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if primary_button(ui, &pal, tr(lang, "Gunakan Hasil & Lampirkan PDF"), true).clicked() {
                        save_clicked = true;
                    }
                    if ui.button(tr(lang, "Batalkan")).clicked() {
                        self.verify.open = false;
                    }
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

        egui::Window::new(tr(lang, "Smart Duplicate Merger (Non-destruktif)"))
            .open(&mut open)
            .default_size(egui::vec2(760.0, 520.0))
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .show(ctx, |ui| {
                ui.colored_label(
                    pal.text_secondary,
                    "Item duplikat (kolom Merge) dipindahkan ke Trash (tidak dihapus permanen, tidak ada PDF yang terhapus). Tag, catatan & lampiran digabung ke item Keep. Semua aksi dapat di-Undo.",
                );
                if !sugs.is_empty()
                && primary_button(ui, &pal, tr(lang, "Gabungkan Semua Pasangan"), true).clicked()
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
                                ui.colored_label(pal.text_secondary, format!("Alasan duplikat: {}", s.reason));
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
                            ui.label("Tidak ada saran penggabungan duplikat saat ini.");
                        }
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

        egui::Window::new(tr(lang, "Tools SitasiRS"))
            .open(&mut open)
            .default_size(egui::vec2(820.0, 600.0))
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .show(ctx, |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("tools_tabs_scroll")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (t_val, lbl) in [
                                (ToolsTab::AuditDocx, tr(lang, "Audit .docx")),
                                (ToolsTab::CleanCopy, tr(lang, "Ekspor Clean Copy (.docx)")),
                                (ToolsTab::TravelingLibrary, "Traveling Library"),
                                (ToolsTab::Retractions, tr(lang, "Cek Retraksi (CSV Retraction Watch Lokal)")),
                                (ToolsTab::ImportMigrate, tr(lang, "Impor Berkas")),
                                (ToolsTab::ExportLibrary, tr(lang, "Ekspor Pustaka")),
                            ] {
                                ui.selectable_value(&mut self.tools.tab, t_val, lbl);
                            }
                        });
                    });
                ui.separator();

                let tools_body_h = (crate::widgets::modal_bounds(ui.ctx()).height() - 180.0)
                    .clamp(200.0, 480.0);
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
                                    .hint_text("Path lengkap file .docx yang akan diaudit")
                                    .desired_width(420.0),
                            );
                            if supports_native_dialog() && ui.button("Browse...").clicked() {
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
                                            "Audit '{}' selesai: {} field sitasi ditemukan.",
                                            rep.document_name, rep.total_citations_found
                                        );
                                        self.tools.audit_report = Some(rep);
                                    }
                                    Err(e) => self.status_message = format!("Audit gagal: {e}"),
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
                                                "Laporan audit .docx ditulis ke {}",
                                                saved.display()
                                            );
                                        }
                                        Err(e) => {
                                            self.status_message = format!("Gagal menulis laporan .docx: {e}");
                                        }
                                    }
                                }
                            }
                        });
                        if let Some(rep) = &self.tools.audit_report {
                            ui.colored_label(
                                pal.accent,
                                format!(
                                    "Ringkasan: {} sitasi/field terdeteksi | {} retraksi dikutip | {} belum dikutip | {} kurang metadata | {} field Zotero/Mendeley lama",
                                    rep.total_citations_found,
                                    rep.retracted_cited.len(),
                                    rep.uncited_references.len(),
                                    rep.missing_metadata.len(),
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
                            "Menghasilkan salinan *_clean.docx tanpa field ADDIN (Zotero/Mendeley/SitasiRS di-unlink) sambil mempertahankan italic jurnal dan teks hasil. File asli tidak diubah.",
                        );
                        ui.horizontal(|ui| {
                            ui.label("File .docx sumber:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tools.clean_input)
                                    .desired_width(370.0),
                            );
                            if supports_native_dialog() && ui.button("Browse...").clicked() {
                                if let Some(p) = pick_file("Pilih .docx", "Word Document", &["docx"]) {
                                    let dest = default_clean_dest(&p);
                                    self.tools.clean_output = dest.display().to_string();
                                    self.tools.clean_input = p.display().to_string();
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Tujuan .docx:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tools.clean_output)
                                    .desired_width(390.0),
                            );
                            if supports_native_dialog() && ui.button("Simpan ke...").clicked() {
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
                                            "Clean Copy berhasil dibuat di '{}': {} field ADDIN di-unlink, italic & teks hasil tetap utuh.",
                                            outp.display(),
                                            n
                                        );
                                    }
                                    Err(e) => {
                                        self.tools.clean_status =
                                            format!("Gagal membuat Clean Copy: {e}");
                                    }
                                }
                            }
                            if ui.button("Dari Word yang Sedang Terbuka (via Snapshot)").clicked() {
                                let exp_dir = self.layout.exports_dir();
                                let snap = exp_dir.join("snapshot_kerja_sitasisrs.docx");
                                let clean_p = exp_dir.join("Dokumen_Sedang_Dibuka_clean.docx");
                                match self.word_bridge.save_snapshot_docx(&snap) {
                                    Ok(()) => match export_clean_docx_file(&snap, &clean_p) {
                                        Ok(n) => {
                                            self.tools.clean_status = format!(
                                                "Clean Copy dari Word aktif ('{}') tersimpan di '{}' ({} field di-unlink). Dokumen asli Anda tetap memiliki field lengkap!",
                                                self.word_bridge.document_name(),
                                                clean_p.display(),
                                                n
                                            );
                                        }
                                        Err(e) => {
                                            self.tools.clean_status = format!("Gagal strip field snapshot: {e}");
                                        }
                                    },
                                    Err(e) => {
                                        self.tools.clean_status = format!(
                                            "Gagal menyimpan snapshot dari Word (pastikan WINWORD.EXE berjalan di Windows): {e}"
                                        );
                                    }
                                }
                            }
                        });
                        ui.separator();
                        ui.label(&self.tools.clean_status);
                    }

                    ToolsTab::TravelingLibrary => {
                        ui.label("Impor Traveling Library dari Berkas .docx (Zotero, Mendeley Desktop, atau SitasiRS)");
                        ui.colored_label(
                            pal.text_secondary,
                            "Membaca itemData di dalam field ADDIN CSL_CITATION pada file .docx sehingga metadata literatur tersimpan lengkap dapat diambil walau Anda tidak memiliki database asli penulisnya!",
                        );
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tools.travel_input)
                                    .hint_text("Path file .docx teman/kolega")
                                    .desired_width(420.0),
                            );
                            if supports_native_dialog() && ui.button("Browse...").clicked() {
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
                                                "Traveling Library '{}' berhasil dibaca ({} field diperiksa): {} referensi baru diimpor, {} duplikat dilewati/terpetakan ke referensi yang sudah ada di pustaka.",
                                                p.display(),
                                                insp.fields.len(),
                                                sum.inserted,
                                                imp.duplicates_skipped
                                            );
                                            self.status_message = self.tools.travel_status.clone();
                                            self.refresh_library_view();
                                        }
                                        Err(e) => {
                                            self.tools.travel_status = format!("Gagal menyimpan referensi hasil traveling library: {e}");
                                        }
                                    }
                                }
                                Err(e) => {
                                    self.tools.travel_status =
                                        format!("Gagal membaca file .docx '{}' sebagai OOXML: {e}", p.display());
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
                            "100% offline & deterministik: gunakan snapshot CSV Retraction Watch milik Anda sendiri. CSV ditempatkan di folder retraction_watch/ di bawah folder data.",
                        );
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tools.rw_csv_path)
                                    .hint_text("Path file retraction-watch.csv")
                                    .desired_width(420.0),
                            );
                            if supports_native_dialog() && ui.button("Browse...").clicked() {
                                if let Some(p) = pick_file("Pilih CSV Retraction Watch", "CSV", &["csv"]) {
                                    self.tools.rw_csv_path = p.display().to_string();
                                }
                            }
                        });
                        let rw_dir = self.layout.retraction_watch_dir();
                        ui.colored_label(pal.text_secondary, format!("Folder lokal: {}", rw_dir.display()));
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
                                            self.tools.rw_status = format!("Gagal menyimpan status retraksi: {e}");
                                        }
                                    }
                                }
                                Err(e) => {
                                    self.tools.rw_status = format!("Gagal memuat CSV Retraction Watch: {e}");
                                }
                            }
                        }
                        ui.separator();
                        ui.label(&self.tools.rw_status);
                    }

                    ToolsTab::ImportMigrate => {
                        ui.label(tr(lang, "Impor Berkas"));
                        ui.colored_label(
                            pal.text_secondary,
                            "Format didukung: BibTeX (.bib), RIS (.ris), EndNote Tagged (.enw), PubMed (.nbib), CSL-JSON (.json), Hayagriva YAML (.yml/.yaml), serta file .pdf.",
                        );
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tools.import_path)
                                    .hint_text("Path file .bib/.ris/.enw/.nbib/.json/.yml atau .pdf")
                                    .desired_width(420.0),
                            );
                            if supports_native_dialog() && ui.button("Browse...").clicked() {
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
                                self.tools.import_status = format!("Mengimpor '{}' di latar belakang...", p.display());
                                self.worker.submit(WorkerJob::ImportFile { path: p });
                            }
                        }

                        ui.separator();
                        ui.label(tr(lang, "Impor dari Zotero/Mendeley (.sqlite)"));
                        ui.colored_label(
                            pal.text_secondary,
                            "Dibaca READ-ONLY dari salinan sementara — database asli Zotero/Mendeley Anda tidak pernah diubah maupun dibuka langsung.",
                        );
                        ui.horizontal(|ui| {
                            ui.label("zotero.sqlite:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tools.zotero_sqlite_path)
                                    .desired_width(330.0),
                            );
                            if supports_native_dialog() && ui.button("Browse...").clicked() {
                                if let Some(p) = pick_file("Pilih zotero.sqlite", "SQLite", &["sqlite"]) {
                                    self.tools.zotero_sqlite_path = p.display().to_string();
                                }
                            }
                            if ui.button("Impor Zotero").clicked() {
                                if self.tools.zotero_sqlite_path.trim().is_empty() {
                                    self.tools.import_status = "Isi path zotero.sqlite terlebih dahulu.".to_string();
                                } else {
                                    self.worker.submit(WorkerJob::MigrateSqlite {
                                        path: PathBuf::from(self.tools.zotero_sqlite_path.trim()),
                                        source: SqliteSource::Zotero,
                                    });
                                    self.tools.import_status = "Membaca salinan zotero.sqlite di latar belakang...".to_string();
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Mendeley .sqlite:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tools.mendeley_sqlite_path)
                                    .desired_width(330.0),
                            );
                            if supports_native_dialog() && ui.button("Browse...").clicked() {
                                if let Some(p) = pick_file("Pilih database Mendeley .sqlite", "SQLite", &["sqlite"]) {
                                    self.tools.mendeley_sqlite_path = p.display().to_string();
                                }
                            }
                            if ui.button("Impor Mendeley").clicked() {
                                if self.tools.mendeley_sqlite_path.trim().is_empty() {
                                    self.tools.import_status = "Isi path database .sqlite Mendeley Desktop terlebih dahulu.".to_string();
                                } else {
                                    self.worker.submit(WorkerJob::MigrateSqlite {
                                        path: PathBuf::from(self.tools.mendeley_sqlite_path.trim()),
                                        source: SqliteSource::Mendeley,
                                    });
                                    self.tools.import_status = "Membaca salinan database Mendeley di latar belakang...".to_string();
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
                            "Ekspor seluruh pustaka aktif (jika tidak dicentang: ekspor yang dicentang/terpilih)",
                        );
                        ui.horizontal(|ui| {
                            ui.label("Format:");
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
                            ui.label("File tujuan:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tools.export_path)
                                    .desired_width(380.0),
                            );
                            if supports_native_dialog() && ui.button("Simpan sebagai...").clicked() {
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
                                        "Berhasil mengekspor {} referensi ke {} ({})",
                                        refs.len(),
                                        dest.display(),
                                        self.tools.export_fmt.label()
                                    );
                                }
                                Err(e) => {
                                    self.tools.export_status = format!("Ekspor gagal: {e}");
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
                                "Dijalankan di thread latar (non-blocking) ke folder exports/. Perubahan disimpan segera ke config.toml.",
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
                ui.horizontal(|ui| {
                    if ui.button(tr(lang, "Tutup")).clicked() {
                        self.tools.open = false;
                    }
                });
            });
        self.tools.open = open && self.tools.open;
    }

    pub(crate) fn show_settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let styles =
            sitasirs_csl_engine::list_available_styles(Some(&self.layout.csl_styles_dir()));
        let hotkey_info = self.hotkey_info.clone();
        let mut open = self.settings_open;
        let mut save_clicked = false;
        let mut cancel_clicked = false;
        let scroll_h = (crate::widgets::modal_bounds(ctx).height() - 118.0).clamp(220.0, 540.0);

        egui::Window::new(tr(lang, "Pengaturan Aplikasi"))
            .open(&mut open)
            .default_size(egui::vec2(790.0, 660.0))
            .min_width(600.0)
            .resizable(true)
            .constrain_to(crate::widgets::modal_bounds(ctx))
            .collapsible(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("settings_scroll")
                    .max_height(scroll_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.columns(2, |cols| {
                            // ── KOLOM KIRI: Bahasa, Tema, CSL, PDF, Tampilan ──
                            let left = &mut cols[0];
                            left.label(
                                egui::RichText::new(tr(lang, "Tampilan & Bahasa"))
                                    .size(13.0)
                                    .strong()
                                    .color(pal.accent),
                            );
                            left.separator();
                            form_label(left, tr(lang, "Bahasa Tampilan"));
                            left.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                for lg in [UiLanguage::Indonesian, UiLanguage::English] {
                                    ui.selectable_value(
                                        &mut self.settings_draft.language,
                                        lg,
                                        lg.display_name(),
                                    );
                                }
                            });

                            form_label(left, tr(lang, "Tema Warna"));
                            left.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                for (th, lbl) in [
                                    (Theme::Light, tr(lang, "Terang")),
                                    (Theme::Dark, tr(lang, "Gelap")),
                                    (Theme::Sepia, tr(lang, "Kertas Sepia")),
                                ] {
                                    ui.selectable_value(
                                        &mut self.settings_draft.theme,
                                        th,
                                        lbl,
                                    );
                                }
                            });

                            form_label(left, tr(lang, "Gaya Sitasi (CSL)"));
                            let style_w = left.available_width();
                            egui::ComboBox::from_id_salt("settings_style_cb")
                                .width(style_w)
                                .selected_text(&self.settings_draft.csl_style_id)
                                .show_ui(left, |ui| {
                                    ui.set_min_width(180.0);
                                    for s in &styles {
                                        ui.selectable_value(
                                            &mut self.settings_draft.csl_style_id,
                                            s.id.clone(),
                                            format!("{} ({})", s.label, s.id),
                                        );
                                    }
                                });

                            form_label(left, tr(lang, "Locale CSL"));
                            egui::ComboBox::from_id_salt("settings_locale_cb")
                                .selected_text(&self.settings_draft.csl_locale)
                                .show_ui(left, |ui| {
                                    for loc in ["id-ID", "en-US"] {
                                        ui.selectable_value(
                                            &mut self.settings_draft.csl_locale,
                                            loc.to_string(),
                                            loc,
                                        );
                                    }
                                });

                            left.label(
                                egui::RichText::new(tr(lang, "Penampilan Teks & PDF"))
                                    .size(13.0)
                                    .strong()
                                    .color(pal.accent),
                            );
                            left.separator();
                            left.checkbox(
                                &mut self.settings_draft.doi_as_url,
                                tr(lang, "Tampilkan DOI sebagai tautan (https://doi.org/...)"),
                            )
                            .on_hover_text(tr(
                                lang,
                                "Hanya memengaruhi tampilan sitasi dan daftar pustaka di pratinjau — format BibTeX dan RIS tidak berubah.",
                            ));
                            left.label(
                                egui::RichText::new(tr(
                                    lang,
                                    "Pratinjau sitasi/daftar pustaka saja; BibTeX & RIS tetap standar.",
                                ))
                                .size(10.5)
                                .color(pal.text_secondary),
                            );
                            left.checkbox(
                                &mut self.settings_draft.compact_rows,
                                tr(lang, "Baris tabel compact (26 px)"),
                            )
                            .on_hover_text(tr(
                                lang,
                                "Nonaktif = tinggi baris nyaman (28 px); Aktif = baris compact (26 px).",
                            ));

                            left.label(
                                egui::RichText::new(tr(lang, "Penamaan File PDF"))
                                    .size(13.0)
                                    .strong()
                                    .color(pal.accent),
                            );
                            left.separator();
                            form_label(left, tr(lang, "Template Nama File PDF (tanpa .pdf)"));
                            left.add(
                                egui::TextEdit::singleline(
                                    &mut self.settings_draft.pdf_rename_template,
                                )
                                .desired_width(left.available_width())
                                .hint_text("{year}_{first_author}_{short_title}"),
                            );
                            left.label(
                                egui::RichText::new(tr(
                                    lang,
                                    "Token: {year}, {first_author}, {authors_short}, {title}, {short_title}, {journal}, {citekey}, {doi_suffix}",
                                ))
                                .monospace()
                                .size(10.0)
                                .color(pal.text_secondary),
                            );
                            left.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                for (preset, short_lbl) in [
                                    ("{year}_{first_author}_{short_title}", "Tahun_Penulis_Judul"),
                                    ("{first_author}_{year}", "Penulis_Tahun"),
                                    ("{citekey}", "Citekey"),
                                ] {
                                    if ui.small_button(short_lbl).clicked() {
                                        self.settings_draft.pdf_rename_template =
                                            preset.to_string();
                                    }
                                }
                            });
                            left.checkbox(
                                &mut self.settings_draft.auto_rename_pdf,
                                tr(lang, "Ubah nama PDF otomatis saat metadata berubah"),
                            );
                            left.checkbox(
                                &mut self.settings_draft.pdf_subfolder_by_year,
                                tr(lang, "Simpan PDF dalam subfolder per tahun"),
                            );

                            // ── KOLOM KANAN: Jaringan, Kredensial, Word, Auto-Sync ──
                            let right = &mut cols[1];
                            right.label(
                                egui::RichText::new(tr(lang, "Jaringan & Layanan Metadata"))
                                    .size(13.0)
                                    .strong()
                                    .color(pal.accent),
                            );
                            right.separator();
                            form_field(
                                right,
                                tr(lang, "Email Polite Pool (Crossref/OpenAlex)"),
                                &mut self.settings_draft.polite_pool_email,
                            );
                            form_label(right, "OpenAlex API Key (opsional)");
                            right.add(
                                egui::TextEdit::singleline(
                                    &mut self.settings_draft.openalex_api_key,
                                )
                                .password(true)
                                .desired_width(right.available_width()),
                            );
                            form_label(right, "Semantic Scholar API Key (opsional)");
                            right.add(
                                egui::TextEdit::singleline(
                                    &mut self.settings_draft.semantic_scholar_api_key,
                                )
                                .password(true)
                                .desired_width(right.available_width()),
                            );

                            form_label(
                                right,
                                tr(lang, "Batas ukuran respons HTTP (MB)"),
                            );
                            right.horizontal(|ui| {
                                ui.add(
                                    egui::DragValue::new(
                                        &mut self.settings_draft.max_http_response_mb,
                                    )
                                    .range(1..=64)
                                    .speed(1),
                                );
                                ui.label(
                                    egui::RichText::new(tr(
                                        lang,
                                        "(1–64 MB, default 20 MB untuk metadata JSON/XML)",
                                    ))
                                    .size(10.5)
                                    .color(pal.text_secondary),
                                );
                            });

                            form_label(
                                right,
                                tr(lang, "Timeout permintaan HTTP (detik)"),
                            );
                            right.horizontal(|ui| {
                                ui.add(
                                    egui::DragValue::new(
                                        &mut self.settings_draft.http_timeout_seconds,
                                    )
                                    .range(2..=120)
                                    .speed(1),
                                );
                                ui.label(
                                    egui::RichText::new(tr(
                                        lang,
                                        "(2–120 detik, default 20 detik)",
                                    ))
                                    .size(10.5)
                                    .color(pal.text_secondary),
                                );
                            });

                            form_label(
                                right,
                                tr(lang, "Batas maksimum unduh PDF (MB)"),
                            );
                            right.add(
                                egui::DragValue::new(
                                    &mut self.settings_draft.max_pdf_download_mb,
                                )
                                .range(10..=500)
                                .speed(5),
                            );

                            right.label(
                                egui::RichText::new(tr(lang, "Auto-Sync Ekspor Bibliografi"))
                                    .size(13.0)
                                    .strong()
                                    .color(pal.accent),
                            );
                            right.separator();
                            right.checkbox(
                                &mut self.settings_draft.auto_sync_bib,
                                tr(lang, "Auto-sync BibTeX (.bib) ke exports/"),
                            );
                            right.checkbox(
                                &mut self.settings_draft.auto_sync_yml,
                                tr(lang, "Auto-sync Hayagriva (.yml) ke exports/"),
                            );
                            right.label(
                                egui::RichText::new(tr(
                                    lang,
                                    "Berjalan di thread latar setiap metadata tersimpan; muncul notifikasi kecil di bawah.",
                                ))
                                .size(10.5)
                                .color(pal.text_secondary),
                            );

                            right.label(
                                egui::RichText::new(tr(lang, "Integrasi Microsoft Word"))
                                    .size(13.0)
                                    .strong()
                                    .color(pal.accent),
                            );
                            right.separator();
                            form_label(right, tr(lang, "Hotkey Word (Quick Citation Picker)"));
                            egui::ComboBox::from_id_salt("settings_hotkey_cb")
                                .width(right.available_width().min(220.0))
                                .selected_text(self.settings_draft.word_hotkey.label())
                                .show_ui(right, |ui| {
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
                            right.label(
                                egui::RichText::new(&hotkey_info)
                                    .size(10.5)
                                    .color(pal.text_secondary),
                            );
                            right.checkbox(
                                &mut self.settings_draft.minimize_to_tray,
                                tr(lang, "Minimalkan ke system tray saat ditutup"),
                            );
                            // Catatan: `mini_floating_toolbar` sengaja tidak ditampilkan lagi sebagai
                            // checkbox di UI Settings, namun field config-nya tetap dipertahankan.
                        });
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if primary_button(ui, &pal, tr(lang, "Simpan Pengaturan"), true).clicked() {
                        save_clicked = true;
                    }
                    if ui.button(tr(lang, "Batalkan")).clicked() {
                        cancel_clicked = true;
                    }
                    ui.label(
                        egui::RichText::new(tr(
                            lang,
                            "Klik Simpan Pengaturan agar tema, bahasa, CSL & jaringan langsung diterapkan.",
                        ))
                        .size(11.0)
                        .color(pal.text_secondary),
                    );
                });
            });

        self.settings_open = open && self.settings_open && !cancel_clicked;
        if save_clicked {
            self.save_settings_draft();
        }
    }
}
