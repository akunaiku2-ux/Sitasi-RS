//! Dialog Smart Folder kustom (`show_smart_folder_dialog`).

use super::*;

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
