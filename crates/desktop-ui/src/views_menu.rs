//! Menu bar atas dengan `tr(lang, ...)` (submenu rapi & tooltip alasan pada item nonaktif),
//! title bar kustom jendela undecorated (drag native, klik ganda maximize, Min/Max/Close) + resize 8 arah,
//! toolbar utama yang tidak meluber (menu "Lainnya" untuk aksi sekunder), dan status bar bawah.

use egui::{Key, KeyboardShortcut, Modifiers, RichText, Sense, Vec2};
use sitasirs_core_model::{ReadingStatus, Theme};
use sitasirs_formats::ReferenceFormat;

use crate::app::SitasiRsApp;
use crate::i18n::tr;
use crate::icons::{IconKind, paint_icon};
use crate::state::{NavSelection, RightTab, ToolsTab};
use crate::theme::palette_for;
use crate::widgets::{
    ellipsize_text, label_tool_button, menu_item, menu_item_tip, toolbar_divider,
};

pub(crate) const EXPORT_FORMATS: [ReferenceFormat; 6] = [
    ReferenceFormat::Bibtex,
    ReferenceFormat::Ris,
    ReferenceFormat::EndNoteTagged,
    ReferenceFormat::Nbib,
    ReferenceFormat::CslJson,
    ReferenceFormat::HayagrivaYaml,
];

impl SitasiRsApp {
    pub(crate) fn any_modal_open(&self) -> bool {
        self.manual_add_open
            || self.quick_add_dialog_open
            || self.picker_open
            || self.verify.open
            || self.merger_open
            || self.tools.open
            || self.settings_open
            || self.pdf_reader.open
            || self.new_collection_dialog_open
            || self.smart_folder_dialog_open
            || self.rename_collection_open
            || self.delete_collection_confirm.is_some()
            || self.empty_trash_confirm_open
            || self.about_open
            || self.shortcuts_open
            || self.palette_open
            || !self.confirm_perm_delete_ids.is_empty()
    }

    /// Title bar kustom setinggi `TITLE_BAR_HEIGHT` (38 px) untuk jendela `.with_decorations(false)`.
    /// Area di luar tombol Menu, pemilih CSL, dan 3 kontrol jendela dapat digeser (drag native OS)
    /// serta diklik ganda untuk maximize/restore.
    pub(crate) fn ui_title_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let is_max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
        let rect = ui.max_rect();
        let btn_w = 46.0;
        let total_btn_w = btn_w * 3.0;
        let cy = rect.center().y;
        let menu_zone_w = 96.0;

        // Tombol "Menu" terpadu di sisi kiri titlebar (menggantikan menu bar klasik 7 kolom).
        // Memakai ikon vektor `IconKind::Menu` agar tajam di semua DPI tanpa risiko glyph hilang.
        let menu_rect = egui::Rect::from_min_max(
            egui::Pos2::new(rect.left() + 8.0, rect.top() + 6.0),
            egui::Pos2::new(rect.left() + menu_zone_w - 6.0, rect.bottom() - 6.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(menu_rect), |ui| {
            ui.horizontal_centered(|ui| {
                ui.visuals_mut().widgets.inactive.weak_bg_fill =
                    crate::widgets::mix_color(pal.bg_sidebar, pal.text_main, 0.06);
                ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, pal.border);
                ui.visuals_mut().widgets.hovered.weak_bg_fill = pal.row_hover;
                ui.visuals_mut().widgets.hovered.bg_stroke =
                    egui::Stroke::new(1.0, crate::widgets::mix_color(pal.border, pal.accent, 0.45));
                ui.visuals_mut().widgets.open.weak_bg_fill = pal.row_hover;
                ui.visuals_mut().widgets.open.bg_stroke = egui::Stroke::new(1.0, pal.accent);
                ui.spacing_mut().button_padding = egui::vec2(18.0, 2.0);
                let btn_resp = ui.menu_button(
                    RichText::new(format!("  {}", tr(lang, "Menu")))
                        .size(12.0)
                        .color(pal.text_main),
                    |ui| {
                        ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);
                        ui.set_min_width(180.0);
                        ui.menu_button(tr(lang, "Berkas"), |ui| self.menu_file(ui, &pal));
                        ui.menu_button(tr(lang, "Edit"), |ui| self.menu_edit(ui, &pal));
                        ui.menu_button(tr(lang, "Tampilan"), |ui| self.menu_view(ui, &pal));
                        ui.menu_button(tr(lang, "Koleksi"), |ui| self.menu_collection(ui, &pal));
                        ui.menu_button(tr(lang, "Word"), |ui| self.menu_word(ui, &pal));
                        ui.menu_button(tr(lang, "Alat"), |ui| self.menu_tools(ui, &pal));
                        ui.menu_button(tr(lang, "Bantuan"), |ui| self.menu_help(ui, &pal));
                    },
                );
                let r = btn_resp.response.rect;
                paint_icon(
                    ui.painter(),
                    egui::Rect::from_center_size(
                        egui::Pos2::new(r.left() + 14.0, r.center().y),
                        Vec2::new(13.5, 13.5),
                    ),
                    IconKind::Menu,
                    pal.text_main,
                );
            });
        });

        let style_zone_w = if rect.width() > 640.0 { 160.0 } else { 0.0 };
        let drag_right =
            (rect.right() - total_btn_w - style_zone_w).max(rect.left() + menu_zone_w + 50.0);
        let drag_rect = egui::Rect::from_min_max(
            egui::Pos2::new(rect.left() + menu_zone_w, rect.top()),
            egui::Pos2::new(drag_right, rect.bottom()),
        );
        let drag_resp = ui.interact(
            drag_rect,
            egui::Id::unique("sitasi_titlebar_drag_zone"),
            Sense::click_and_drag(),
        );
        if drag_resp.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag_resp.double_clicked() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
        }

        // Garis pemisah tipis antara tombol Menu dan judul jendela.
        ui.painter().line_segment(
            [
                egui::Pos2::new(drag_rect.left(), rect.top() + 9.0),
                egui::Pos2::new(drag_rect.left(), rect.bottom() - 9.0),
            ],
            egui::Stroke::new(1.0, pal.border),
        );

        let busy = self.worker.pending > 0 || self.sync_in_flight || self.pdf_analyze_in_flight;
        let status_reserve = if drag_rect.width() > 360.0 {
            116.0
        } else {
            16.0
        };
        let title_str = format!("SitasiRS  ·  {}", tr(lang, &self.current_nav_title()));
        let tfont = egui::FontId::proportional(12.5);
        let shown_title = ellipsize_text(
            ui.painter(),
            &title_str,
            &tfont,
            (drag_rect.width() - status_reserve - 20.0).max(40.0),
        );
        ui.painter().text(
            egui::Pos2::new(drag_rect.left() + 14.0, cy),
            egui::Align2::LEFT_CENTER,
            shown_title,
            tfont,
            pal.text_main,
        );

        if drag_rect.width() > 360.0 {
            let st_txt = if self.sync_in_flight {
                tr(lang, "Menyinkronkan...")
            } else if busy {
                tr(lang, "Memproses...")
            } else if self.is_portable {
                tr(lang, "Mode Portabel")
            } else {
                ""
            };
            if !st_txt.is_empty() {
                ui.painter().text(
                    egui::Pos2::new(drag_rect.right() - 12.0, cy),
                    egui::Align2::RIGHT_CENTER,
                    st_txt,
                    egui::FontId::proportional(11.0),
                    pal.text_secondary,
                );
            }
        }

        // Pemilih gaya CSL interaktif (klik untuk langsung mengganti gaya sitasi aktif).
        if style_zone_w > 0.0 {
            let style_rect = egui::Rect::from_min_max(
                egui::Pos2::new(drag_rect.right(), rect.top() + 6.0),
                egui::Pos2::new(rect.right() - total_btn_w - 8.0, rect.bottom() - 6.0),
            );
            let styles = self.available_styles.clone();
            let style_chip = format!("CSL: {}", short_style_label(&self.cfg.csl_style_id));
            ui.scope_builder(egui::UiBuilder::new().max_rect(style_rect), |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.visuals_mut().widgets.inactive.weak_bg_fill =
                        crate::widgets::mix_color(pal.bg_sidebar, pal.accent, 0.09);
                    ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(
                        1.0,
                        crate::widgets::mix_color(pal.border, pal.accent, 0.3),
                    );
                    ui.visuals_mut().widgets.hovered.weak_bg_fill =
                        crate::widgets::mix_color(pal.bg_sidebar, pal.accent, 0.16);
                    ui.visuals_mut().widgets.open.weak_bg_fill =
                        crate::widgets::mix_color(pal.bg_sidebar, pal.accent, 0.18);
                    ui.spacing_mut().button_padding = egui::vec2(8.0, 2.0);
                    ui.menu_button(
                        RichText::new(style_chip).size(11.0).color(pal.accent),
                        |ui| {
                            ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);
                            ui.set_min_width(250.0);
                            for (id, label) in &styles {
                                let active = self.cfg.csl_style_id == *id;
                                if menu_item(
                                    ui,
                                    &pal,
                                    if active { Some(IconKind::Check) } else { None },
                                    label,
                                    "",
                                    true,
                                ) {
                                    self.set_csl_style_id(id);
                                }
                            }
                            ui.separator();
                            let custom_dir = self.layout.csl_styles_dir().display().to_string();
                            if menu_item_tip(
                                ui,
                                &pal,
                                Some(IconKind::FolderOpen),
                                tr(lang, "Buka Folder Gaya Sitasi…"),
                                "",
                                true,
                                &custom_dir,
                            ) {
                                self.open_folder_in_file_manager(&self.layout.csl_styles_dir());
                            }
                        },
                    );
                });
            });
        }

        for idx in 0_usize..3 {
            let x0 = rect.right() - (3 - idx) as f32 * btn_w;
            let r_btn = egui::Rect::from_min_max(
                egui::Pos2::new(x0, rect.top()),
                egui::Pos2::new(x0 + btn_w, rect.bottom()),
            );
            let resp = ui.interact(
                r_btn,
                egui::Id::unique(("sitasi_titlebar_btn", idx)),
                Sense::click(),
            );
            let hov = resp.hovered();
            if hov {
                let fill = if idx == 2 {
                    pal.unresolved
                } else {
                    pal.row_hover
                };
                ui.painter().rect_filled(r_btn, 0.0, fill);
            }
            let icon_c = if idx == 2 && hov {
                crate::widgets::contrast_text_on(pal.unresolved)
            } else {
                pal.text_main
            };
            let cx = r_btn.center().x;
            let stroke = egui::Stroke::new(1.25, icon_c);
            if idx == 0 {
                // Minimize: garis horizontal
                ui.painter().line_segment(
                    [egui::Pos2::new(cx - 5.0, cy), egui::Pos2::new(cx + 5.0, cy)],
                    stroke,
                );
                resp.clone().on_hover_text(tr(lang, "Minimalkan"));
            } else if idx == 1 {
                // Maximize / Restore: kotak vektor sederhana
                let sq =
                    egui::Rect::from_center_size(egui::Pos2::new(cx, cy), Vec2::new(10.0, 10.0));
                ui.painter()
                    .rect_stroke(sq, 1_u8, stroke, egui::StrokeKind::Inside);
                let tip = if is_max {
                    tr(lang, "Pulihkan ukuran jendela")
                } else {
                    tr(lang, "Maksimalkan")
                };
                resp.clone().on_hover_text(tip);
            } else {
                // Close: silang X
                ui.painter().line_segment(
                    [
                        egui::Pos2::new(cx - 4.5, cy - 4.5),
                        egui::Pos2::new(cx + 4.5, cy + 4.5),
                    ],
                    stroke,
                );
                ui.painter().line_segment(
                    [
                        egui::Pos2::new(cx - 4.5, cy + 4.5),
                        egui::Pos2::new(cx + 4.5, cy - 4.5),
                    ],
                    stroke,
                );
                let close_tip = if self.cfg.minimize_to_tray {
                    tr(
                        lang,
                        "Sembunyikan ke baki sistem (keluar lewat File → Keluar atau Ctrl+Q)",
                    )
                } else {
                    tr(lang, "Keluar dari aplikasi")
                };
                resp.clone().on_hover_text(close_tip);
            }

            // Tombol kendali jendela juga wajib punya cincin fokus + label pembaca layar
            // (audit U-P1-06).
            let label_btn = match idx {
                0 => tr(lang, "Minimalkan"),
                1 => {
                    if is_max {
                        tr(lang, "Pulihkan ukuran jendela")
                    } else {
                        tr(lang, "Maksimalkan")
                    }
                }
                _ => tr(lang, "Keluar dari aplikasi"),
            };
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label_btn));
            crate::widgets::paint_focus_ring(ui, &pal, &resp);

            if resp.clicked() {
                match idx {
                    0 => ui
                        .ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                    1 => ui
                        .ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max)),
                    _ => {
                        if self.cfg.minimize_to_tray && !self.force_quit {
                            self.hide_to_tray(ui.ctx());
                        } else {
                            self.request_quit(ui.ctx());
                        }
                    }
                }
            }
        }
        let _ = drag_resp;
    }

    /// Handle interaksi di tepi & sudut jendela untuk `ViewportCommand::BeginResize` (8 arah).
    /// Tidak aktif saat jendela sedang maximized.
    pub(crate) fn show_window_resize_handles(&self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
            return;
        }
        use egui::ResizeDirection as RD;
        let s = ctx.viewport_rect();
        let e = 5.0_f32;
        let c = 14.0_f32;
        let items: [(RD, egui::Rect, egui::CursorIcon); 8] = [
            (
                RD::North,
                egui::Rect::from_min_max(
                    egui::Pos2::new(s.left() + c, s.top()),
                    egui::Pos2::new(s.right() - c, s.top() + e),
                ),
                egui::CursorIcon::ResizeNorth,
            ),
            (
                RD::South,
                egui::Rect::from_min_max(
                    egui::Pos2::new(s.left() + c, s.bottom() - e),
                    egui::Pos2::new(s.right() - c, s.bottom()),
                ),
                egui::CursorIcon::ResizeSouth,
            ),
            (
                RD::West,
                egui::Rect::from_min_max(
                    egui::Pos2::new(s.left(), s.top() + c),
                    egui::Pos2::new(s.left() + e, s.bottom() - c),
                ),
                egui::CursorIcon::ResizeWest,
            ),
            (
                RD::East,
                egui::Rect::from_min_max(
                    egui::Pos2::new(s.right() - e, s.top() + c),
                    egui::Pos2::new(s.right(), s.bottom() - c),
                ),
                egui::CursorIcon::ResizeEast,
            ),
            (
                RD::NorthWest,
                egui::Rect::from_min_max(s.left_top(), egui::Pos2::new(s.left() + c, s.top() + c)),
                egui::CursorIcon::ResizeNorthWest,
            ),
            (
                RD::SouthEast,
                egui::Rect::from_min_max(
                    egui::Pos2::new(s.right() - c, s.bottom() - c),
                    s.right_bottom(),
                ),
                egui::CursorIcon::ResizeSouthEast,
            ),
            (
                RD::NorthEast,
                egui::Rect::from_min_max(
                    egui::Pos2::new(s.right() - c, s.top()),
                    egui::Pos2::new(s.right(), s.top() + c),
                ),
                egui::CursorIcon::ResizeNorthEast,
            ),
            (
                RD::SouthWest,
                egui::Rect::from_min_max(
                    egui::Pos2::new(s.left(), s.bottom() - c),
                    egui::Pos2::new(s.left() + c, s.bottom()),
                ),
                egui::CursorIcon::ResizeSouthWest,
            ),
        ];
        for (dir, r, cursor) in items {
            let (want_hover, start_resize) = ctx.input(|i| {
                let hover = i
                    .pointer
                    .hover_pos()
                    .is_some_and(|p| r.contains(p) && !i.pointer.primary_down());
                let pressed = i.pointer.button_pressed(egui::PointerButton::Primary)
                    && i.pointer.press_origin().is_some_and(|o| r.contains(o));
                (hover, pressed)
            });
            if want_hover {
                ctx.set_cursor_icon(cursor);
            }
            if start_resize {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
            }
        }
    }

    fn menu_file(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let lang = self.cfg.language;
        if menu_item(
            ui,
            pal,
            Some(IconKind::Globe),
            tr(lang, "Tambah via DOI / PMID / Judul…"),
            "Ctrl+N",
            true,
        ) {
            self.open_quick_add_modal(None);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Plus),
            tr(lang, "Tambah Item Manual…"),
            "Ctrl+Shift+M",
            true,
        ) {
            self.open_manual_add_window();
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::FilePdf),
            tr(lang, "Impor PDF…"),
            "",
            true,
        ) {
            self.open_import_pdf_picker();
        }
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::FilePdf),
            tr(lang, "Tangkap PDF Terbaru dari Downloads"),
            "",
            true,
            tr(
                lang,
                "Cari berkas .pdf terbaru di folder Downloads lalu antrekan untuk diimpor & diekstrak.",
            ),
        ) {
            self.capture_latest_pdf_from_downloads();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Import),
            tr(lang, "Impor Referensi (BibTeX, RIS, dll.)…"),
            "",
            true,
        ) {
            self.open_import_reference_picker();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Database),
            tr(lang, "Impor dari Zotero / Mendeley (.sqlite)…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::ImportMigrate);
        }
        ui.separator();

        let ids = self.action_ids();
        let has_sel = !ids.is_empty();
        ui.menu_button(tr(lang, "Ekspor Referensi Terpilih"), |ui| {
            ui.set_min_width(220.0);
            for fmt in EXPORT_FORMATS {
                if menu_item_tip(
                    ui,
                    pal,
                    Some(IconKind::Export),
                    fmt.label(),
                    fmt.extension(),
                    has_sel,
                    tr(
                        lang,
                        "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
                    ),
                ) {
                    self.export_ids_to_file(&ids, fmt);
                }
            }
        });
        ui.menu_button(tr(lang, "Ekspor Hasil Tampilan Saat Ini"), |ui| {
            ui.set_min_width(220.0);
            for fmt in EXPORT_FORMATS {
                if menu_item(
                    ui,
                    pal,
                    Some(IconKind::Export),
                    fmt.label(),
                    fmt.extension(),
                    true,
                ) {
                    self.export_filtered_to_file(fmt);
                }
            }
        });
        ui.menu_button(tr(lang, "Ekspor Seluruh Pustaka"), |ui| {
            ui.set_min_width(220.0);
            for fmt in EXPORT_FORMATS {
                if menu_item(
                    ui,
                    pal,
                    Some(IconKind::Export),
                    fmt.label(),
                    fmt.extension(),
                    true,
                ) {
                    self.export_all_library_to_file(fmt);
                }
            }
        });
        if menu_item(
            ui,
            pal,
            Some(IconKind::Export),
            tr(lang, "Ekspor & Sinkronisasi BibTeX / YAML…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::ExportLibrary);
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Database),
            tr(lang, "Cadangkan Pustaka (JSON)…"),
            "",
            true,
        ) {
            self.export_backup_json();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Refresh),
            tr(lang, "Pulihkan Cadangan (Gabungkan)…"),
            "",
            true,
        ) {
            self.restore_backup_from_picker();
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Settings),
            tr(lang, "Pengaturan…"),
            "Ctrl+,",
            true,
        ) {
            self.open_settings_modal();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Close),
            tr(lang, "Keluar"),
            "Ctrl+Q",
            true,
        ) {
            self.request_quit(ui.ctx());
        }
    }

    fn menu_edit(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let lang = self.cfg.language;
        let can_undo = self.db.can_undo();
        let can_redo = self.db.can_redo();
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Undo),
            tr(lang, "Urungkan (Undo)"),
            "Ctrl+Z",
            can_undo,
            tr(
                lang,
                "Tidak ada perubahan yang dapat diurungkan (Undo) saat ini.",
            ),
        ) {
            self.undo_action();
        }
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Redo),
            tr(lang, "Ulangi (Redo)"),
            "Ctrl+Y",
            can_redo,
            tr(
                lang,
                "Tidak ada perubahan yang dapat diulangi (Redo) saat ini.",
            ),
        ) {
            self.redo_action();
        }
        ui.separator();
        let ids = self.action_ids();
        let has_sel = !ids.is_empty();
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Quote),
            tr(lang, "Salin Sitasi ke Clipboard"),
            "Ctrl+Shift+C",
            has_sel,
            tr(
                lang,
                "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
            ),
        ) {
            self.copy_citation_to_clipboard(ui.ctx());
        }
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Copy),
            tr(lang, "Salin DOI ke Clipboard"),
            "",
            has_sel,
            tr(
                lang,
                "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
            ),
        ) {
            self.copy_doi_list_to_clipboard(ui.ctx());
        }
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::OpenExternal),
            tr(lang, "Buka DOI / URL di Browser"),
            "",
            has_sel,
            tr(
                lang,
                "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
            ),
        ) {
            self.open_selected_doi_in_browser(ui.ctx());
        }
        ui.separator();
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Pen),
            tr(lang, "Edit Metadata (Detail & Edit)"),
            "Enter",
            self.selected_ref.is_some(),
            tr(lang, "Pilih referensi terlebih dahulu pada tabel tengah."),
        ) {
            self.show_right_panel = true;
            self.right_tab = RightTab::Details;
        }
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::ShieldAlert),
            tr(lang, "Verifikasi Metadata Online…"),
            "",
            has_sel,
            tr(
                lang,
                "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
            ),
        ) {
            self.open_verify_for_ids(&ids);
        }
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Check),
            tr(lang, "Terima Semua Hijau (DOI Lengkap)"),
            "",
            true,
            tr(
                lang,
                "Tandai semua referensi Perlu Tinjau yang memiliki DOI & judul lengkap sebagai Terverifikasi.",
            ),
        ) {
            self.accept_all_green_references();
        }
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Refresh),
            tr(lang, "Lookup Metadata Massal (Maks. 10)"),
            "",
            true,
            tr(
                lang,
                "Antrekan pencarian metadata online untuk referensi terpilih atau Perlu Tinjau (maksimal 10 per klik).",
            ),
        ) {
            self.batch_lookup_selected_or_needs_review();
        }
        ui.separator();

        ui.menu_button(tr(lang, "Status Baca"), |ui| {
            ui.set_min_width(210.0);
            for (rs, icon) in [
                (ReadingStatus::Unread, IconKind::Inbox),
                (ReadingStatus::Reading, IconKind::Book),
                (ReadingStatus::Read, IconKind::CheckList),
                (ReadingStatus::KeyPaper, IconKind::Star),
                (ReadingStatus::ToCite, IconKind::Note),
            ] {
                let label = crate::state::reading_status_label(rs);
                if menu_item_tip(
                    ui,
                    pal,
                    Some(icon),
                    label,
                    "",
                    has_sel,
                    tr(
                        lang,
                        "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
                    ),
                ) {
                    self.set_items_reading_status(&ids, rs);
                }
            }
        });

        ui.menu_button(tr(lang, "Tandai Status Retraksi"), |ui| {
            ui.set_min_width(250.0);
            let retract_opts: [(sitasirs_core_model::RetractionStatus, &str); 4] = [
                (
                    sitasirs_core_model::RetractionStatus::Retracted,
                    "Retraksi (Retracted)",
                ),
                (
                    sitasirs_core_model::RetractionStatus::ExpressionOfConcern,
                    "Pernyataan Kekhawatiran",
                ),
                (
                    sitasirs_core_model::RetractionStatus::Corrected,
                    "Koreksi (Corrected)",
                ),
                (
                    sitasirs_core_model::RetractionStatus::None,
                    "Normal (Bersihkan tanda retraksi)",
                ),
            ];
            for (st, lbl) in retract_opts {
                if menu_item_tip(
                    ui,
                    pal,
                    Some(IconKind::ShieldAlert),
                    lbl,
                    "",
                    has_sel,
                    tr(
                        lang,
                        "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
                    ),
                ) {
                    self.set_items_retraction_status(&ids, st, "Ditandai manual oleh pengguna");
                }
            }
        });

        ui.menu_button(tr(lang, "Tambahkan ke Koleksi"), |ui| {
            ui.set_min_width(220.0);
            if self.collections.is_empty() {
                ui.label(
                    RichText::new(tr(lang, "Belum ada koleksi. Buat di sidebar kiri.")).size(12.0),
                );
            }
            for col in self.collections.clone() {
                if menu_item_tip(
                    ui,
                    pal,
                    Some(IconKind::Folder),
                    &col.name,
                    "",
                    has_sel,
                    tr(
                        lang,
                        "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
                    ),
                ) {
                    self.add_ids_to_collection(&ids, &col.id);
                }
            }
            ui.separator();
            if menu_item(
                ui,
                pal,
                Some(IconKind::FolderPlus),
                tr(lang, "Koleksi Baru…"),
                "",
                true,
            ) {
                self.open_new_collection_dialog(None);
            }
        });

        ui.separator();
        if matches!(self.nav, NavSelection::Trash) {
            if menu_item_tip(
                ui,
                pal,
                Some(IconKind::Undo),
                tr(lang, "Pulihkan dari Sampah"),
                "",
                has_sel,
                tr(
                    lang,
                    "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
                ),
            ) {
                self.restore_ids_from_trash(&ids);
            }
            if menu_item_tip(
                ui,
                pal,
                Some(IconKind::Trash),
                tr(lang, "Hapus Permanen Item Terpilih…"),
                "Delete",
                has_sel,
                tr(
                    lang,
                    "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
                ),
            ) {
                self.confirm_perm_delete_ids = ids.clone();
            }
        } else if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Trash),
            tr(lang, "Pindahkan ke Sampah"),
            "Delete",
            has_sel,
            tr(
                lang,
                "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
            ),
        ) {
            self.move_ids_to_trash(&ids);
        }
    }

    fn menu_view(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let lang = self.cfg.language;
        if menu_item(
            ui,
            pal,
            Some(IconKind::PanelLeft),
            tr(
                lang,
                if self.show_left_panel {
                    "Sembunyikan Panel Kiri"
                } else {
                    "Tampilkan Panel Kiri"
                },
            ),
            "",
            true,
        ) {
            self.show_left_panel = !self.show_left_panel;
            self.cfg.show_left_panel = self.show_left_panel;
            self.persist_cfg();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::PanelRight),
            tr(
                lang,
                if self.show_right_panel {
                    "Sembunyikan Panel Kanan"
                } else {
                    "Tampilkan Panel Kanan"
                },
            ),
            "",
            true,
        ) {
            self.show_right_panel = !self.show_right_panel;
            self.cfg.show_right_panel = self.show_right_panel;
            self.persist_cfg();
        }
        ui.separator();
        ui.menu_button(tr(lang, "Tema Warna"), |ui| {
            ui.set_min_width(200.0);
            for (theme, label, icon) in [
                (Theme::Light, tr(lang, "Terang"), IconKind::Sun),
                (Theme::Dark, tr(lang, "Gelap"), IconKind::Moon),
                (Theme::Sepia, tr(lang, "Kertas Sepia"), IconKind::Contrast),
            ] {
                let active = self.cfg.theme == theme;
                if menu_item(
                    ui,
                    pal,
                    if active {
                        Some(IconKind::Check)
                    } else {
                        Some(icon)
                    },
                    label,
                    "",
                    true,
                ) {
                    self.set_theme(theme);
                }
            }
        });

        let styles = self.available_styles.clone();
        ui.menu_button(tr(lang, "Gaya Sitasi (CSL)"), |ui| {
            ui.set_min_width(260.0);
            for (id, label) in &styles {
                let active = self.cfg.csl_style_id == *id;
                if menu_item(
                    ui,
                    pal,
                    if active { Some(IconKind::Check) } else { None },
                    label,
                    "",
                    true,
                ) {
                    self.set_csl_style_id(id);
                }
            }
            ui.separator();
            let custom_dir = self.layout.csl_styles_dir().display().to_string();
            if menu_item_tip(
                ui,
                pal,
                Some(IconKind::FolderOpen),
                tr(lang, "Buka Folder Gaya Sitasi…"),
                "",
                true,
                &custom_dir,
            ) {
                self.open_folder_in_file_manager(&self.layout.csl_styles_dir());
            }
        });

        ui.separator();
        ui.menu_button(tr(lang, "Pratinjau Kanan"), |ui| {
            ui.set_min_width(210.0);
            for (k, lbl) in [
                (crate::state::PreviewKind::Citation, "Sitasi (in-text)"),
                (crate::state::PreviewKind::Bibliography, "Daftar Pustaka"),
                (crate::state::PreviewKind::BibTeX, "BibTeX"),
                (crate::state::PreviewKind::Ris, "RIS"),
            ] {
                let active = self.preview_kind == k;
                if menu_item(
                    ui,
                    pal,
                    if active { Some(IconKind::Check) } else { None },
                    tr(lang, lbl),
                    "",
                    true,
                ) {
                    self.preview_kind = k;
                    self.preview_cache_key.clear();
                    self.show_right_panel = true;
                    self.right_tab = RightTab::Preview;
                }
            }
        });
        ui.separator();
        let cards_active = self.list_view_mode == crate::state::ListViewMode::Cards;
        if menu_item(
            ui,
            pal,
            if cards_active {
                Some(IconKind::Check)
            } else {
                Some(IconKind::LayoutCards)
            },
            tr(lang, "Tampilan Kartu Editorial"),
            "",
            true,
        ) {
            self.list_view_mode = crate::state::ListViewMode::Cards;
            self.cfg.compact_table_view = false;
            self.persist_cfg();
        }
        if menu_item(
            ui,
            pal,
            if !cards_active {
                Some(IconKind::Check)
            } else {
                Some(IconKind::LayoutTable)
            },
            tr(lang, "Tampilan Tabel Kompak"),
            "",
            true,
        ) {
            self.list_view_mode = crate::state::ListViewMode::Table;
            self.cfg.compact_table_view = true;
            self.persist_cfg();
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            if self.cfg.compact_rows {
                Some(IconKind::Check)
            } else {
                None
            },
            tr(lang, "Tampilan Baris Padat"),
            "",
            true,
        ) {
            self.cfg.compact_rows = !self.cfg.compact_rows;
            self.persist_cfg();
        }
        if menu_item(
            ui,
            pal,
            if self.cfg.doi_as_url {
                Some(IconKind::Check)
            } else {
                None
            },
            tr(lang, "Tampilkan DOI sebagai Tautan URL"),
            "",
            true,
        ) {
            self.cfg.doi_as_url = !self.cfg.doi_as_url;
            self.preview_cache_key.clear();
            self.persist_cfg();
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Refresh),
            tr(lang, "Segarkan Pustaka"),
            "F5",
            true,
        ) {
            self.refresh_library_view();
        }
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Filter),
            tr(lang, "Reset Semua Filter Pencarian"),
            "",
            self.has_active_filters(),
            tr(lang, "Tidak ada filter atau pencarian yang aktif."),
        ) {
            self.reset_filters();
        }
    }

    fn menu_collection(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let lang = self.cfg.language;
        if menu_item(
            ui,
            pal,
            Some(IconKind::FolderPlus),
            tr(lang, "Koleksi Baru…"),
            "",
            true,
        ) {
            self.open_new_collection_dialog(None);
        }
        let active_col = match &self.nav {
            NavSelection::Collection(cid) => Some(cid.clone()),
            _ => None,
        };
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::FolderPlus),
            tr(lang, "Subkoleksi di Koleksi Aktif…"),
            "",
            active_col.is_some(),
            tr(
                lang,
                "Buka salah satu koleksi terlebih dahulu di sidebar kiri (aksi ini untuk koleksi aktif).",
            ),
        ) {
            self.open_new_collection_dialog(active_col.clone());
        }
        ui.separator();

        if menu_item(
            ui,
            pal,
            Some(IconKind::Library),
            tr(lang, "Semua Referensi"),
            "",
            true,
        ) {
            self.navigate_to(NavSelection::All);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Inbox),
            tr(lang, "Belum Dikoleksikan"),
            "",
            true,
        ) {
            self.navigate_to(NavSelection::Unfiled);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Clock),
            tr(lang, "Terakhir Ditambahkan"),
            "",
            true,
        ) {
            self.navigate_to(NavSelection::Recent);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::ShieldAlert),
            tr(lang, "Retraksi & Peringatan"),
            "",
            true,
        ) {
            self.navigate_to(NavSelection::Retractions);
        }
        if menu_item(ui, pal, Some(IconKind::Trash), tr(lang, "Sampah"), "", true) {
            self.navigate_to(NavSelection::Trash);
        }
        ui.separator();

        let ids = self.action_ids();
        if let Some(cid) = active_col {
            let cname = self
                .collections
                .iter()
                .find(|c| c.id == cid)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            if menu_item_tip(
                ui,
                pal,
                Some(IconKind::Inbox),
                tr(lang, "Keluarkan Terpilih dari Koleksi Aktif"),
                "",
                !ids.is_empty(),
                tr(
                    lang,
                    "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
                ),
            ) {
                self.remove_ids_from_collection(&ids, &cid);
            }
            if menu_item(
                ui,
                pal,
                Some(IconKind::Pen),
                &format!("Ganti Nama '{cname}'…"),
                "",
                true,
            ) {
                self.rename_collection_id = Some(cid.clone());
                self.rename_collection_input = cname.clone();
                self.rename_collection_open = true;
            }
            if menu_item(
                ui,
                pal,
                Some(IconKind::Trash),
                &format!("{} '{cname}'…", tr(lang, "Hapus Koleksi")),
                "",
                true,
            ) {
                self.delete_collection_confirm = Some((cid.clone(), cname));
            }
        } else {
            menu_item_tip(
                ui,
                pal,
                Some(IconKind::Inbox),
                tr(lang, "Keluarkan Terpilih dari Koleksi Aktif"),
                "",
                false,
                tr(
                    lang,
                    "Aksi ini belum dapat dijalankan pada konteks tampilan saat ini.",
                ),
            );
            menu_item_tip(
                ui,
                pal,
                Some(IconKind::Pen),
                tr(lang, "Ganti Nama Koleksi…"),
                "",
                false,
                tr(
                    lang,
                    "Aksi ini belum dapat dijalankan pada konteks tampilan saat ini.",
                ),
            );
            menu_item_tip(
                ui,
                pal,
                Some(IconKind::Trash),
                tr(lang, "Hapus Koleksi Aktif…"),
                "",
                false,
                tr(
                    lang,
                    "Aksi ini belum dapat dijalankan pada konteks tampilan saat ini.",
                ),
            );
        }
        ui.separator();
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Trash),
            tr(lang, "Kosongkan Sampah…"),
            "",
            self.trash_count > 0,
            tr(
                lang,
                "Folder Sampah masih kosong — tidak ada item untuk dikosongkan.",
            ),
        ) {
            self.empty_trash_confirm_open = true;
        }
    }

    fn menu_word(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let lang = self.cfg.language;
        if menu_item(
            ui,
            pal,
            Some(IconKind::Quote),
            tr(lang, "Buka Quick Citation Picker"),
            "",
            true,
        ) {
            self.open_quick_picker();
        }
        let ids = self.action_ids();
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::Word),
            tr(lang, "Sisipkan Referensi Terpilih ke Word"),
            "",
            !ids.is_empty(),
            tr(
                lang,
                "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
            ),
        ) {
            self.insert_selected_into_word();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Refresh),
            tr(lang, "Perbarui Sitasi & Daftar Pustaka di Word"),
            "",
            true,
        ) {
            self.refresh_word_bibliography();
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::FileText),
            tr(lang, "Audit Dokumen .docx…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::AuditDocx);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Pen),
            tr(lang, "Clean Copy (Hilangkan Field CSL)…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::CleanCopy);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Book),
            tr(lang, "Traveling Library…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::TravelingLibrary);
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Keyboard),
            tr(lang, "Pintasan Word Saat Ini"),
            "",
            true,
        ) {
            self.shortcuts_open = true;
        }
    }

    fn menu_tools(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let lang = self.cfg.language;
        let ids = self.action_ids();
        if menu_item_tip(
            ui,
            pal,
            Some(IconKind::ShieldAlert),
            tr(lang, "Verifikasi Metadata Terpilih…"),
            "",
            !ids.is_empty(),
            tr(
                lang,
                "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.",
            ),
        ) {
            self.open_verify_for_ids(&ids);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Copy),
            tr(lang, "Pindai & Gabungkan Duplikat…"),
            "",
            true,
        ) {
            self.load_duplicates_into_merger();
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Import),
            tr(lang, "Impor & Migrasi (BibTeX, RIS, Zotero)…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::ImportMigrate);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Export),
            tr(lang, "Ekspor Pustaka & Sinkronisasi…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::ExportLibrary);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::FilePdf),
            tr(lang, "Audit Dokumen .docx…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::AuditDocx);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Pen),
            tr(lang, "Clean Copy…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::CleanCopy);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Book),
            tr(lang, "Traveling Library…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::TravelingLibrary);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::ShieldAlert),
            tr(lang, "Basis Data Retraksi…"),
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::Retractions);
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Settings),
            tr(lang, "Pengaturan…"),
            "Ctrl+,",
            true,
        ) {
            self.open_settings_modal();
        }
    }

    fn menu_help(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let lang = self.cfg.language;
        if menu_item(
            ui,
            pal,
            Some(IconKind::Keyboard),
            tr(lang, "Pintasan Keyboard…"),
            "",
            true,
        ) {
            self.shortcuts_open = true;
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Info),
            tr(lang, "Tentang SitasiRS…"),
            "",
            true,
        ) {
            self.about_open = true;
        }
    }

    pub(crate) fn ui_main_toolbar(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            ui.spacing_mut().button_padding = egui::vec2(8.0, 0.0);
            ui.spacing_mut().interact_size.y = 28.0;
            ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
            ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::NONE;
            ui.visuals_mut().widgets.hovered.bg_fill = pal.row_hover;
            ui.visuals_mut().widgets.open.bg_stroke = egui::Stroke::NONE;
            ui.visuals_mut().widgets.open.bg_fill = pal.row_hover;

            // Kelompok tampilan panel (toggle panel kiri) — dipisah jelas dengan divider vertikal.
            if label_tool_button(
                ui,
                &pal,
                IconKind::PanelLeft,
                tr(lang, "Panel Kiri"),
                true,
                self.show_left_panel,
            )
            .on_hover_text(if self.show_left_panel {
                tr(lang, "Sembunyikan Panel Kiri")
            } else {
                tr(lang, "Tampilkan Panel Kiri")
            })
            .clicked()
            {
                self.show_left_panel = !self.show_left_panel;
            }
            toolbar_divider(ui, &pal);

            // Kelompok utama menambah referensi (Quick Add utama beraksen, sisanya sekunder berlabel jelas).
            if label_tool_button(ui, &pal, IconKind::Globe, tr(lang, "Quick Add"), true, true)
                .on_hover_text(tr(
                    lang,
                    "Tambah referensi dari DOI, PMID, URL DOI, atau judul artikel (Ctrl+N / Ctrl+Shift+A)",
                ))
                .clicked()
            {
                self.open_quick_add_modal(None);
            }
            if label_tool_button(ui, &pal, IconKind::Plus, tr(lang, "Manual"), true, false)
                .on_hover_text(tr(
                    lang,
                    "Tambah referensi secara manual lewat formulir lengkap (Ctrl+Shift+M)",
                ))
                .clicked()
            {
                self.open_manual_add_window();
            }
            if label_tool_button(ui, &pal, IconKind::FilePdf, tr(lang, "Impor PDF"), true, false)
                .on_hover_text(tr(
                    lang,
                    "Impor file PDF dari komputer (bisa banyak sekaligus atau seret langsung ke jendela)",
                ))
                .clicked()
            {
                self.open_import_pdf_picker();
            }
            toolbar_divider(ui, &pal);

            // Kelompok Microsoft Word — tombol berlabel tegas (bukan deretan ikon tanpa keterangan).
            let ids = self.action_ids();
            let has_sel = !ids.is_empty();
            let sel_tip = if has_sel {
                tr(lang, "Sisipkan referensi terpilih ke Microsoft Word")
            } else {
                tr(lang, "Pilih minimal satu referensi pada tabel terlebih dahulu untuk disisipkan ke Word")
            };
            if label_tool_button(
                ui,
                &pal,
                IconKind::Word,
                tr(lang, "Sisipkan ke Word"),
                has_sel,
                true,
            )
            .on_hover_text(sel_tip)
            .clicked()
            {
                self.insert_selected_into_word();
            }
            if label_tool_button(
                ui,
                &pal,
                IconKind::Zap,
                tr(lang, "Kutip Cepat"),
                true,
                false,
            )
            .on_hover_text(tr(
                lang,
                "Buka Quick Citation Picker untuk memilih referensi dan menyalin atau menyisipkan kutipannya ke dokumen",
            ))
            .clicked()
            {
                self.open_quick_picker();
            }
            if label_tool_button(ui, &pal, IconKind::Refresh, tr(lang, "Segarkan"), true, false)
                .on_hover_text(tr(lang, "Muat ulang daftar referensi dan perbarui pustaka (F5)"))
                .clicked()
            {
                self.refresh_library_view();
            }
            toolbar_divider(ui, &pal);

            ui.menu_button(tr(lang, "Lainnya"), |ui| {
                ui.set_min_width(280.0);
                if menu_item(
                    ui,
                    &pal,
                    Some(IconKind::Search),
                    tr(lang, "Cari di Tabel Referensi"),
                    "Ctrl+F",
                    true,
                ) {
                    self.focus_search_requested = true;
                }
                if menu_item(
                    ui,
                    &pal,
                    Some(IconKind::Import),
                    tr(lang, "Impor Referensi (BibTeX, RIS, dll.)…"),
                    "",
                    true,
                ) {
                    self.open_import_reference_picker();
                }
                if menu_item_tip(
                    ui,
                    &pal,
                    Some(IconKind::Copy),
                    tr(lang, "Salin Sitasi ke Clipboard"),
                    "Ctrl+Shift+C",
                    has_sel,
                    if has_sel { "" } else { tr(lang, "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.") },
                ) {
                    self.copy_citation_to_clipboard(ui.ctx());
                }
                if menu_item_tip(
                    ui,
                    &pal,
                    Some(IconKind::Link),
                    tr(lang, "Buka DOI / URL di Browser"),
                    "",
                    has_sel,
                    if has_sel { "" } else { tr(lang, "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.") },
                ) {
                    self.open_selected_doi_in_browser(ui.ctx());
                }
                if menu_item_tip(
                    ui,
                    &pal,
                    Some(IconKind::Export),
                    tr(lang, "Ekspor BibTeX Referensi Terpilih"),
                    "",
                    has_sel,
                    if has_sel { "" } else { tr(lang, "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.") },
                ) {
                    self.export_ids_to_file(&ids, ReferenceFormat::Bibtex);
                }
                if menu_item_tip(
                    ui,
                    &pal,
                    Some(IconKind::ShieldAlert),
                    tr(lang, "Verifikasi Metadata Online…"),
                    "",
                    has_sel,
                    if has_sel { "" } else { tr(lang, "Pilih minimal satu referensi pada tabel tengah terlebih dahulu.") },
                ) {
                    self.open_verify_for_ids(&ids);
                }
                ui.separator();
                if menu_item(
                    ui,
                    &pal,
                    Some(IconKind::Database),
                    tr(lang, "Pindai & Gabungkan Duplikat…"),
                    "",
                    true,
                ) {
                    self.load_duplicates_into_merger();
                }
                if menu_item(
                    ui,
                    &pal,
                    Some(IconKind::FileText),
                    tr(lang, "Audit Dokumen .docx…"),
                    "",
                    true,
                ) {
                    self.open_tools_tab(ToolsTab::AuditDocx);
                }
                if menu_item(
                    ui,
                    &pal,
                    Some(IconKind::PanelRight),
                    if self.show_right_panel {
                        tr(lang, "Sembunyikan Panel Kanan")
                    } else {
                        tr(lang, "Tampilkan Panel Kanan")
                    },
                    "",
                    true,
                ) {
                    self.show_right_panel = !self.show_right_panel;
                }
                if menu_item(
                    ui,
                    &pal,
                    Some(IconKind::Settings),
                    tr(lang, "Pengaturan…"),
                    "",
                    true,
                ) {
                    self.open_settings_modal();
                }
            });

            if has_sel && ui.available_width() > 230.0 {
                ui.label(
                    RichText::new(format!("{} {}", ids.len(), tr(lang, "dipilih")))
                        .size(12.0)
                        .color(pal.accent),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if label_tool_button(
                    ui,
                    &pal,
                    IconKind::PanelRight,
                    tr(lang, "Detail"),
                    true,
                    self.show_right_panel,
                )
                .on_hover_text(if self.show_right_panel {
                    tr(lang, "Sembunyikan Panel Kanan")
                } else {
                    tr(lang, "Tampilkan Panel Kanan")
                })
                .clicked()
                {
                    self.show_right_panel = !self.show_right_panel;
                }
            });
        });
    }

    /// Strip progres kerja panjang di bawah toolbar (audit `U-P1-04`).
    ///
    /// Antrean impor PDF ditampilkan sebagai bilah "n/total" yang dapat dibatalkan; pekerjaan
    /// tak terukur (lookup/verifikasi massal, sinkronisasi Word) memakai indikator putar.
    pub(crate) fn ui_progress_strip(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let total_pdf = self.pdf_import_done
            + self.pdf_import_queue.len()
            + usize::from(self.pdf_analyze_in_flight);
        if total_pdf > 0 {
            let batal = tr(lang, "Batalkan antrean").to_string();
            let diklik = crate::widgets::progress_row(
                ui,
                &pal,
                self.pdf_import_done,
                Some(total_pdf),
                tr(lang, "Impor PDF"),
                Some(&batal),
            );
            if diklik {
                self.pdf_import_queue.clear();
                self.pdf_import_done = 0;
                self.status_message = tr(lang, "Antrean impor PDF dibatalkan.").to_string();
            }
        } else if self.worker.pending > 0 {
            let label = format!(
                "{} ({})",
                tr(lang, "Mencari metadata…"),
                self.worker.pending
            );
            crate::widgets::progress_row(ui, &pal, 0, None, &label, None);
        } else {
            crate::widgets::progress_row(ui, &pal, 0, None, tr(lang, "Sinkronisasi Word…"), None);
        }
    }

    pub(crate) fn ui_status_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let w = ui.available_width().max(60.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::hover());
        let cy = rect.center().y;

        let busy = self.worker.pending > 0 || self.pdf_analyze_in_flight || self.sync_in_flight;
        let dot_color = if busy { pal.needs_review } else { pal.verified };
        ui.painter()
            .circle_filled(egui::Pos2::new(rect.left() + 8.0, cy), 3.5, dot_color);

        let ver_str = concat!("v", env!("CARGO_PKG_VERSION"));
        let right_txt = format!(
            "{} / {} {}  •  {}  •  SitasiRS {}",
            self.visible_refs.len(),
            self.scope_refs.len(),
            tr(lang, "item"),
            tr(lang, &self.current_nav_title()),
            ver_str
        );
        let rfont = egui::FontId::proportional(11.5);
        let rg = ui
            .painter()
            .layout_no_wrap(right_txt, rfont.clone(), pal.text_secondary);
        let right_w = rg.size().x;

        let sfont = egui::FontId::proportional(11.5);
        // Status sibuk juga disampaikan sebagai TEKS, bukan hanya warna titik
        // (WCAG 1.4.1 Use of Color; audit U-P2-13).
        let mut pesan_x = rect.left() + 17.0;
        if busy {
            let bg = ui.painter().layout_no_wrap(
                tr(lang, "Memproses…").to_string(),
                sfont.clone(),
                pal.needs_review,
            );
            let lebar = bg.size().x;
            ui.painter().galley(
                egui::Pos2::new(pesan_x, cy - bg.size().y * 0.5),
                bg,
                pal.needs_review,
            );
            pesan_x += lebar + 8.0;
        }
        let status_max_w = (rect.right() - right_w - 36.0 - (pesan_x - rect.left())).max(40.0);
        let smsg = ellipsize_text(ui.painter(), &self.status_message, &sfont, status_max_w);
        let sg = ui.painter().layout_no_wrap(smsg, sfont, pal.text_main);
        ui.painter().galley(
            egui::Pos2::new(pesan_x, cy - sg.size().y * 0.5),
            sg,
            pal.text_main,
        );

        if right_w + 24.0 < w {
            ui.painter().galley(
                egui::Pos2::new(rect.right() - 8.0 - rg.size().x, cy - rg.size().y * 0.5),
                rg,
                pal.text_secondary,
            );
        }
        resp.on_hover_text(&self.status_message);
    }

    pub(crate) fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        let consume = |sc: KeyboardShortcut| -> bool { ctx.input_mut(|i| i.consume_shortcut(&sc)) };

        let sc_quick_add = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::A);
        let sc_quick_add_n = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
        let sc_manual = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::M);
        let sc_search = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
        let sc_search_k = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
        let sc_settings = KeyboardShortcut::new(Modifiers::COMMAND, Key::Comma);
        let sc_palette = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::P);
        let sc_copy_cit = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::C);
        let sc_undo = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
        let sc_redo = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
        let sc_redo2 = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);

        if (consume(sc_search) || consume(sc_search_k)) && !self.any_modal_open() {
            self.focus_search_requested = true;
        }
        if consume(sc_settings) && !self.picker_open {
            self.open_settings_modal();
        }
        if consume(sc_palette) && !self.any_modal_open() {
            self.open_command_palette();
        }
        if !self.any_modal_open() {
            if consume(sc_quick_add) || consume(sc_quick_add_n) {
                self.open_quick_add_modal(None);
            }
            if consume(sc_manual) {
                self.open_manual_add_window();
            }
            if consume(sc_copy_cit) {
                self.copy_citation_to_clipboard(ctx);
            }
            // Jangan mencuri panah atas/bawah saat kolom teks difokuskan atau dialog terbuka
            // agar satu ketukan tidak memicu dua aksi (audit U-P2-07).
            if !ctx.text_edit_focused() && !self.any_modal_open() {
                if consume(sc_undo) {
                    self.undo_action();
                }
                if consume(sc_redo) || consume(sc_redo2) {
                    self.redo_action();
                }
                if ctx.input(|i| i.key_pressed(Key::F5)) {
                    self.refresh_library_view();
                }
                // `consume_key` memastikan menu/popup yang sudah menangani panah lebih dulu
                // (mis. navigasi menu) tidak memicu langkah seleksi kedua (audit U-P2-07).
                let panah_bawah = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
                let panah_atas = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
                if panah_bawah {
                    self.step_selection(ctx, 1);
                } else if panah_atas {
                    self.step_selection(ctx, -1);
                }
                if ctx.input(|i| i.key_pressed(Key::Enter)) && self.selected_ref.is_some() {
                    self.show_right_panel = true;
                    self.right_tab = RightTab::Details;
                }
                // Pintasan tab panel kanan (audit U-P3-08): Ctrl+1/2/3.
                for (kunci, tab) in [
                    (Key::Num1, RightTab::Details),
                    (Key::Num2, RightTab::Preview),
                    (Key::Num3, RightTab::Notes),
                ] {
                    if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, kunci)) {
                        self.show_right_panel = true;
                        self.right_tab = tab;
                        self.status_message =
                            crate::i18n::tr(self.cfg.language, "Tab panel kanan:").to_string();
                        self.status_message_at = std::time::Instant::now();
                    }
                }
                if ctx.input(|i| i.key_pressed(Key::Delete)) {
                    let ids = self.action_ids();
                    if !ids.is_empty() {
                        if matches!(self.nav, NavSelection::Trash) {
                            self.confirm_perm_delete_ids = ids;
                        } else {
                            self.move_ids_to_trash(&ids);
                        }
                    }
                }
            }
        }

        let sc_quit = KeyboardShortcut::new(Modifiers::COMMAND, Key::Q);
        if consume(sc_quit) {
            self.request_quit(ctx);
        }

        // U-P2-09: zoom teks antarmuka (Ctrl+Shift+= / Ctrl+Shift+- / Ctrl+Shift+0).
        let zoom_mod = Modifiers::COMMAND | Modifiers::SHIFT;
        if ctx.input_mut(|i| {
            i.consume_key(zoom_mod, Key::Plus) || i.consume_key(zoom_mod, Key::Equals)
        }) {
            self.adjust_ui_zoom(ctx, 0.1);
        } else if ctx.input_mut(|i| i.consume_key(zoom_mod, Key::Minus)) {
            self.adjust_ui_zoom(ctx, -0.1);
        } else if ctx.input_mut(|i| i.consume_key(zoom_mod, Key::Num0)) {
            self.reset_ui_zoom(ctx);
        }

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if !self.confirm_perm_delete_ids.is_empty() {
                self.confirm_perm_delete_ids.clear();
            } else if self.empty_trash_confirm_open {
                self.empty_trash_confirm_open = false;
            } else if self.delete_collection_confirm.is_some() {
                self.delete_collection_confirm = None;
            } else if self.rename_collection_open {
                self.rename_collection_open = false;
            } else if self.new_collection_dialog_open {
                self.new_collection_dialog_open = false;
            } else if self.smart_folder_dialog_open {
                self.smart_folder_dialog_open = false;
            } else if self.palette_open {
                self.palette_open = false;
            } else if self.shortcuts_open {
                self.shortcuts_open = false;
            } else if self.about_open {
                self.about_open = false;
            } else if self.quick_add_dialog_open {
                self.quick_add_dialog_open = false;
            } else if self.manual_add_open {
                self.manual_add_open = false;
            } else if self.verify.open {
                self.verify.open = false;
            } else if self.merger_open {
                self.merger_open = false;
            } else if self.tools.open {
                self.tools.open = false;
            } else if self.pdf_reader.open {
                self.pdf_reader.open = false;
            } else if self.settings_open && !self.picker_open {
                self.settings_open = false;
                self.settings_draft = self.cfg.clone();
            } else if !self.any_modal_open() && !self.search_query.is_empty() {
                self.reset_filters();
            }
        }
    }

    fn step_selection(&mut self, ctx: &egui::Context, delta: isize) {
        if self.visible_refs.is_empty() {
            return;
        }
        let cur = self
            .selected_id
            .as_ref()
            .and_then(|id| self.visible_refs.iter().position(|r| &r.id == id))
            .unwrap_or(0);
        let n = self.visible_refs.len() as isize;
        let next = (cur as isize + delta).clamp(0, n - 1) as usize;
        let id = self.visible_refs[next].id.clone();
        self.checked_ids.clear();
        self.checked_ids.insert(id.clone());
        self.sel_anchor = Some(next);
        self.select_reference(Some(id));
        self.pending_scroll_row = Some(next);
        ctx.request_repaint();
    }
}

fn short_style_label(id: &str) -> String {
    crate::widgets::style_display_label(id)
}
