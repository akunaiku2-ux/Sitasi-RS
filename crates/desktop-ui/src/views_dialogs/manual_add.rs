//! Dialog tambah manual (`show_manual_add_window`).

use super::*;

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
}
