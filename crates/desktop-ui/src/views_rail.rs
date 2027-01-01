//! Activity Rail vertikal 52 px — identitas orisinal bahasa desain "Naskah".
//! Menyediakan akses 1-klik ke seluruh ruang kerja utama, siklus tema, panel detail, & pengaturan.

use egui::{Align, Align2, Color32, FontId, Layout, Pos2, Rect, Sense, Ui, Vec2};
use sitasirs_core_model::Theme as CoreTheme;

use crate::app::SitasiRsApp;
use crate::i18n::tr;
use crate::icons::{IconKind, paint_icon};
use crate::state::ToolsTab;
use crate::theme::{AppPalette, apply_theme, palette_for};
use crate::widgets::{contrast_text_on, mix_color};

fn rail_button(
    ui: &mut Ui,
    pal: &AppPalette,
    icon: IconKind,
    tooltip: &str,
    active: bool,
    accent_fill: bool,
) -> bool {
    let slot = Vec2::new(38.0, 38.0);
    let (rect, resp) = ui.allocate_exact_size(slot, Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.14);
    let act_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("a"), active, 0.16);

    let bg = if accent_fill {
        if resp.hovered() {
            mix_color(pal.accent, Color32::WHITE, 0.12)
        } else {
            pal.accent
        }
    } else if act_t > 0.01 {
        mix_color(pal.bg_sidebar, pal.accent, 0.16 * act_t + 0.06 * hover_t)
    } else if hover_t > 0.01 {
        mix_color(pal.bg_sidebar, pal.text_main, 0.08 * hover_t)
    } else {
        Color32::TRANSPARENT
    };

    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, 9.0, bg);
    }

    if !accent_fill && act_t > 0.01 {
        let ind_h = 18.0 * act_t;
        let ind_rect = Rect::from_center_size(
            Pos2::new(rect.left() - 5.0, rect.center().y),
            Vec2::new(3.0, ind_h),
        );
        ui.painter().rect_filled(ind_rect, 2.0, pal.accent);
    }

    let fg = if accent_fill {
        contrast_text_on(pal.accent)
    } else if active {
        pal.accent
    } else if resp.hovered() {
        pal.text_main
    } else {
        pal.text_secondary
    };

    let icon_rect = Rect::from_center_size(rect.center(), Vec2::new(19.0, 19.0));
    paint_icon(ui.painter(), icon_rect, icon, fg);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tooltip));
    crate::widgets::paint_focus_ring(ui, pal, &resp);
    resp.on_hover_text(tooltip).clicked()
}

impl SitasiRsApp {
    pub(crate) fn ui_activity_rail(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);

        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.add_space(4.0);

            // Monogram merek "SR" — penanda identitas SitasiRS "Naskah".
            let (brand_rect, brand_resp) =
                ui.allocate_exact_size(Vec2::new(36.0, 36.0), Sense::click());
            let brand_bg = mix_color(pal.bg_sidebar, pal.accent, 0.14);
            ui.painter().rect_filled(brand_rect, 10.0, brand_bg);
            ui.painter().text(
                brand_rect.center(),
                Align2::CENTER_CENTER,
                "SR",
                FontId::proportional(13.5),
                pal.accent,
            );
            if brand_resp.on_hover_text("SitasiRS").clicked() {
                self.about_open = true;
            }

            ui.add_space(4.0);

            if rail_button(
                ui,
                &pal,
                IconKind::Library,
                tr(lang, "Pustaka Referensi"),
                self.show_left_panel,
                false,
            ) {
                self.show_left_panel = !self.show_left_panel;
            }

            if rail_button(
                ui,
                &pal,
                IconKind::Plus,
                tr(lang, "Quick Add (Ctrl+N)"),
                self.quick_add_dialog_open,
                true,
            ) {
                if self.quick_add_dialog_open {
                    self.quick_add_dialog_open = false;
                } else {
                    self.open_quick_add_modal(None);
                }
            }

            if rail_button(
                ui,
                &pal,
                IconKind::Zap,
                tr(lang, "Kutip Cepat (Word)"),
                self.picker_open,
                false,
            ) {
                if self.picker_open {
                    self.picker_open = false;
                } else {
                    self.open_quick_picker();
                }
            }

            if rail_button(
                ui,
                &pal,
                IconKind::Layers,
                tr(lang, "Alat & Audit"),
                self.tools.open,
                false,
            ) {
                if self.tools.open {
                    self.tools.open = false;
                } else {
                    self.open_tools_tab(ToolsTab::AuditDocx);
                }
            }

            if rail_button(
                ui,
                &pal,
                IconKind::Copy,
                tr(lang, "Gabungkan Duplikat"),
                self.merger_open,
                false,
            ) {
                if self.merger_open {
                    self.merger_open = false;
                } else {
                    self.load_duplicates_into_merger();
                }
            }

            // Bagian bawah rail: siklus tema, panel detail, & pengaturan.
            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                ui.add_space(6.0);
                ui.spacing_mut().item_spacing.y = 8.0;

                if rail_button(
                    ui,
                    &pal,
                    IconKind::Settings,
                    tr(lang, "Pengaturan (Ctrl+,)"),
                    self.settings_open,
                    false,
                ) {
                    if self.settings_open {
                        self.settings_open = false;
                        self.settings_draft = self.cfg.clone();
                    } else {
                        self.open_settings_modal();
                    }
                }

                if rail_button(
                    ui,
                    &pal,
                    IconKind::PanelRight,
                    tr(lang, "Panel Detail"),
                    self.show_right_panel,
                    false,
                ) {
                    self.show_right_panel = !self.show_right_panel;
                    self.cfg.show_right_panel = self.show_right_panel;
                    self.persist_cfg();
                }

                let (theme_icon, theme_tip, next_theme) = match self.cfg.theme {
                    CoreTheme::Light => (IconKind::Sun, "Tema: Terang → Gelap", CoreTheme::Dark),
                    CoreTheme::Dark => (IconKind::Moon, "Tema: Gelap → Sepia", CoreTheme::Sepia),
                    CoreTheme::Sepia => {
                        (IconKind::Contrast, "Tema: Sepia → Terang", CoreTheme::Light)
                    }
                };
                if rail_button(ui, &pal, theme_icon, tr(lang, theme_tip), false, false) {
                    self.settings_draft.theme = next_theme;
                    self.applied_theme = None;
                    apply_theme(ui.ctx(), next_theme);
                    self.set_theme(next_theme);
                }
            });
        });
    }
}
