//! Sidebar navigasi kiri "Naskah": pohon koleksi bertingkat dengan indikator seleksi jelas,
//! badge jumlah item dari cache (`refresh_sidebar`), menu konteks koleksi, dan target drag-and-drop.

use egui::{Align, Align2, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::SitasiRsApp;
use crate::i18n::tr;
use crate::icons::{IconKind, paint_icon};
use crate::logic::{build_collection_rows, parse_hex_color};
use crate::state::{DragRefsPayload, NavSelection};
use crate::theme::{AppPalette, palette_for};
use crate::widgets::{ellipsize_text, section_header, tree_row};

impl SitasiRsApp {
    pub(crate) fn ui_left_nav(&mut self, ui: &mut Ui) {
        let pal = palette_for(self.cfg.theme);
        let lang = self.cfg.language;
        let mut drop_actions: Vec<(String, Vec<String>)> = Vec::new();

        let brand_h = 28.0;
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), brand_h),
            Layout::left_to_right(Align::Center),
            |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 20.0), Sense::hover());
                paint_icon(
                    ui.painter(),
                    rect.shrink(1.0),
                    IconKind::Library,
                    pal.accent,
                );
                ui.label(
                    RichText::new(tr(lang, "Pustaka Referensi"))
                        .size(13.5)
                        .strong()
                        .color(pal.text_main),
                );
            },
        );
        ui.separator();

        let footer_h = 84.0;
        let avail_h = ui.available_height();
        let body_h = (avail_h - footer_h - 16.0).max(80.0);
        let body_w = ui.available_width();

        ui.allocate_ui_with_layout(
            Vec2::new(body_w, body_h),
            Layout::top_down(Align::Min),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_sections_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Bagian 1: Pustaka
                        let (tog_lib, _) = section_header(
                            ui,
                            &pal,
                            tr(lang, "Pustaka"),
                            self.sidebar_sec_library,
                            false,
                        );
                        if tog_lib {
                            self.sidebar_sec_library = !self.sidebar_sec_library;
                        }
                        if self.sidebar_sec_library {
                            self.simple_nav_row(
                                ui,
                                &pal,
                                IconKind::Library,
                                tr(lang, "Semua Referensi"),
                                &self.total_active_count.to_string(),
                                NavSelection::All,
                            );
                            self.simple_nav_row(
                                ui,
                                &pal,
                                IconKind::Inbox,
                                tr(lang, "Belum Dikoleksikan"),
                                &self.unfiled_count.to_string(),
                                NavSelection::Unfiled,
                            );
                            self.simple_nav_row(
                                ui,
                                &pal,
                                IconKind::Clock,
                                tr(lang, "Terakhir Ditambahkan"),
                                "",
                                NavSelection::Recent,
                            );
                            let (ret_resp, _) = tree_row(
                                ui,
                                &pal,
                                0,
                                IconKind::ShieldAlert,
                                pal.text_secondary,
                                tr(lang, "Retraksi & Peringatan"),
                                "",
                                matches!(self.nav, NavSelection::Retractions),
                                false,
                                false,
                            );
                            if ret_resp.clicked() {
                                self.navigate_to(NavSelection::Retractions);
                            }
                            self.simple_nav_row(
                                ui,
                                &pal,
                                IconKind::Trash,
                                tr(lang, "Sampah"),
                                &self.trash_count.to_string(),
                                NavSelection::Trash,
                            );
                        }

                        ui.add_space(4.0);

                        // Bagian 2: Koleksi dengan pohon parent_id
                        let (tog_col, plus_col) = section_header(
                            ui,
                            &pal,
                            tr(lang, "Koleksi"),
                            self.sidebar_sec_collections,
                            true,
                        );
                        if tog_col {
                            self.sidebar_sec_collections = !self.sidebar_sec_collections;
                        }
                        if plus_col {
                            self.open_new_collection_dialog(None);
                        }
                        if self.sidebar_sec_collections {
                            if self.collections.is_empty() {
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "Belum ada koleksi. Klik + di atas untuk membuat.",
                                    ))
                                        .size(11.5)
                                        .color(pal.text_secondary),
                                );
                            }
                            let rows =
                                build_collection_rows(&self.collections, &self.expanded_collection_ids);
                            for (col, depth, has_child) in rows {
                                let cid = col.id.clone();
                                let selected =
                                    matches!(&self.nav, NavSelection::Collection(c) if c == &cid);
                                let expanded = self.expanded_collection_ids.contains(&cid);
                                let icon = if selected || expanded {
                                    IconKind::FolderOpen
                                } else {
                                    IconKind::Folder
                                };
                                let cnt = self
                                    .collection_counts
                                    .get(&cid)
                                    .map(ToString::to_string)
                                    .unwrap_or_default();

                                let (resp, chev_clicked) = tree_row(
                                    ui,
                                    &pal,
                                    depth,
                                    icon,
                                    pal.text_secondary,
                                    &col.name,
                                    &cnt,
                                    selected,
                                    has_child,
                                    expanded,
                                );

                                if resp.dnd_hover_payload::<DragRefsPayload>().is_some() {
                                    ui.painter().rect_stroke(
                                        resp.rect.shrink(1.0),
                                        4_u8,
                                        Stroke::new(1.6, pal.accent),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                                if let Some(payload) =
                                    resp.dnd_release_payload::<DragRefsPayload>()
                                {
                                    drop_actions.push((cid.clone(), payload.0.clone()));
                                }

                                let tip_text = format!(
                                    "{} — {}",
                                    col.name,
                                    tr(
                                        lang,
                                        "klik untuk membuka koleksi; klik kanan untuk opsi; letakkan referensi yang diseret ke sini.",
                                    )
                                );
                                resp.clone().on_hover_text(tip_text);

                                let mut ctx_open = false;
                                let mut ctx_sub = false;
                                let mut ctx_ren = false;
                                let mut ctx_del = false;
                                let ui_lang = self.cfg.language;
                                resp.context_menu(|ui| {
                                    ui.set_min_width(220.0);
                                    if ui
                                        .button(crate::i18n::tr(ui_lang, "Buka Koleksi Ini"))
                                        .clicked()
                                    {
                                        ctx_open = true;
                                        ui.close();
                                    }
                                    if ui
                                        .button(crate::i18n::tr(
                                            ui_lang,
                                            "Subkoleksi Baru di Dalamnya",
                                        ))
                                        .clicked()
                                    {
                                        ctx_sub = true;
                                        ui.close();
                                    }
                                    if ui
                                        .button(crate::i18n::tr(ui_lang, "Ganti Nama Koleksi…"))
                                        .clicked()
                                    {
                                        ctx_ren = true;
                                        ui.close();
                                    }
                                    ui.separator();
                                    ui.label(
                                        RichText::new(crate::i18n::tr(
                                            ui_lang,
                                            "Menghapus koleksi tidak menghapus referensi.",
                                        ))
                                        .size(10.5)
                                        .color(pal.text_secondary),
                                    );
                                    if ui
                                        .button(crate::i18n::tr(ui_lang, "Hapus Koleksi…"))
                                        .clicked()
                                    {
                                        ctx_del = true;
                                        ui.close();
                                    }
                                });

                                if chev_clicked {
                                    if expanded {
                                        self.expanded_collection_ids.remove(&cid);
                                    } else {
                                        self.expanded_collection_ids.insert(cid.clone());
                                    }
                                } else if resp.clicked() {
                                    if has_child {
                                        self.expanded_collection_ids.insert(cid.clone());
                                    }
                                    self.navigate_to(NavSelection::Collection(cid.clone()));
                                }

                                if ctx_open {
                                    self.navigate_to(NavSelection::Collection(cid.clone()));
                                }
                                if ctx_sub {
                                    self.expanded_collection_ids.insert(cid.clone());
                                    self.open_new_collection_dialog(Some(cid.clone()));
                                }
                                if ctx_ren {
                                    self.rename_collection_id = Some(cid.clone());
                                    self.rename_collection_input = col.name.clone();
                                    self.rename_collection_open = true;
                                }
                                if ctx_del {
                                    self.delete_collection_confirm =
                                        Some((cid.clone(), col.name.clone()));
                                }
                            }
                        }

                        // Bagian 3: Smart Folder (bawaan & kustom tersimpan di database)
                        ui.add_space(4.0);
                        let (tog_sf, add_sf) = section_header(
                            ui,
                            &pal,
                            tr(lang, "Smart Folder"),
                            self.sidebar_sec_smart,
                            true,
                        );
                        if tog_sf {
                            self.sidebar_sec_smart = !self.sidebar_sec_smart;
                        }
                        if add_sf {
                            self.smart_folder_name_input.clear();
                            self.smart_folder_preset_idx = 0;
                            self.smart_folder_dialog_open = true;
                        }
                        if self.sidebar_sec_smart {
                            let ui_lang = self.cfg.language;
                            let mut del_sf_id: Option<String> = None;
                            for sf in self.smart_folders.clone() {
                                let selected =
                                    matches!(&self.nav, NavSelection::Smart(id) if *id == sf.id);
                                let (sf_icon, sf_color) =
                                    if sf.filter_json.contains("without_pdf") {
                                        (IconKind::FileX, pal.text_secondary)
                                    } else if sf.filter_json.contains("needs_verification") {
                                        (IconKind::AlertCircle, pal.needs_review)
                                    } else if sf.filter_json.contains("retraction_alert") {
                                        (IconKind::ShieldAlert, pal.unresolved)
                                    } else if sf.filter_json.contains("duplicates") {
                                        (IconKind::Copy, pal.text_secondary)
                                    } else if sf.filter_json.contains("recent_years") {
                                        (IconKind::Calendar, pal.text_secondary)
                                    } else if sf.filter_json.contains("unread") {
                                        (IconKind::BookOpen, pal.text_secondary)
                                    } else if sf.filter_json.contains("added_last_days") {
                                        (IconKind::Clock, pal.text_secondary)
                                    } else {
                                        (IconKind::Filter, pal.text_secondary)
                                    };
                                // Nama folder bawaan berasal dari lapisan data (Indonesia); tampilkan
                                // versi bahasa antarmuka agar mode EN tidak tercampur (audit U-P2-10).
                                let sf_label = if sf.id.starts_with("builtin-") {
                                    tr(ui_lang, sf.name.as_str()).to_string()
                                } else {
                                    sf.name.clone()
                                };
                                let (resp, _) = tree_row(
                                    ui,
                                    &pal,
                                    0,
                                    sf_icon,
                                    sf_color,
                                    &sf_label,
                                    "",
                                    selected,
                                    false,
                                    false,
                                );
                                if resp.clicked() {
                                    self.navigate_to(NavSelection::Smart(sf.id.clone()));
                                }
                                if !sf.id.starts_with("builtin-") {
                                    resp.context_menu(|ui| {
                                        if ui
                                            .button(crate::i18n::tr(ui_lang, "Hapus Smart Folder"))
                                            .clicked()
                                        {
                                            del_sf_id = Some(sf.id.clone());
                                            ui.close();
                                        }
                                    });
                                }
                            }
                            if let Some(id) = del_sf_id {
                                match self.db.delete_smart_folder(&id) {
                                    Ok(()) => {
                                        if matches!(&self.nav, NavSelection::Smart(cur) if *cur == id)
                                        {
                                            self.navigate_to(NavSelection::All);
                                        }
                                        self.refresh_library_view();
                                        self.show_toast(
                                            crate::i18n::tr(ui_lang, "Smart Folder dihapus.")
                                                .to_string(),
                                        );
                                    }
                                    Err(e) => {
                                        self.status_message = format!(
                                            "{} {e}",
                                            crate::i18n::tr(
                                                ui_lang,
                                                "Gagal menghapus Smart Folder:",
                                            )
                                        );
                                    }
                                }
                            }
                        }

                        // Bagian 4: Tag dengan warna tag tersimpan
                        if !self.tags.is_empty() {
                            ui.add_space(4.0);
                            let (tog_tag, _) =
                                section_header(ui, &pal, tr(lang, "Tag"), self.sidebar_sec_tags, false);
                            if tog_tag {
                                self.sidebar_sec_tags = !self.sidebar_sec_tags;
                            }
                            if self.sidebar_sec_tags {
                                for (tname, tcolor, tcount) in self.tags.clone() {
                                    let selected =
                                        matches!(&self.nav, NavSelection::Tag(t) if *t == tname);
                                    let dot_col =
                                        parse_hex_color(&tcolor).unwrap_or(pal.text_secondary);
                                    let (resp, _) = tree_row(
                                        ui,
                                        &pal,
                                        0,
                                        IconKind::Tag,
                                        dot_col,
                                        &tname,
                                        &tcount.to_string(),
                                        selected,
                                        false,
                                        false,
                                    );
                                    if resp.clicked() {
                                        self.navigate_to(NavSelection::Tag(tname.clone()));
                                    }
                                }
                            }
                        }
                    });
            },
        );

        // Footer tetap di bawah sidebar — tinggi pasti sehingga tidak pernah terpotong!
        self.render_sidebar_footer(ui, &pal, footer_h);

        // Eksekusi drag-and-drop setelah seluruh UI selesai digambar.
        for (cid, ids) in drop_actions {
            self.add_ids_to_collection(&ids, &cid);
        }
    }

    fn simple_nav_row(
        &mut self,
        ui: &mut Ui,
        pal: &AppPalette,
        icon: IconKind,
        label: &str,
        count: &str,
        nav: NavSelection,
    ) {
        let selected = self.nav == nav;
        let (resp, _) = tree_row(
            ui,
            pal,
            0,
            icon,
            pal.text_secondary,
            label,
            count,
            selected,
            false,
            false,
        );
        if resp.clicked() {
            self.navigate_to(nav);
        }
    }

    fn render_sidebar_footer(&mut self, ui: &mut Ui, pal: &AppPalette, height: f32) {
        let w = ui.available_width().max(80.0);
        let h = height.max(78.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        ui.painter().line_segment(
            [rect.left_top(), Pos2::new(rect.right(), rect.top())],
            Stroke::new(1.0, pal.border),
        );

        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 14.0, rect.top() + 18.0),
            Vec2::new(15.0, 15.0),
        );
        paint_icon(ui.painter(), icon_rect, IconKind::Word, pal.accent);
        ui.painter().text(
            Pos2::new(rect.left() + 27.0, rect.top() + 18.0),
            Align2::LEFT_CENTER,
            tr(self.cfg.language, "Integrasi Microsoft Word"),
            FontId::proportional(12.0),
            pal.text_main,
        );

        let font = FontId::proportional(10.5);
        let hk_text = ellipsize_text(ui.painter(), &self.hotkey_info, &font, w - 16.0);
        ui.painter().text(
            Pos2::new(rect.left() + 8.0, rect.top() + 37.0),
            Align2::LEFT_CENTER,
            hk_text,
            font,
            pal.text_secondary,
        );

        let btn_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 6.0, rect.top() + 52.0),
            Pos2::new(
                (rect.left() + 150.0).min(rect.right() - 34.0),
                rect.top() + 76.0,
            ),
        );
        let btn_resp = ui.interact(
            btn_rect,
            ui.scope_id().with("footer_quick_picker"),
            Sense::click(),
        );
        let bg = if btn_resp.hovered() {
            pal.row_hover
        } else {
            pal.bg_sidebar
        };
        ui.painter().rect_filled(btn_rect, 5_u8, bg);
        ui.painter().rect_stroke(
            btn_rect,
            5_u8,
            Stroke::new(1.0, pal.border),
            egui::StrokeKind::Inside,
        );
        paint_icon(
            ui.painter(),
            Rect::from_center_size(
                Pos2::new(btn_rect.left() + 14.0, btn_rect.center().y),
                Vec2::new(14.0, 14.0),
            ),
            IconKind::Quote,
            pal.accent,
        );
        ui.painter().text(
            Pos2::new(btn_rect.left() + 26.0, btn_rect.center().y),
            Align2::LEFT_CENTER,
            "Quick Picker",
            FontId::proportional(11.5),
            pal.text_main,
        );
        if btn_resp.clicked() {
            self.open_quick_picker();
        }

        ui.painter().text(
            Pos2::new(rect.right() - 4.0, btn_rect.center().y),
            Align2::RIGHT_CENTER,
            concat!("v", env!("CARGO_PKG_VERSION")),
            FontId::proportional(10.5),
            pal.text_secondary,
        );
    }
}
