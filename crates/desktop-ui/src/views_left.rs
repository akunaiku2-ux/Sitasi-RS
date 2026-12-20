use egui::Ui;

use crate::app::SitasiRsApp;
use crate::i18n::tr;
use crate::state::NavSelection;
use crate::theme::palette_for;

impl SitasiRsApp {
    fn set_nav(&mut self, next: NavSelection) {
        if self.nav != next {
            self.nav = next;
            self.filter_dirty = true;
            self.reload_scope_refs();
            self.recompute_visible();
        }
    }

    pub(crate) fn ui_left_nav(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);

        ui.horizontal(|ui| {
            ui.colored_label(pal.accent, "SitasiRS");
            ui.colored_label(pal.text_secondary, "v0.1.0");
        });
        if self.is_portable {
            ui.colored_label(pal.verified, "Portable Mode: aktif (./data)");
        } else {
            ui.colored_label(pal.text_secondary, "Data tersimpan di folder data aplikasi");
        }
        ui.separator();

        let left_top_h = (ui.available_height() - 95.0).max(180.0);
        egui::ScrollArea::vertical()
            .id_salt("left_tree_scroll")
            .max_height(left_top_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if ui
                    .selectable_label(self.nav == NavSelection::All, tr(lang, "Semua Referensi"))
                    .clicked()
                {
                    self.set_nav(NavSelection::All);
                }
                if ui
                    .selectable_label(
                        self.nav == NavSelection::Unfiled,
                        tr(lang, "Belum Difolderkan"),
                    )
                    .clicked()
                {
                    self.set_nav(NavSelection::Unfiled);
                }
                if ui
                    .selectable_label(
                        self.nav == NavSelection::Recent,
                        tr(lang, "Baru Ditambahkan"),
                    )
                    .clicked()
                {
                    self.set_nav(NavSelection::Recent);
                }
                if ui
                    .selectable_label(
                        self.nav == NavSelection::Retractions,
                        tr(lang, "Peringatan Retraksi"),
                    )
                    .clicked()
                {
                    self.set_nav(NavSelection::Retractions);
                }
                if ui.button(tr(lang, "Pindai Duplikat...")).clicked() {
                    self.load_duplicates_into_merger();
                }
                if ui
                    .selectable_label(self.nav == NavSelection::Trash, tr(lang, "Sampah (Trash)"))
                    .clicked()
                {
                    self.set_nav(NavSelection::Trash);
                }

                ui.add_space(6.0);
                ui.colored_label(pal.text_secondary, tr(lang, "Smart Folder"));
                let smart = self.smart_folders.clone();
                for sf in smart {
                    let sel = self.nav == NavSelection::Smart(sf.id.clone());
                    if ui.selectable_label(sel, &sf.name).clicked() {
                        self.set_nav(NavSelection::Smart(sf.id.clone()));
                    }
                }

                ui.add_space(6.0);
                ui.colored_label(pal.text_secondary, tr(lang, "Koleksi"));
                let cols = self.collections.clone();
                for col in cols {
                    let sel = self.nav == NavSelection::Collection(col.id.clone());
                    if ui.selectable_label(sel, &col.name).clicked() {
                        self.set_nav(NavSelection::Collection(col.id.clone()));
                    }
                }
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_collection_name)
                            .hint_text(tr(lang, "Nama koleksi"))
                            .desired_width(125.0),
                    );
                    if ui.button("+").clicked() {
                        let name = self.new_collection_name.trim().to_string();
                        if !name.is_empty() {
                            match self.db.create_collection(&name, None) {
                                Ok(c) => {
                                    self.new_collection_name.clear();
                                    self.status_message = format!("Koleksi '{}' dibuat.", c.name);
                                    self.refresh_sidebar();
                                    self.set_nav(NavSelection::Collection(c.id));
                                }
                                Err(e) => {
                                    self.status_message = format!("Gagal membuat koleksi: {e}")
                                }
                            }
                        }
                    }
                });

                ui.add_space(6.0);
                ui.colored_label(pal.text_secondary, tr(lang, "Tag"));
                let tags = self.tags.clone();
                for (name, _color_hex, count) in tags {
                    let sel = self.nav == NavSelection::Tag(name.clone());
                    let label = format!("{} ({})", name, count);
                    if ui.selectable_label(sel, label).clicked() {
                        self.set_nav(NavSelection::Tag(name));
                    }
                }
            });

        ui.separator();
        ui.small(tr(lang, "Status Word"));
        ui.label(self.word_bridge.status_label());
        if self.hotkey_guard.is_some() {
            ui.colored_label(pal.verified, tr(lang, "Hotkey Terdaftar"));
        }
        ui.colored_label(pal.text_secondary, &self.hotkey_info);
        if self.is_portable || !self.data_root.as_os_str().is_empty() {
            ui.colored_label(
                pal.text_secondary,
                format!("Folder data:\n{}", self.data_root.display()),
            );
        }
    }
}
