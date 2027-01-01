//! Penggabung duplikat (`show_merger_window`).

use super::*;

impl SitasiRsApp {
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
}
