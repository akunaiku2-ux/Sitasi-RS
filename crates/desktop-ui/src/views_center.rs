//! Panel tengah: header konteks koleksi, pencarian instan (mendukung URL DOI penuh), chip filter aktif,
//! tampilan ganda **Kartu Editorial** (default) & **Tabel Kompak** bervirtualisasi, drag-and-drop, dan empty-state.

use egui::{Align, Align2, FontId, Label, Layout, Pos2, Rect, RichText, Sense, TextEdit, Ui, Vec2};
use egui_extras::{Column, TableBuilder};
use sitasirs_core_model::{UiLanguage, VerificationStatus};

use crate::app::SitasiRsApp;
use crate::i18n::tr;
use crate::icons::{IconKind, paint_icon, paint_sort_marker, paint_status_dot};
use crate::logic::collection_breadcrumb;
use crate::state::{
    DragRefsPayload, ListViewMode, NavSelection, RightTab, SORT_COLS, STATUS_FILTERS, SortCol,
    StatusFilter, sort_col_label, status_filter_label,
};
use crate::theme::{AppPalette, palette_for};
use crate::widgets::{
    ellipsize_text, icon_tool_button, label_tool_button, menu_item, menu_item_tip, mix_color,
    primary_button,
};

/// Kunci cache daftar baris: berubah bila data, bahasa, tema, atau kepadatan berubah.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct RowsCacheKey {
    pub(crate) revision: u64,
    pub(crate) language: UiLanguage,
    pub(crate) theme: sitasirs_core_model::Theme,
    pub(crate) compact: bool,
}

pub(crate) struct RowData {
    id: String,
    title: String,
    authors: String,
    year: String,
    venue: String,
    doi: String,
    has_pdf: bool,
    retracted: bool,
    status_label: &'static str,
    status_color: egui::Color32,
    tooltip: String,
}

enum RowCmd {
    WordInsert(Vec<String>),
    CopyCitation(Vec<String>),
    CopyDoi(Vec<String>),
    OpenBrowser(Vec<String>),
    Verify(Vec<String>),
    OpenPdf(String),
    EditOne(String),
    AddToCol(String, Vec<String>),
    RemoveFromCol(String, Vec<String>),
    MoveTrash(Vec<String>),
    RestoreTrash(Vec<String>),
    PermDelete(Vec<String>),
}

impl SitasiRsApp {
    pub(crate) fn ui_center_panel(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let w = ui.available_width().max(160.0);

        self.render_center_header(ui, &pal, w);

        // Baris pencarian + filter status + pengurutan + toggle Kartu/Tabel (fixed 34 px).
        ui.allocate_ui_with_layout(
            Vec2::new(w, 34.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let has_query = !self.search_query.is_empty();
                let clear_w = if has_query { 32.0 } else { 0.0 };
                let fixed_right = clear_w + 106.0 + 86.0 + 30.0 + 64.0 + 46.0;
                let search_w = (ui.available_width() - fixed_right).max(90.0);
                let search_resp = ui.add_sized(
                    Vec2::new(search_w, 27.0),
                    TextEdit::singleline(&mut self.search_query).hint_text(tr(
                        lang,
                        "Cari judul, penulis, tag, tahun — atau tempel https://doi.org/10.xxxx/...",
                    )),
                );
                if self.focus_search_requested {
                    search_resp.request_focus();
                    self.focus_search_requested = false;
                }
                if search_resp.changed() {
                    self.recompute_visible();
                }

                if has_query
                    && icon_tool_button(
                        ui,
                        &pal,
                        IconKind::Close,
                        tr(lang, "Hapus isi pencarian"),
                        true,
                        false,
                    )
                    .clicked()
                {
                    self.search_query.clear();
                    self.recompute_visible();
                }

                egui::ComboBox::from_id_salt("status_filter_cb")
                    .width(104.0)
                    .selected_text(
                        RichText::new(tr(lang, status_filter_label(self.status_filter))).size(12.0),
                    )
                    .show_ui(ui, |ui| {
                        ui.set_min_width(150.0);
                        for sf in STATUS_FILTERS {
                            if ui
                                .selectable_label(
                                    self.status_filter == sf,
                                    tr(lang, status_filter_label(sf)),
                                )
                                .clicked()
                            {
                                self.status_filter = sf;
                                self.filter_dirty = true;
                                ui.close();
                            }
                        }
                    });
                self.recompute_visible_if_dirty();

                egui::ComboBox::from_id_salt("sort_col_cb")
                    .width(86.0)
                    .selected_text(
                        RichText::new(tr(lang, sort_col_label(self.sort_col))).size(12.0),
                    )
                    .show_ui(ui, |ui| {
                        ui.set_min_width(120.0);
                        for sc in SORT_COLS {
                            if ui
                                .selectable_label(self.sort_col == sc, tr(lang, sort_col_label(sc)))
                                .clicked()
                            {
                                self.sort_col = sc;
                                self.filter_dirty = true;
                                ui.close();
                            }
                        }
                    });
                self.recompute_visible_if_dirty();

                let (dir_icon, dir_tip) = if self.sort_asc {
                    (
                        IconKind::SortAsc,
                        tr(lang, "Urutan menaik — klik untuk membalik menjadi menurun"),
                    )
                } else {
                    (
                        IconKind::SortDesc,
                        tr(lang, "Urutan menurun — klik untuk membalik menjadi menaik"),
                    )
                };
                if icon_tool_button(ui, &pal, dir_icon, dir_tip, true, false).clicked() {
                    self.sort_asc = !self.sort_asc;
                    self.recompute_visible();
                }

                // Segmented view toggle: Kartu Editorial (default) ↔ Tabel Kompak.
                let cards_active = self.list_view_mode == ListViewMode::Cards;
                if icon_tool_button(
                    ui,
                    &pal,
                    IconKind::LayoutCards,
                    tr(lang, "Tampilan Kartu Editorial"),
                    true,
                    cards_active,
                )
                .clicked()
                {
                    self.list_view_mode = ListViewMode::Cards;
                    self.cfg.compact_table_view = false;
                    self.persist_cfg();
                }
                if icon_tool_button(
                    ui,
                    &pal,
                    IconKind::LayoutTable,
                    tr(lang, "Tampilan Tabel Kompak"),
                    true,
                    !cards_active,
                )
                .clicked()
                {
                    self.list_view_mode = ListViewMode::Table;
                    self.cfg.compact_table_view = true;
                    self.persist_cfg();
                }
            },
        );

        // Strip chip filter aktif / panduan singkat (fixed 28 px).
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), 28.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let mut chips_shown = false;
                if !self.search_query.trim().is_empty() {
                    let q_short: String = self.search_query.trim().chars().take(28).collect();
                    ui.label(
                        RichText::new(format!("Kunci: \"{q_short}\""))
                            .size(11.0)
                            .color(pal.accent),
                    );
                    chips_shown = true;
                }
                if self.status_filter != StatusFilter::All {
                    ui.label(
                        RichText::new(format!(
                            "• {}",
                            tr(lang, status_filter_label(self.status_filter))
                        ))
                            .size(11.0)
                            .color(pal.text_secondary),
                    );
                    chips_shown = true;
                }
                if !matches!(self.nav, NavSelection::All) {
                    ui.label(
                        RichText::new(format!("• {}", tr(lang, &self.current_nav_title())))
                            .size(11.0)
                            .color(pal.text_secondary),
                    );
                    chips_shown = true;
                }
                if chips_shown {
                    if ui.small_button(tr(lang, "Reset Filter")).clicked() {
                        self.reset_filters();
                    }
                    if !matches!(self.nav, NavSelection::All)
                        && ui.small_button(tr(lang, "Semua Referensi")).clicked()
                    {
                        self.navigate_to(NavSelection::All);
                    }
                } else {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Klik pilih • Ctrl/Shift+klik banyak • Klik ganda buka PDF • Seret ke koleksi",
                        ))
                        .size(10.5)
                        .color(pal.text_secondary),
                    );
                }
            },
        );
        ui.separator();

        if self.visible_refs.is_empty() {
            self.render_empty_state(ui, &pal);
            return;
        }

        match self.list_view_mode {
            ListViewMode::Cards => self.render_refs_cards(ui, &pal),
            ListViewMode::Table => self.render_refs_table(ui, &pal),
        }
    }

    fn recompute_visible_if_dirty(&mut self) {
        if self.filter_dirty {
            self.recompute_visible();
        }
    }

    fn render_center_header(&mut self, ui: &mut Ui, pal: &AppPalette, w: f32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 42.0), Sense::hover());
        let cy = rect.center().y;

        paint_icon(
            ui.painter(),
            Rect::from_center_size(Pos2::new(rect.left() + 12.0, cy), Vec2::new(20.0, 20.0)),
            self.current_nav_icon(),
            pal.accent,
        );

        let title = match &self.nav {
            NavSelection::Collection(cid) => {
                let bc = collection_breadcrumb(&self.collections, cid);
                if bc.is_empty() {
                    self.current_nav_title()
                } else {
                    bc
                }
            }
            _ => self.current_nav_title(),
        };
        // Judul panel harus mengikuti bahasa antarmuka (audit U-P1-05).
        let title = tr(self.cfg.language, title.as_str()).to_string();

        let right_txt = if !self.pdf_import_queue.is_empty() {
            format!(
                "{} item  •  {} PDF dalam antrean",
                self.visible_refs.len(),
                self.pdf_import_queue.len()
            )
        } else if self.scope_refs.len() != self.visible_refs.len() {
            format!(
                "{} dari {} item",
                self.visible_refs.len(),
                self.scope_refs.len()
            )
        } else {
            format!("{} item", self.visible_refs.len())
        };

        let rfont = FontId::proportional(12.0);
        let rg = ui
            .painter()
            .layout_no_wrap(right_txt, rfont, pal.text_secondary);
        let right_w = rg.size().x;
        ui.painter().galley(
            Pos2::new(rect.right() - 6.0 - right_w, cy - rg.size().y * 0.5),
            rg,
            pal.text_secondary,
        );

        let tfont = FontId::proportional(16.0);
        let max_title_w = (w - right_w - 56.0).max(80.0);
        let shown = ellipsize_text(ui.painter(), &title, &tfont, max_title_w);
        ui.painter().text(
            Pos2::new(rect.left() + 28.0, cy),
            Align2::LEFT_CENTER,
            shown,
            tfont,
            pal.text_main,
        );
    }

    fn render_empty_state(&mut self, ui: &mut Ui, pal: &AppPalette) {
        let lang = self.cfg.language;
        let filtered_or_scope = self.has_active_filters() || !matches!(self.nav, NavSelection::All);

        let h = ui.available_height().max(160.0);
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), h),
            Layout::top_down(Align::Center),
            |ui| {
                ui.add_space((h * 0.14).min(64.0));
                let (irect, _) = ui.allocate_exact_size(Vec2::new(44.0, 44.0), Sense::hover());
                paint_icon(ui.painter(), irect, IconKind::Inbox, pal.accent);

                ui.add_space(8.0);
                ui.label(
                    RichText::new(tr(
                        lang,
                        if filtered_or_scope {
                            "Tidak ada referensi yang cocok dengan tampilan saat ini"
                        } else {
                            "Pustaka Anda masih kosong"
                        },
                    ))
                    .size(15.0)
                    .strong()
                    .color(pal.text_main),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Tambahkan dari DOI/PMID/judul, buat entri manual, atau impor berkas PDF / BibTeX / RIS.",
                    ))
                    .size(12.0)
                    .color(pal.text_secondary),
                );
                ui.add_space(14.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if primary_button(ui, pal, tr(lang, "Tambah via DOI / Judul…"), true).clicked()
                    {
                        self.open_quick_add_modal(None);
                    }
                    if label_tool_button(ui, pal, IconKind::Plus, tr(lang, "Manual…"), true, false)
                        .clicked()
                    {
                        self.open_manual_add_window();
                    }
                    if label_tool_button(
                        ui,
                        pal,
                        IconKind::FilePdf,
                        tr(lang, "Impor PDF…"),
                        true,
                        false,
                    )
                    .clicked()
                    {
                        self.open_import_pdf_picker();
                    }
                    if label_tool_button(
                        ui,
                        pal,
                        IconKind::Import,
                        tr(lang, "BibTeX/RIS…"),
                        true,
                        false,
                    )
                    .clicked()
                    {
                        self.open_import_reference_picker();
                    }
                });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if self.has_active_filters()
                        && label_tool_button(
                            ui,
                            pal,
                            IconKind::Refresh,
                            tr(lang, "Reset Filter"),
                            true,
                            false,
                        )
                        .clicked()
                    {
                        self.reset_filters();
                    }
                    if !matches!(self.nav, NavSelection::All)
                        && label_tool_button(
                            ui,
                            pal,
                            IconKind::Library,
                            "Semua Referensi",
                            true,
                            false,
                        )
                        .clicked()
                    {
                        self.navigate_to(NavSelection::All);
                    }
                });
            },
        );
    }

    /// Mengembalikan daftar baris siap-render; dibangun **hanya** ketika data berubah.
    ///
    /// Sebelumnya `build_rows_data()` dipanggil setiap frame untuk seluruh referensi
    /// (lengkap dengan beberapa alokasi `String` per baris), sehingga virtualisasi pelukisan
    /// tidak memberi manfaat nyata (audit U-P1-02).
    fn ensure_rows_cache(&mut self, pal: &AppPalette) -> std::sync::Arc<Vec<RowData>> {
        let kunci = RowsCacheKey {
            revision: self.rows_revision,
            language: self.cfg.language,
            theme: self.cfg.theme,
            compact: self.cfg.compact_rows,
        };
        let perlu_bangun = self.rows_cache.as_ref().is_none_or(|(k, _)| *k != kunci);
        if perlu_bangun {
            let data = self.build_rows_data(pal);
            self.rows_cache = Some((kunci, std::sync::Arc::new(data)));
        }
        match &self.rows_cache {
            Some((_, arc)) => std::sync::Arc::clone(arc),
            None => std::sync::Arc::new(Vec::new()),
        }
    }

    fn build_rows_data(&self, pal: &AppPalette) -> Vec<RowData> {
        let lang = self.cfg.language;
        self.visible_refs
            .iter()
            .map(|r| {
                let retracted =
                    r.retraction_status != sitasirs_core_model::RetractionStatus::None;
                let (slabel, scolor): (&'static str, egui::Color32) = match r.verification_status {
                    VerificationStatus::Verified => ("Terverifikasi", pal.verified),
                    VerificationStatus::NeedsReview => ("Perlu Cek", pal.needs_review),
                    VerificationStatus::Unresolved => ("Belum Jelas", pal.unresolved),
                };
                let doi_txt = if r.doi.trim().is_empty() {
                    "(tanpa DOI)".to_string()
                } else {
                    r.doi.clone()
                };
                let ret_note = if retracted {
                    if r.retraction_note.trim().is_empty() {
                        format!(
                            "\n{}",
                            tr(
                                lang,
                                "STATUS RETRAKSI / PERINGATAN: artikel memiliki tanda retraksi atau pernyataan kekhawatiran.",
                            )
                        )
                    } else {
                        format!(
                            "\n{} {}",
                            tr(lang, "STATUS RETRAKSI / PERINGATAN:"),
                            r.retraction_note
                        )
                    }
                } else {
                    String::new()
                };
                let tip = format!(
                    "{}\nPenulis: {}\nDOI: {}\nStatus verifikasi: {} (skor {}){}\n\nKlik kanan untuk aksi cepat • Seret ke koleksi di kiri.",
                    r.title,
                    crate::authors_short_text(r),
                    doi_txt,
                    slabel,
                    r.confidence_score,
                    ret_note,
                );
                RowData {
                    id: r.id.clone(),
                    title: if r.title.trim().is_empty() {
                        "(Tanpa judul)".to_string()
                    } else {
                        r.title.clone()
                    },
                    authors: crate::authors_short_text(r),
                    year: r.year.map(|y| y.to_string()).unwrap_or_default(),
                    venue: r.container_title.clone(),
                    doi: r.doi.trim().to_string(),
                    has_pdf: self.pdf_ref_ids.contains(&r.id),
                    retracted,
                    status_label: slabel,
                    status_color: scolor,
                    tooltip: tip,
                }
            })
            .collect()
    }

    fn render_refs_cards(&mut self, ui: &mut Ui, pal: &AppPalette) {
        let rows_data = self.ensure_rows_cache(pal);
        let is_trash_nav = matches!(self.nav, NavSelection::Trash);
        let active_col_id = match &self.nav {
            NavSelection::Collection(c) => Some(c.clone()),
            _ => None,
        };
        let cols_for_menu = self.collections.clone();
        let lang = self.cfg.language;
        let ctx_for_rows = ui.ctx().clone();

        let card_h = if self.cfg.compact_rows { 72.0 } else { 82.0 };
        let card_gap = 7.0;
        let card_step = card_h + card_gap;

        let mut clicked: Vec<(usize, bool, bool)> = Vec::new();
        let mut double_clicked: Vec<usize> = Vec::new();
        let mut cmds: Vec<RowCmd> = Vec::new();

        let font_title = FontId::proportional(if self.cfg.compact_rows { 12.6 } else { 13.4 });
        let font_meta = FontId::proportional(11.4);
        // 10,3 px terlalu kecil untuk teks informatif penting (audit U-P1-08).
        let font_badge = FontId::proportional(11.5);

        let mut scroll_area = egui::ScrollArea::vertical()
            .id_salt("sitasi_refs_cards")
            .auto_shrink([false, false]);
        if let Some(r_idx) = self.pending_scroll_row.take() {
            let view_h = ui.available_height().max(card_step);
            let target_y = ((r_idx as f32 * card_step) - (view_h - card_step) * 0.5).max(0.0);
            scroll_area = scroll_area.vertical_scroll_offset(target_y);
        }
        scroll_area.show_rows(ui, card_step, rows_data.len(), |ui, row_range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for idx in row_range {
                let rd = &rows_data[idx];
                let is_primary = self.selected_id.as_deref() == Some(rd.id.as_str());
                let is_checked = self.checked_ids.contains(&rd.id);
                let is_sel = is_primary || is_checked;

                let (slot_rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), card_step),
                    Sense::click_and_drag(),
                );
                let card_rect = Rect::from_min_max(
                    slot_rect.left_top(),
                    Pos2::new(slot_rect.right() - 4.0, slot_rect.top() + card_h),
                );

                let hov_t =
                    ui.ctx()
                        .animate_bool_with_time(resp.id.with("card_h"), resp.hovered(), 0.14);
                let sel_t = ui
                    .ctx()
                    .animate_bool_with_time(resp.id.with("card_s"), is_sel, 0.16);

                let base_bg = if self.cfg.theme == sitasirs_core_model::Theme::Dark {
                    mix_color(pal.bg_main, pal.bg_sidebar, 0.55)
                } else {
                    mix_color(pal.bg_main, egui::Color32::WHITE, 0.55)
                };
                let fill = if sel_t > 0.01 {
                    mix_color(base_bg, pal.accent, 0.10 * sel_t + 0.04 * hov_t)
                } else if hov_t > 0.01 {
                    mix_color(base_bg, pal.row_hover, 0.85 * hov_t)
                } else {
                    base_bg
                };
                let stroke_col = if is_sel {
                    mix_color(pal.border, pal.accent, 0.55)
                } else if resp.hovered() {
                    mix_color(pal.border, pal.accent, 0.25)
                } else {
                    pal.border
                };

                let painter = ui.painter();
                painter.rect_filled(card_rect, 8.0, fill);
                painter.rect_stroke(
                    card_rect,
                    8.0,
                    egui::Stroke::new(1.0, stroke_col),
                    egui::StrokeKind::Inside,
                );

                // Garis aksen kiri khas "Naskah" pada kartu terpilih atau teretraksi.
                if rd.retracted {
                    let stripe = Rect::from_min_max(
                        Pos2::new(card_rect.left(), card_rect.top() + 8.0),
                        Pos2::new(card_rect.left() + 3.5, card_rect.bottom() - 8.0),
                    );
                    painter.rect_filled(stripe, 2.0, pal.unresolved);
                } else if sel_t > 0.01 {
                    let stripe_h = (card_rect.height() - 16.0) * sel_t;
                    let stripe = Rect::from_center_size(
                        Pos2::new(card_rect.left() + 1.8, card_rect.center().y),
                        Vec2::new(3.5, stripe_h),
                    );
                    painter.rect_filled(stripe, 2.0, pal.accent);
                }

                let pad_x = 14.0;
                let text_w = (card_rect.width() - pad_x * 2.0 - 4.0).max(60.0);
                let x0 = card_rect.left() + pad_x;

                // Baris 1: Judul artikel.
                let title_y = card_rect.top() + if self.cfg.compact_rows { 16.0 } else { 19.0 };
                let shown_title = ellipsize_text(painter, &rd.title, &font_title, text_w);
                painter.text(
                    Pos2::new(x0, title_y),
                    Align2::LEFT_CENTER,
                    shown_title,
                    font_title.clone(),
                    if is_sel { pal.accent } else { pal.text_main },
                );

                // Baris 2: Penulis · Tahun · Jurnal.
                let meta_y = card_rect.top() + if self.cfg.compact_rows { 36.0 } else { 40.0 };
                let mut meta_parts: Vec<&str> = Vec::with_capacity(3);
                if !rd.authors.is_empty() {
                    meta_parts.push(rd.authors.as_str());
                }
                if !rd.year.is_empty() {
                    meta_parts.push(rd.year.as_str());
                }
                if !rd.venue.is_empty() {
                    meta_parts.push(rd.venue.as_str());
                }
                let meta_raw = if meta_parts.is_empty() {
                    "Tanpa detail publikasi".to_string()
                } else {
                    meta_parts.join("  ·  ")
                };
                let shown_meta = ellipsize_text(painter, &meta_raw, &font_meta, text_w);
                painter.text(
                    Pos2::new(x0, meta_y),
                    Align2::LEFT_CENTER,
                    shown_meta,
                    font_meta.clone(),
                    pal.text_secondary,
                );

                // Baris 3: Micro-pill status verifikasi, PDF, retraksi, & chip DOI.
                let pill_y = card_rect.bottom() - if self.cfg.compact_rows { 15.0 } else { 18.0 };
                let mut px = x0;

                // Pill status verifikasi.
                let st_galley = painter.layout_no_wrap(
                    tr(lang, rd.status_label).to_string(),
                    font_badge.clone(),
                    rd.status_color,
                );
                let st_rect = Rect::from_min_size(
                    Pos2::new(px, pill_y - 9.0),
                    Vec2::new(st_galley.size().x + 20.0, 18.0),
                );
                painter.rect_filled(st_rect, 9.0, mix_color(fill, rd.status_color, 0.14));
                painter.circle_filled(
                    Pos2::new(st_rect.left() + 8.0, pill_y),
                    3.0,
                    rd.status_color,
                );
                painter.galley(
                    Pos2::new(st_rect.left() + 14.0, pill_y - st_galley.size().y * 0.5),
                    st_galley,
                    rd.status_color,
                );
                px = st_rect.right() + 7.0;

                // Pill PDF bila terlampir.
                if rd.has_pdf {
                    let pdf_galley =
                        painter.layout_no_wrap("PDF".to_string(), font_badge.clone(), pal.accent);
                    let pdf_rect = Rect::from_min_size(
                        Pos2::new(px, pill_y - 9.0),
                        Vec2::new(pdf_galley.size().x + 24.0, 18.0),
                    );
                    painter.rect_filled(pdf_rect, 9.0, mix_color(fill, pal.accent, 0.13));
                    paint_icon(
                        painter,
                        Rect::from_center_size(
                            Pos2::new(pdf_rect.left() + 10.0, pill_y),
                            Vec2::new(11.0, 11.0),
                        ),
                        IconKind::FilePdf,
                        pal.accent,
                    );
                    painter.galley(
                        Pos2::new(pdf_rect.left() + 17.5, pill_y - pdf_galley.size().y * 0.5),
                        pdf_galley,
                        pal.accent,
                    );
                    px = pdf_rect.right() + 7.0;
                }

                // Pill Retraksi bila ditandai.
                if rd.retracted {
                    let ret_galley = painter.layout_no_wrap(
                        "Retraksi".to_string(),
                        font_badge.clone(),
                        pal.unresolved,
                    );
                    let ret_rect = Rect::from_min_size(
                        Pos2::new(px, pill_y - 9.0),
                        Vec2::new(ret_galley.size().x + 14.0, 18.0),
                    );
                    painter.rect_filled(ret_rect, 9.0, mix_color(fill, pal.unresolved, 0.16));
                    painter.galley(
                        Pos2::new(ret_rect.left() + 7.0, pill_y - ret_galley.size().y * 0.5),
                        ret_galley,
                        pal.unresolved,
                    );
                    px = ret_rect.right() + 7.0;
                }

                // DOI chip ringkas di sisi kanan bila masih ada ruang (hormati opsi `doi_as_url`).
                let rem_w = card_rect.right() - pad_x - px;
                if !rd.doi.is_empty() && rem_w > 90.0 {
                    let doi_label = if self.cfg.doi_as_url {
                        format!("https://doi.org/{}", rd.doi)
                    } else {
                        format!("doi:{}", rd.doi)
                    };
                    let doi_shown =
                        ellipsize_text(painter, &doi_label, &font_badge, rem_w.min(260.0));
                    painter.text(
                        Pos2::new(card_rect.right() - pad_x, pill_y),
                        Align2::RIGHT_CENTER,
                        doi_shown,
                        font_badge.clone(),
                        pal.text_secondary,
                    );
                }

                if resp.drag_started() {
                    let payload_ids = if self.checked_ids.contains(&rd.id) {
                        self.checked_ids.iter().cloned().collect()
                    } else {
                        vec![rd.id.clone()]
                    };
                    egui::DragAndDrop::set_payload(&ctx_for_rows, DragRefsPayload(payload_ids));
                }

                let resp = resp.on_hover_text(rd.tooltip.as_str());
                let target_ids: Vec<String> = if self.checked_ids.contains(&rd.id) {
                    self.checked_ids.iter().cloned().collect()
                } else {
                    vec![rd.id.clone()]
                };
                resp.context_menu(|ui| {
                    ui.set_min_width(250.0);
                    if target_ids.len() > 1 {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                target_ids.len(),
                                tr(lang, "referensi dipilih")
                            ))
                            .size(10.5)
                            .color(pal.text_secondary),
                        );
                    }
                    ui.separator();
                    if menu_item(
                        ui,
                        pal,
                        Some(IconKind::Word),
                        tr(lang, "Sisipkan ke Microsoft Word"),
                        "",
                        true,
                    ) {
                        cmds.push(RowCmd::WordInsert(target_ids.clone()));
                    }
                    if menu_item(
                        ui,
                        pal,
                        Some(IconKind::Quote),
                        tr(lang, "Salin Sitasi ke Clipboard"),
                        "",
                        true,
                    ) {
                        cmds.push(RowCmd::CopyCitation(target_ids.clone()));
                    }
                    if menu_item(
                        ui,
                        pal,
                        Some(IconKind::Copy),
                        tr(lang, "Salin DOI"),
                        "",
                        true,
                    ) {
                        cmds.push(RowCmd::CopyDoi(target_ids.clone()));
                    }
                    if menu_item(
                        ui,
                        pal,
                        Some(IconKind::OpenExternal),
                        tr(lang, "Buka DOI / URL di Browser"),
                        "",
                        true,
                    ) {
                        cmds.push(RowCmd::OpenBrowser(target_ids.clone()));
                    }
                    ui.separator();
                    let can_open_pdf = target_ids.len() == 1 && rd.has_pdf;
                    let pdf_tip = if can_open_pdf {
                        ""
                    } else if !rd.has_pdf {
                        tr(lang, "Referensi ini belum memiliki lampiran PDF.")
                    } else {
                        tr(lang, "Pilih satu referensi saja untuk membuka PDF.")
                    };
                    if menu_item_tip(
                        ui,
                        pal,
                        Some(IconKind::FilePdf),
                        tr(lang, "Buka PDF"),
                        "",
                        can_open_pdf,
                        pdf_tip,
                    ) {
                        cmds.push(RowCmd::OpenPdf(rd.id.clone()));
                    }
                    if menu_item(
                        ui,
                        pal,
                        Some(IconKind::Pen),
                        tr(lang, "Edit Metadata (Panel Kanan)"),
                        "",
                        true,
                    ) {
                        cmds.push(RowCmd::EditOne(rd.id.clone()));
                    }
                    if menu_item(
                        ui,
                        pal,
                        Some(IconKind::ShieldAlert),
                        tr(lang, "Verifikasi Metadata Online…"),
                        "",
                        true,
                    ) {
                        cmds.push(RowCmd::Verify(target_ids.clone()));
                    }
                    ui.separator();
                    ui.menu_button(tr(lang, "Masukkan ke Koleksi"), |ui| {
                        ui.set_min_width(220.0);
                        if cols_for_menu.is_empty() {
                            ui.label(tr(lang, "Belum ada koleksi."));
                        }
                        for col in &cols_for_menu {
                            if menu_item(ui, pal, Some(IconKind::Folder), &col.name, "", true) {
                                cmds.push(RowCmd::AddToCol(col.id.clone(), target_ids.clone()));
                            }
                        }
                    });
                    if let Some(acid) = &active_col_id {
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::FolderOpen),
                            tr(lang, "Keluarkan dari Koleksi Ini"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::RemoveFromCol(acid.clone(), target_ids.clone()));
                        }
                    }
                    ui.separator();
                    if is_trash_nav {
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::Undo),
                            tr(lang, "Pulihkan dari Sampah"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::RestoreTrash(target_ids.clone()));
                        }
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::Trash),
                            tr(lang, "Hapus Permanen…"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::PermDelete(target_ids.clone()));
                        }
                    } else if menu_item(
                        ui,
                        pal,
                        Some(IconKind::Trash),
                        tr(lang, "Pindahkan ke Sampah"),
                        "",
                        true,
                    ) {
                        cmds.push(RowCmd::MoveTrash(target_ids.clone()));
                    }
                });

                let modifiers = ctx_for_rows.input(|i| i.modifiers);
                if resp.clicked() {
                    clicked.push((idx, modifiers.ctrl || modifiers.command, modifiers.shift));
                }
                if resp.double_clicked() {
                    double_clicked.push(idx);
                }
            }
        });

        let visible_ids_now: Vec<String> = rows_data.iter().map(|r| r.id.clone()).collect();
        self.apply_row_interactions(
            ui.ctx(),
            &rows_data,
            &visible_ids_now,
            clicked,
            double_clicked,
            cmds,
        );
    }

    fn apply_row_interactions(
        &mut self,
        ctx: &egui::Context,
        rows_data: &[RowData],
        visible_ids_now: &[String],
        clicked: Vec<(usize, bool, bool)>,
        double_clicked: Vec<usize>,
        cmds: Vec<RowCmd>,
    ) {
        for (idx, ctrl, shift) in clicked {
            if let Some(rd) = rows_data.get(idx) {
                let next_sel = crate::logic::compute_click_selection(
                    visible_ids_now,
                    &self.checked_ids,
                    &rd.id,
                    idx,
                    ctrl,
                    shift,
                    self.sel_anchor,
                );
                self.checked_ids = next_sel.checked;
                self.sel_anchor = next_sel.anchor;
                let has_primary = next_sel.primary.is_some();
                self.select_reference(next_sel.primary);
                if has_primary {
                    self.show_right_panel = true;
                }
            }
        }

        for idx in double_clicked {
            if let Some(rd) = rows_data.get(idx) {
                if rd.has_pdf {
                    self.checked_ids.clear();
                    self.checked_ids.insert(rd.id.clone());
                    self.select_reference(Some(rd.id.clone()));
                    self.open_pdf_for_selected();
                } else {
                    self.checked_ids.clear();
                    self.checked_ids.insert(rd.id.clone());
                    self.select_reference(Some(rd.id.clone()));
                    self.show_right_panel = true;
                    self.right_tab = RightTab::Details;
                }
            }
        }

        for c in cmds {
            match c {
                RowCmd::WordInsert(ids) => {
                    let refs = self.collect_refs_by_ids(&ids);
                    self.insert_refs_into_word(&refs);
                }
                RowCmd::CopyCitation(ids) => {
                    let refs = self.collect_refs_by_ids(&ids);
                    self.copy_refs_citation_to_clipboard(ctx, refs);
                }
                RowCmd::CopyDoi(ids) => {
                    let refs = self.collect_refs_by_ids(&ids);
                    self.copy_refs_doi_to_clipboard(ctx, refs);
                }
                RowCmd::OpenBrowser(ids) => {
                    let refs = self.collect_refs_by_ids(&ids);
                    self.open_refs_url_in_browser(ctx, refs);
                }
                RowCmd::Verify(ids) => {
                    self.open_verify_for_ids(&ids);
                }
                RowCmd::OpenPdf(id) => {
                    self.checked_ids.clear();
                    self.checked_ids.insert(id.clone());
                    self.select_reference(Some(id));
                    self.open_pdf_for_selected();
                }
                RowCmd::EditOne(id) => {
                    self.checked_ids.clear();
                    self.checked_ids.insert(id.clone());
                    self.select_reference(Some(id));
                    self.show_right_panel = true;
                    self.right_tab = RightTab::Details;
                }
                RowCmd::AddToCol(cid, ids) => {
                    self.add_ids_to_collection(&ids, &cid);
                }
                RowCmd::RemoveFromCol(cid, ids) => {
                    self.remove_ids_from_collection(&ids, &cid);
                }
                RowCmd::MoveTrash(ids) => {
                    self.move_ids_to_trash(&ids);
                }
                RowCmd::RestoreTrash(ids) => {
                    self.restore_ids_from_trash(&ids);
                }
                RowCmd::PermDelete(ids) => {
                    self.confirm_perm_delete_ids = ids;
                }
            }
        }
    }

    fn render_refs_table(&mut self, ui: &mut Ui, pal: &AppPalette) {
        let rows_data = self.ensure_rows_cache(pal);

        let is_trash_nav = matches!(self.nav, NavSelection::Trash);
        let active_col_id = match &self.nav {
            NavSelection::Collection(c) => Some(c.clone()),
            _ => None,
        };
        let cols_for_menu = self.collections.clone();

        let mut clicked: Vec<(usize, bool, bool)> = Vec::new();
        let mut double_clicked: Vec<usize> = Vec::new();
        let mut cmds: Vec<RowCmd> = Vec::new();
        let mut sort_clicks: Vec<SortCol> = Vec::new();

        let sort_col_now = self.sort_col;
        let sort_asc_now = self.sort_asc;
        let visible_ids_now: Vec<String> = rows_data.iter().map(|r| r.id.clone()).collect();

        let ctx_for_rows = ui.ctx().clone();
        let prev_bg = ui.visuals().selection.bg_fill;
        let prev_stroke = ui.visuals().selection.stroke.color;
        ui.visuals_mut().selection.bg_fill = mix_color(pal.bg_main, pal.accent, 0.11);
        ui.visuals_mut().selection.stroke.color = pal.accent;

        let lang = self.cfg.language;
        let row_h = if self.cfg.compact_rows { 26.0 } else { 28.0 };

        // Saat ruang sempit (panel kanan terbuka pada jendela minimum), kolom non-prioritas
        // menyusut drastis dan judul tetap terbaca utuh — sebelumnya lima `at_least` berjumlah
        // 528 px memaksa tabel meluap tanpa jalan gulir horizontal (audit U-P2-14).
        let ruang = ui.available_width();
        let sempit = ruang < 620.0;
        let mut tbuilder = TableBuilder::new(ui)
            .id_salt("sitasi_refs_table")
            .striped(true)
            .resizable(true)
            .sense(Sense::click_and_drag())
            .cell_layout(Layout::left_to_right(Align::Center).with_main_align(Align::Min))
            .cell_margin(egui::Margin::symmetric(6, 0))
            .auto_shrink([false, false])
            .min_scrolled_height(100.0)
            .column(
                Column::initial(104.0)
                    .at_least(if sempit { 64.0 } else { 92.0 })
                    .clip(true),
            )
            .column(
                Column::remainder()
                    .at_least(if sempit { 120.0 } else { 180.0 })
                    .clip(true),
            )
            .column(
                Column::initial(190.0)
                    .at_least(if sempit { 72.0 } else { 110.0 })
                    .clip(true),
            )
            .column(
                Column::initial(64.0)
                    .at_least(if sempit { 40.0 } else { 56.0 })
                    .clip(true),
            )
            .column(
                Column::initial(180.0)
                    .at_least(if sempit { 48.0 } else { 90.0 })
                    .clip(true),
            );

        if let Some(r_idx) = self.pending_scroll_row.take() {
            tbuilder = tbuilder.scroll_to_row(r_idx, Some(Align::Center));
        }

        tbuilder
            .header(26.0, |mut header| {
                header.col(|ui| {
                    // Kolom Status: isi menggambar titik status (slot 11px + gap 4px = 15px);
                    // header digambar di x teks isi itu sendiri (r.left() + 15.0).
                    let cw = ui.available_width().max(40.0);
                    let (r, _) = ui.allocate_exact_size(Vec2::new(cw, 24.0), Sense::hover());
                    ui.painter().text(
                        Pos2::new(r.left() + 15.0, r.center().y),
                        Align2::LEFT_CENTER,
                        tr(lang, "Status"),
                        FontId::proportional(11.5),
                        pal.text_secondary,
                    );
                });
                for (ck, lbl) in [
                    (SortCol::Title, tr(lang, "Judul")),
                    (SortCol::Authors, tr(lang, "Penulis")),
                    (SortCol::Year, tr(lang, "Tahun")),
                    (SortCol::Journal, tr(lang, "Jurnal")),
                ] {
                    let active = sort_col_now == ck;
                    let fg = if active {
                        pal.accent
                    } else {
                        pal.text_secondary
                    };
                    header.col(|ui| {
                        let cw = ui.available_width().max(24.0);
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(cw, 24.0), Sense::click());
                        // Posisi x galley judul di r.left() — sama dengan awal teks Label isi kolom.
                        // Tidak ada widget lain di baris ini, jadi cursor & lebar galley judul utuh.
                        let font = FontId::proportional(11.5);
                        let title_w = ui
                            .painter()
                            .layout_no_wrap(lbl.to_string(), font.clone(), fg)
                            .size()
                            .x;
                        ui.painter().text(
                            Pos2::new(r.left(), r.center().y),
                            Align2::LEFT_CENTER,
                            lbl,
                            font,
                            fg,
                        );
                        if active {
                            // Penanda urut digambar murni lewat painter di samping judul (tidak menggeser teks).
                            let mx = (r.left() + title_w + 11.0).min(r.right() - 5.0);
                            let mr = Rect::from_center_size(
                                Pos2::new(mx.max(r.left() + 2.0), r.center().y),
                                Vec2::new(8.0, 9.0),
                            );
                            paint_sort_marker(ui.painter(), mr, sort_asc_now, pal.accent);
                        }
                        if ck != SortCol::Journal {
                            ui.painter().line_segment(
                                [
                                    Pos2::new(r.right(), r.top() + 5.0),
                                    Pos2::new(r.right(), r.bottom() - 5.0),
                                ],
                                egui::Stroke::new(1.0, pal.border.gamma_multiply(0.7)),
                            );
                        }
                        if resp.clicked() {
                            sort_clicks.push(ck);
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(row_h, rows_data.len(), |mut row| {
                    let idx = row.index();
                    let Some(rd) = rows_data.get(idx) else {
                        return;
                    };
                    let is_checked = self.checked_ids.contains(&rd.id);
                    let is_primary = self.selected_id.as_deref() == Some(rd.id.as_str());
                    row.set_selected(is_checked || is_primary);

                    row.col(|ui| {
                        if is_primary {
                            let cell_r = ui.max_rect();
                            ui.painter().rect_filled(
                                Rect::from_min_max(
                                    Pos2::new(cell_r.left() - 6.0, cell_r.top()),
                                    Pos2::new(cell_r.left() - 3.0, cell_r.bottom()),
                                ),
                                0.0,
                                pal.accent,
                            );
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            paint_status_dot(ui, rd.status_color, 3.5);
                            ui.add(
                                Label::new(
                                    RichText::new(tr(lang, rd.status_label))
                                        .size(11.5)
                                        .color(pal.text_main),
                                )
                                .truncate()
                                .selectable(false),
                            );
                        });
                    });
                    row.col(|ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if rd.retracted {
                                egui::Frame::NONE
                                    .fill(mix_color(pal.bg_main, pal.unresolved, 0.13))
                                    .stroke(egui::Stroke::new(1.0, pal.unresolved))
                                    .corner_radius(4_u8)
                                    .inner_margin(egui::Margin::symmetric(4, 0))
                                    .show(ui, |ui| {
                                        ui.add(
                                            Label::new(
                                                RichText::new("Retraksi")
                                                    .size(10.0)
                                                    .strong()
                                                    .color(pal.unresolved),
                                            )
                                            .selectable(false),
                                        );
                                    });
                            }
                            ui.add(
                                Label::new(
                                    RichText::new(&rd.title).size(12.5).color(pal.text_main),
                                )
                                .truncate()
                                .selectable(false),
                            );
                        });
                    });
                    row.col(|ui| {
                        ui.add(
                            Label::new(RichText::new(&rd.authors).size(12.0).color(pal.text_main))
                                .truncate()
                                .selectable(false),
                        );
                    });
                    row.col(|ui| {
                        ui.add(
                            Label::new(RichText::new(&rd.year).size(12.0).color(pal.text_main))
                                .truncate()
                                .selectable(false),
                        );
                    });
                    row.col(|ui| {
                        ui.add(
                            Label::new(
                                RichText::new(&rd.venue)
                                    .size(12.0)
                                    .color(pal.text_secondary),
                            )
                            .truncate()
                            .selectable(false),
                        );
                    });

                    let resp = row.response().on_hover_text(&rd.tooltip);

                    let drag_ids: Vec<String> = if is_checked && self.checked_ids.len() > 1 {
                        let mut in_order: Vec<String> = Vec::new();
                        for vid in &visible_ids_now {
                            if self.checked_ids.contains(vid) {
                                in_order.push(vid.clone());
                            }
                        }
                        in_order
                    } else {
                        vec![rd.id.clone()]
                    };
                    resp.dnd_set_drag_payload(DragRefsPayload(drag_ids.clone()));

                    let target_ids: Vec<String> = if is_checked {
                        drag_ids.clone()
                    } else {
                        vec![rd.id.clone()]
                    };

                    // Menu konteks baris lengkap
                    resp.clone().context_menu(|ui| {
                        ui.set_min_width(270.0);
                        let label_top: String = rd.title.chars().take(44).collect();
                        ui.label(
                            RichText::new(label_top)
                                .size(11.0)
                                .strong()
                                .color(pal.text_secondary),
                        );
                        if target_ids.len() > 1 {
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    target_ids.len(),
                                    tr(lang, "referensi dipilih")
                                ))
                                .size(10.5)
                                .color(pal.text_secondary),
                            );
                        }
                        ui.separator();
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::Word),
                            tr(lang, "Sisipkan ke Microsoft Word"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::WordInsert(target_ids.clone()));
                        }
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::Quote),
                            tr(lang, "Salin Sitasi ke Clipboard"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::CopyCitation(target_ids.clone()));
                        }
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::Copy),
                            tr(lang, "Salin DOI"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::CopyDoi(target_ids.clone()));
                        }
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::OpenExternal),
                            tr(lang, "Buka DOI / URL di Browser"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::OpenBrowser(target_ids.clone()));
                        }
                        ui.separator();
                        let can_open_pdf = target_ids.len() == 1 && rd.has_pdf;
                        let pdf_tip = if can_open_pdf {
                            ""
                        } else if !rd.has_pdf {
                            tr(lang, "Referensi ini belum memiliki lampiran PDF.")
                        } else {
                            tr(lang, "Pilih satu referensi saja untuk membuka PDF.")
                        };
                        if menu_item_tip(
                            ui,
                            pal,
                            Some(IconKind::FilePdf),
                            tr(lang, "Buka PDF"),
                            "",
                            can_open_pdf,
                            pdf_tip,
                        ) {
                            cmds.push(RowCmd::OpenPdf(rd.id.clone()));
                        }
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::Pen),
                            tr(lang, "Edit Metadata (Panel Kanan)"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::EditOne(rd.id.clone()));
                        }
                        if menu_item(
                            ui,
                            pal,
                            Some(IconKind::ShieldAlert),
                            tr(lang, "Verifikasi Metadata Online…"),
                            "",
                            true,
                        ) {
                            cmds.push(RowCmd::Verify(target_ids.clone()));
                        }
                        ui.separator();
                        ui.menu_button(tr(lang, "Masukkan ke Koleksi"), |ui| {
                            ui.set_min_width(220.0);
                            if cols_for_menu.is_empty() {
                                ui.label(tr(lang, "Belum ada koleksi."));
                            }
                            for col in &cols_for_menu {
                                if menu_item(ui, pal, Some(IconKind::Folder), &col.name, "", true) {
                                    cmds.push(RowCmd::AddToCol(col.id.clone(), target_ids.clone()));
                                }
                            }
                        });
                        if let Some(acid) = &active_col_id {
                            if menu_item(
                                ui,
                                pal,
                                Some(IconKind::FolderOpen),
                                tr(lang, "Keluarkan dari Koleksi Ini"),
                                "",
                                true,
                            ) {
                                cmds.push(RowCmd::RemoveFromCol(acid.clone(), target_ids.clone()));
                            }
                        }
                        ui.separator();
                        if is_trash_nav {
                            if menu_item(
                                ui,
                                pal,
                                Some(IconKind::Undo),
                                tr(lang, "Pulihkan dari Sampah"),
                                "",
                                true,
                            ) {
                                cmds.push(RowCmd::RestoreTrash(target_ids.clone()));
                            }
                            if menu_item(
                                ui,
                                pal,
                                Some(IconKind::Trash),
                                tr(lang, "Hapus Permanen…"),
                                "",
                                true,
                            ) {
                                cmds.push(RowCmd::PermDelete(target_ids.clone()));
                            }
                        } else {
                            if menu_item(
                                ui,
                                pal,
                                Some(IconKind::Trash),
                                tr(lang, "Pindahkan ke Sampah"),
                                "",
                                true,
                            ) {
                                cmds.push(RowCmd::MoveTrash(target_ids.clone()));
                            }
                        }
                    });

                    let modifiers = ctx_for_rows.input(|i| i.modifiers);
                    if resp.clicked() {
                        clicked.push((idx, modifiers.ctrl || modifiers.command, modifiers.shift));
                    }
                    if resp.double_clicked() {
                        double_clicked.push(idx);
                    }
                });
            });

        ui.visuals_mut().selection.bg_fill = prev_bg;
        ui.visuals_mut().selection.stroke.color = prev_stroke;

        if !sort_clicks.is_empty() {
            for ck in sort_clicks {
                if self.sort_col == ck {
                    self.sort_asc = !self.sort_asc;
                } else {
                    self.sort_col = ck;
                    self.sort_asc = true;
                }
            }
            self.filter_dirty = true;
        }
        if self.filter_dirty {
            self.recompute_visible();
        }

        self.apply_row_interactions(
            ui.ctx(),
            &rows_data,
            &visible_ids_now,
            clicked,
            double_clicked,
            cmds,
        );
    }
}
