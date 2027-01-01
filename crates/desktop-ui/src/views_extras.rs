//! Dialog kecil pendukung fitur menu bar, toolbar, dan sidebar:
//! Quick Add (DOI/PMID/Judul dengan pilihan koleksi tujuan eksplisit), dialog koleksi (baru, ganti nama,
//! konfirmasi hapus yang menegaskan referensi tidak ikut terhapus), konfirmasi Sampah, Tentang, dan Pintasan.

use egui::{FontId, Key, Label, RichText, Vec2};
use sitasirs_core_model::Theme;

use crate::app::SitasiRsApp;
use crate::i18n::tr;
use crate::logic::collection_breadcrumb;
use crate::theme::palette_for;
use crate::widgets::{danger_button, label_tool_button};

/// Satu baris perintah: `(id, kunci label i18n, label pintasan)` (audit `U-P3-07`).
type Perintah = (&'static str, &'static str, &'static str);

impl SitasiRsApp {
    pub(crate) fn show_quick_add_window(&mut self, ctx: &egui::Context) {
        if !self.quick_add_dialog_open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let mut is_open = self.quick_add_dialog_open;
        let mut do_submit = false;
        let mut do_cancel_qa = false;

        egui::Window::new(tr(lang, "Tambah Referensi Cepat (Quick Add)"))
            .id(egui::Id::unique("win_quick_add_entry"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .fixed_size(egui::vec2(490.0, 268.0))
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::dialog_header(
                    ui,
                    &pal,
                    tr(lang, "Tambah Referensi Cepat"),
                    &mut is_open,
                );
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Ambil metadata otomatis dari Crossref, DataCite, PubMed, atau OpenAlex.",
                        ))
                        .size(12.0)
                        .color(pal.text_secondary),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(tr(lang, "DOI, URL DOI, PMID, atau judul artikel:")).strong(),
                    );
                    let input = ui.add(
                        egui::TextEdit::singleline(&mut self.quick_add_input)
                            .hint_text(tr(
                                lang,
                                "Contoh: https://doi.org/10.1093/jopart/muag033 atau judul lengkap artikel",
                            ))
                            .desired_width(ui.available_width()),
                    );
                    if self.focus_quick_add_requested {
                        input.request_focus();
                        self.focus_quick_add_requested = false;
                    }
                    let busy = self.quick_add_busy;
                    let enter_pressed =
                        ui.input(|i| i.key_pressed(Key::Enter)) && input.has_focus();
                    if enter_pressed && !busy && !self.quick_add_input.trim().is_empty() {
                        do_submit = true;
                    }

                    // Status di dalam dialog (audit U-P2-01): proses terlihat di tempat, dan
                    // pesan galat tetap bersama isian pengguna.
                    if busy {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(14.0));
                            ui.label(
                                RichText::new(tr(lang, "Mencari metadata…"))
                                    .size(12.0)
                                    .color(pal.text_secondary),
                            );
                        });
                    } else if let Some(err) = self.quick_add_error.clone() {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(err)
                                .size(11.5)
                                .color(pal.unresolved)
                                .strong(),
                        );
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(tr(lang, "Koleksi tujuan:"));
                        let cur_label = match &self.quick_add_target_col {
                            Some(cid) => self
                                .collections
                                .iter()
                                .find(|c| &c.id == cid)
                                .map(|c| c.name.clone())
                                .unwrap_or_else(|| tr(lang, "Koleksi aktif").to_string()),
                            None => tr(lang, "Otomatis (koleksi aktif, jika ada)").to_string(),
                        };
                        egui::ComboBox::from_id_salt("quick_add_modal_target_col")
                            .width(245.0)
                            .selected_text(RichText::new(cur_label).size(12.0))
                            .show_ui(ui, |ui| {
                                ui.set_min_width(260.0);
                                if ui
                                    .selectable_label(
                                        self.quick_add_target_col.is_none(),
                                        tr(lang, "Otomatis"),
                                    )
                                    .clicked()
                                {
                                    self.quick_add_target_col = None;
                                    ui.close();
                                }
                                for c in self.collections.clone() {
                                    let sel = self.quick_add_target_col.as_deref() == Some(&c.id);
                                    if ui.selectable_label(sel, &c.name).clicked() {
                                        self.quick_add_target_col = Some(c.id);
                                        ui.close();
                                    }
                                }
                            });
                    });
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Setelah tersimpan, filter lama dibersihkan dan item baru langsung dibuka & disorot.",
                        ))
                        .size(11.0)
                        .color(pal.text_secondary),
                    );

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let can = !busy && !self.quick_add_input.trim().is_empty();
                        if label_tool_button(
                            ui,
                            &pal,
                            crate::icons::IconKind::Globe,
                            tr(lang, "Ambil & Tambahkan"),
                            can,
                            true,
                        )
                        .clicked()
                        {
                            do_submit = true;
                        }
                        if ui.button(tr(lang, "Batal")).clicked() {
                            do_cancel_qa = true;
                        }
                    });
                });
            });

        if do_cancel_qa {
            is_open = false;
            // Batal saat menunggu = berhenti menunggu; hasil yang telanjur datang hanya menjadi
            // pesan status, tidak lagi mengubah dialog.
            self.quick_add_busy = false;
            self.quick_add_error = None;
        }
        self.quick_add_dialog_open = is_open;
        if do_submit {
            self.submit_quick_add();
        }
    }

    /// Daftar perintah yang dapat dicari pada command palette (audit `U-P3-07`).
    ///
    /// Label memakai kunci i18n sehingga pencarian mencocokkan teks Indonesia **dan** Inggris.
    const PERINTAH: &[Perintah] = &[
        ("quick_add", "Quick Add", "Ctrl+N"),
        ("manual_add", "Tambah Manual", "Ctrl+Shift+M"),
        ("settings", "Pengaturan", "Ctrl+,"),
        ("verify", "Verifikasi Metadata", ""),
        ("tema_terang", "Tema Terang", ""),
        ("tema_gelap", "Tema Gelap", ""),
        ("tema_sepia", "Tema Sepia", ""),
        ("zoom_reset", "Reset zoom 100%", "Ctrl+Shift+0"),
        ("shortcuts", "Pintasan Papan Ketik", ""),
        ("about", "Tentang SitasiRS", ""),
        ("empty_trash", "Kosongkan Sampah", ""),
    ];

    pub(crate) fn open_command_palette(&mut self) {
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_index = 0;
        self.focus_palette_requested = true;
    }

    /// Perintah yang lolos saringan pencarian (label Indonesia atau Inggris).
    fn perintah_terfilter(&self) -> Vec<Perintah> {
        let lang = self.cfg.language;
        let q = self.palette_query.trim().to_lowercase();
        Self::PERINTAH
            .iter()
            .copied()
            .filter(|(_, label, _)| {
                if q.is_empty() {
                    return true;
                }
                label.to_lowercase().contains(&q)
                    || tr(lang, label).to_lowercase().contains(&q)
            })
            .collect()
    }

    fn jalankan_perintah(&mut self, id: &str, ctx: &egui::Context) {
        match id {
            "quick_add" => self.open_quick_add_modal(None),
            "manual_add" => self.open_manual_add_window(),
            "settings" => self.open_settings_modal(),
            "verify" => self.open_verify_for_selected(),
            "tema_terang" => self.set_theme(Theme::Light),
            "tema_gelap" => self.set_theme(Theme::Dark),
            "tema_sepia" => self.set_theme(Theme::Sepia),
            "zoom_reset" => self.reset_ui_zoom(ctx),
            "shortcuts" => self.shortcuts_open = true,
            "about" => self.about_open = true,
            "empty_trash" => self.empty_trash_confirm_open = true,
            _ => {}
        }
        self.palette_open = false;
        self.palette_query.clear();
        self.palette_index = 0;
    }

    pub(crate) fn show_command_palette(&mut self, ctx: &egui::Context) {
        if !self.palette_open {
            return;
        }
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);
        let mut tutup = false;
        let mut jalankan: Option<&'static str> = None;
        let kandidat = self.perintah_terfilter();
        if self.palette_index >= kandidat.len() {
            self.palette_index = 0;
        }

        egui::Window::new(tr(lang, "Palet Perintah"))
            .id(egui::Id::unique("win_command_palette"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::Vec2::new(0.0, 90.0))
            .default_size(egui::vec2(620.0, 320.0))
            .frame(crate::widgets::modal_window_frame(&pal))
            .show(ctx, |ui| {
                crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                    let input = ui.add(
                        egui::TextEdit::singleline(&mut self.palette_query)
                            .hint_text(tr(lang, "Cari perintah…"))
                            .desired_width(ui.available_width()),
                    );
                    if self.focus_palette_requested {
                        input.request_focus();
                        self.focus_palette_requested = false;
                    }
                    ui.add_space(6.0);
                    if kandidat.is_empty() {
                        ui.label(
                            RichText::new(tr(lang, "Tidak ada perintah yang cocok."))
                                .size(12.0)
                                .color(pal.text_secondary),
                        );
                    }
                    let mut klik_baru: Option<&'static str> = None;
                    for (i, (id, label, pintasan)) in kandidat.iter().enumerate() {
                        let terpilih = i == self.palette_index;
                        let teks = if terpilih {
                            format!("▸ {}", tr(lang, label))
                        } else {
                            format!("  {}", tr(lang, label))
                        };
                        let baris =
                            crate::widgets::menu_item(ui, &pal, None, &teks, pintasan, true);
                        if baris {
                            klik_baru = Some(*id);
                        }
                    }
                    if let Some(id) = klik_baru {
                        jalankan = Some(id);
                    }
                    if ui.input(|i| i.key_pressed(Key::Enter))
                        && let Some((id, _, _)) = kandidat.get(self.palette_index)
                    {
                        jalankan = Some(*id);
                    }
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        tutup = true;
                    }
                    let turun = ui.input(|i| i.key_pressed(Key::ArrowDown));
                    let naik = ui.input(|i| i.key_pressed(Key::ArrowUp));
                    if turun && !kandidat.is_empty() {
                        self.palette_index = (self.palette_index + 1) % kandidat.len();
                    }
                    if naik && !kandidat.is_empty() {
                        self.palette_index =
                            (self.palette_index + kandidat.len() - 1) % kandidat.len();
                    }
                });
            });

        if tutup {
            self.palette_open = false;
        }
        if let Some(id) = jalankan {
            self.jalankan_perintah(id, ctx);
        }
    }

    pub(crate) fn show_collection_dialogs(&mut self, ctx: &egui::Context) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);

        // 1) Dialog Koleksi Baru
        if self.new_collection_dialog_open {
            let mut is_open = true;
            let mut do_create = false;
            let mut do_cancel_new = false;
            egui::Window::new(tr(lang, "Koleksi Baru"))
                .id(egui::Id::unique("win_new_collection"))
                .title_bar(false)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .constrain_to(crate::widgets::modal_bounds(ctx))
                .resizable(false)
                .fixed_size(egui::vec2(390.0, 175.0))
                .frame(crate::widgets::modal_window_frame(&pal))
                .show(ctx, |ui| {
                    crate::widgets::dialog_header(ui, &pal, tr(lang, "Koleksi Baru"), &mut is_open);
                    crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                        if let Some(pid) = &self.new_collection_parent {
                            let bc = collection_breadcrumb(&self.collections, pid);
                            ui.label(
                                RichText::new(format!("{}: {bc}", tr(lang, "Subkoleksi di dalam")))
                                    .size(12.0)
                                    .color(pal.accent),
                            );
                        }
                        ui.label(tr(lang, "Nama koleksi:"));
                        let te = ui.add(
                            egui::TextEdit::singleline(&mut self.new_collection_name)
                                .desired_width(ui.available_width()),
                        );
                        if self.new_collection_name.trim().is_empty() {
                            crate::widgets::validation_hint(
                                ui,
                                &pal,
                                tr(lang, "Nama koleksi wajib diisi."),
                            );
                        }
                        if ui.input(|i| i.key_pressed(Key::Enter))
                            && !self.new_collection_name.trim().is_empty()
                            && (te.has_focus() || ui.ctx().text_edit_focused())
                        {
                            do_create = true;
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let can = !self.new_collection_name.trim().is_empty();
                            if label_tool_button(
                                ui,
                                &pal,
                                crate::icons::IconKind::FolderPlus,
                                tr(lang, "Buat Koleksi"),
                                can,
                                true,
                            )
                            .clicked()
                            {
                                do_create = true;
                            }
                            if ui.button(tr(lang, "Batal")).clicked() {
                                do_cancel_new = true;
                            }
                        });
                    });
                });
            if do_cancel_new {
                is_open = false;
            }
            self.new_collection_dialog_open = is_open && self.new_collection_dialog_open;
            if !self.new_collection_dialog_open && !do_create {
                self.new_collection_name.clear();
                self.new_collection_parent = None;
            }
            if do_create {
                self.create_new_collection();
            }
        }

        // 2) Dialog Ganti Nama Koleksi
        if self.rename_collection_open {
            let mut is_open = true;
            let mut do_ren = false;
            let mut do_cancel_ren = false;
            egui::Window::new(tr(lang, "Ganti Nama Koleksi"))
                .id(egui::Id::unique("win_rename_collection"))
                .title_bar(false)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .constrain_to(crate::widgets::modal_bounds(ctx))
                .resizable(false)
                .fixed_size(egui::vec2(380.0, 155.0))
                .frame(crate::widgets::modal_window_frame(&pal))
                .show(ctx, |ui| {
                    crate::widgets::dialog_header(
                        ui,
                        &pal,
                        tr(lang, "Ganti Nama Koleksi"),
                        &mut is_open,
                    );
                    crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                        ui.label(tr(lang, "Nama koleksi baru:"));
                        let te = ui.add(
                            egui::TextEdit::singleline(&mut self.rename_collection_input)
                                .desired_width(ui.available_width()),
                        );
                        if (te.lost_focus() || te.has_focus())
                            && ui.input(|i| i.key_pressed(Key::Enter))
                            && !self.rename_collection_input.trim().is_empty()
                        {
                            do_ren = true;
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let can = !self.rename_collection_input.trim().is_empty();
                            if label_tool_button(
                                ui,
                                &pal,
                                crate::icons::IconKind::Check,
                                tr(lang, "Simpan Nama"),
                                can,
                                true,
                            )
                            .clicked()
                            {
                                do_ren = true;
                            }
                            if ui.button(tr(lang, "Batal")).clicked() {
                                do_cancel_ren = true;
                            }
                        });
                    });
                });
            if do_cancel_ren {
                is_open = false;
            }
            if do_ren {
                self.commit_rename_collection();
            } else if !is_open {
                self.rename_collection_open = false;
                self.rename_collection_id = None;
            }
        }

        // 3) Konfirmasi Hapus Koleksi (referensi TIDAK ikut terhapus — sesuai perilaku DB asli)
        if let Some((cid, cname)) = self.delete_collection_confirm.clone() {
            let mut is_open = true;
            let mut do_del = false;
            let mut do_cancel = false;
            egui::Window::new(tr(lang, "Konfirmasi Hapus Koleksi"))
                .id(egui::Id::unique("win_confirm_delete_col"))
                .title_bar(false)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .constrain_to(crate::widgets::modal_bounds(ctx))
                .resizable(false)
                .fixed_size(egui::vec2(420.0, 195.0))
                .frame(crate::widgets::modal_window_frame(&pal))
                .show(ctx, |ui| {
                    crate::widgets::dialog_header(
                        ui,
                        &pal,
                        tr(lang, "Konfirmasi Hapus Koleksi"),
                        &mut is_open,
                    );
                    crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("{} '{cname}'?", tr(lang, "Hapus koleksi")))
                                .size(13.5)
                                .strong()
                                .color(pal.text_main),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            Label::new(
                                RichText::new(tr(
                                    lang,
                                    "Referensi di dalamnya TIDAK akan dihapus — seluruh item tetap aman di pustaka (buka 'Semua Referensi' untuk melihatnya). Subkoleksi di bawahnya otomatis naik satu tingkat.",
                                ))
                                .size(12.0)
                                .color(pal.text_main),
                            )
                            .wrap()
                            .sense(egui::Sense::hover()),
                        );
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if danger_button(
                                ui,
                                &pal,
                                tr(lang, "Ya, Hapus Koleksi Saja"),
                                true,
                            )
                            .clicked()
                            {
                                do_del = true;
                            }
                            if ui.button(tr(lang, "Batal")).clicked() {
                                do_cancel = true;
                            }
                        });
                    });
                });
            if do_del {
                self.execute_delete_collection(&cid);
            } else if do_cancel || !is_open {
                self.delete_collection_confirm = None;
            }
        }
    }

    pub(crate) fn show_confirm_dialogs(&mut self, ctx: &egui::Context) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);

        if self.empty_trash_confirm_open {
            let mut is_open = true;
            let mut do_empty = false;
            let mut do_cancel = false;
            egui::Window::new(tr(lang, "Konfirmasi Kosongkan Sampah"))
                .id(egui::Id::unique("win_empty_trash"))
                .title_bar(false)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .constrain_to(crate::widgets::modal_bounds(ctx))
                .resizable(false)
                .fixed_size(egui::vec2(420.0, 175.0))
                .frame(crate::widgets::modal_window_frame(&pal))
                .show(ctx, |ui| {
                    crate::widgets::dialog_header(
                        ui,
                        &pal,
                        tr(lang, "Konfirmasi Kosongkan Sampah"),
                        &mut is_open,
                    );
                    crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                        ui.add(
                            Label::new(
                                RichText::new(format!(
                                    "{} {} {}?",
                                    tr(lang, "Hapus permanen"),
                                    self.trash_count,
                                    tr(lang, "item di Sampah")
                                ))
                                .size(13.0)
                                .strong()
                                .color(pal.unresolved),
                            )
                            .wrap()
                            .sense(egui::Sense::hover()),
                        );
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Tindakan ini permanen dan tidak dapat dibatalkan.",
                            ))
                            .size(12.0)
                            .color(pal.text_secondary),
                        );
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if danger_button(ui, &pal, tr(lang, "Kosongkan Sampah Permanen"), true)
                                .clicked()
                            {
                                do_empty = true;
                            }
                            if ui.button(tr(lang, "Batal")).clicked() {
                                do_cancel = true;
                            }
                        });
                    });
                });
            if do_empty {
                self.empty_trash_now();
            } else if do_cancel || !is_open {
                self.empty_trash_confirm_open = false;
            }
        }

        if !self.confirm_perm_delete_ids.is_empty() {
            let n = self.confirm_perm_delete_ids.len();
            let mut is_open = true;
            let mut do_del = false;
            let mut do_cancel = false;
            egui::Window::new(tr(lang, "Konfirmasi Hapus Permanen"))
                .id(egui::Id::unique("win_perm_delete"))
                .title_bar(false)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .constrain_to(crate::widgets::modal_bounds(ctx))
                .resizable(false)
                .fixed_size(egui::vec2(420.0, 175.0))
                .frame(crate::widgets::modal_window_frame(&pal))
                .show(ctx, |ui| {
                    crate::widgets::dialog_header(
                        ui,
                        &pal,
                        tr(lang, "Konfirmasi Hapus Permanen"),
                        &mut is_open,
                    );
                    crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {n} {}?",
                                tr(lang, "Hapus permanen"),
                                tr(lang, "referensi terpilih dari database")
                            ))
                            .size(13.0)
                            .strong()
                            .color(pal.unresolved),
                        );
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Referensi ini tidak akan dipindah ke Sampah — langsung dihapus permanen.",
                            ))
                            .size(12.0)
                            .color(pal.text_secondary),
                        );
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if danger_button(ui, &pal, tr(lang, "Hapus Permanen"), true).clicked() {
                                do_del = true;
                            }
                            if ui.button(tr(lang, "Batal")).clicked() {
                                do_cancel = true;
                            }
                        });
                    });
                });
            if do_del {
                let ids = self.confirm_perm_delete_ids.clone();
                self.permanently_delete_ids(&ids);
                self.confirm_perm_delete_ids.clear();
            } else if do_cancel || !is_open {
                self.confirm_perm_delete_ids.clear();
            }
        }
    }

    pub(crate) fn show_about_and_shortcuts(&mut self, ctx: &egui::Context) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);

        if self.about_open {
            let mut is_open = self.about_open;
            let mut close_btn = false;
            egui::Window::new(tr(lang, "Tentang SitasiRS"))
                .id(egui::Id::unique("win_about_sitasirs"))
                .title_bar(false)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fixed_size(egui::vec2(460.0, 290.0))
                .frame(crate::widgets::modal_window_frame(&pal))
                .show(ctx, |ui| {
                    crate::widgets::dialog_header(
                        ui,
                        &pal,
                        tr(lang, "Tentang SitasiRS"),
                        &mut is_open,
                    );
                    crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(40.0, 40.0), egui::Sense::hover());
                            crate::icons::paint_icon(
                                ui.painter(),
                                rect,
                                crate::icons::IconKind::Library,
                                pal.accent,
                            );
                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(concat!(
                                        "SitasiRS ",
                                        env!("CARGO_PKG_VERSION")
                                    ))
                                    .size(19.0)
                                    .strong()
                                    .color(pal.text_main),
                                );
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "Manajemen referensi & sitasi akademik untuk Windows.",
                                    ))
                                    .size(12.0)
                                    .color(pal.text_secondary),
                                );
                            });
                        });
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Simpan pustaka di perangkat Anda dengan pencarian cepat, pratinjau sitasi standar, lampiran PDF, dan integrasi Microsoft Word.",
                            ))
                            .size(12.0)
                            .color(pal.text_main),
                        );
                        ui.add_space(6.0);
                        let mode_txt = if self.is_portable {
                            tr(
                                lang,
                                "Mode portabel aktif — seluruh data tersimpan di folder aplikasi.",
                            )
                        } else {
                            tr(
                                lang,
                                "Mode standar — data tersimpan di folder aplikasi pengguna.",
                            )
                        };
                        ui.label(RichText::new(mode_txt).size(11.5).color(pal.accent));
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                tr(lang, "Folder data"),
                                self.data_root.display()
                            ))
                            .size(11.0)
                            .color(pal.text_secondary),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr(lang, "Lisensi MIT OR Apache-2.0  •"))
                                    .size(11.5)
                                    .color(pal.text_secondary),
                            );
                            ui.hyperlink_to(
                                "GitHub SitasiRS",
                                "https://github.com/akunaiku2-ux/Sitasi-RS",
                            );
                        });
                        ui.add_space(14.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::widgets::primary_button(ui, &pal, tr(lang, "Tutup"), true)
                                .clicked()
                            {
                                close_btn = true;
                            }
                        });
                    });
                });
            self.about_open = is_open && !close_btn;
        }

        if self.shortcuts_open {
            let mut is_open = self.shortcuts_open;
            let mut close_btn = false;
            egui::Window::new(tr(lang, "Pintasan Keyboard & Tips"))
                .id(egui::Id::unique("win_shortcuts_list"))
                .title_bar(false)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .default_width(520.0)
                .frame(crate::widgets::modal_window_frame(&pal))
                .show(ctx, |ui| {
                    crate::widgets::dialog_header(
                        ui,
                        &pal,
                        tr(lang, "Pintasan Keyboard & Tips"),
                        &mut is_open,
                    );
                    crate::widgets::modal_body_frame(&pal).show(ui, |ui| {
                        let rows: &[(&str, &str)] = &[
                            ("Ctrl+F / Ctrl+K", "Fokus ke kolom pencarian cepat"),
                            ("Ctrl+N / Ctrl+Shift+A", "Buka dialog Quick Add (DOI / PMID / Judul)"),
                            ("Ctrl+Shift+M", "Buka formulir Tambah Item Manual"),
                            ("Ctrl+Shift+C", "Salin sitasi referensi terpilih ke clipboard"),
                            ("Ctrl+,", "Buka Pengaturan Aplikasi"),
                            ("Ctrl+Z / Ctrl+Y", "Urungkan (Undo) / Ulangi (Redo)"),
                            ("Panah Atas / Bawah", "Pindahkan pilihan item di tabel"),
                            ("Enter", "Buka tab Detail & Edit untuk referensi terpilih"),
                            ("Delete", "Pindah ke Sampah"),
                            ("F5", "Segarkan daftar pustaka"),
                            ("Esc", "Bersihkan pencarian / tutup dialog"),
                            ("Ctrl+Q", "Keluar sepenuhnya dari aplikasi"),
                            ("← / → / PgUp / PgDn", "Navigasi halaman di Pembaca PDF"),
                            ("Ctrl+= / Ctrl+- / Ctrl+0", "Perbesar / perkecil / reset zoom PDF"),
                            (
                                "Ctrl+Shift+= / Ctrl+Shift+- / Ctrl+Shift+0",
                                "Perbesar / perkecil / reset ukuran teks antarmuka",
                            ),
                            ("Ctrl+1 / Ctrl+2 / Ctrl+3", "Tab panel kanan: Detail & Edit / Pratinjau / Catatan"),
                        ];
                        for (keys, desc) in rows {
                            ui.horizontal(|ui| {
                                let sz = Vec2::new(178.0, 21.0);
                                let (rect, _) = ui.allocate_exact_size(sz, egui::Sense::hover());
                                ui.painter().text(
                                    egui::Pos2::new(rect.left(), rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    crate::widgets::platform_shortcut(keys),
                                    FontId::monospace(11.5),
                                    pal.accent,
                                );
                                ui.label(
                                    RichText::new(tr(lang, desc))
                                        .size(12.0)
                                        .color(pal.text_main),
                                );
                            });
                        }
                        ui.add_space(6.0);
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                tr(lang, "Pintasan Microsoft Word"),
                                self.hotkey_info
                            ))
                            .size(11.0)
                            .color(pal.text_secondary),
                        );
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Seret berkas .pdf, .bib, atau .ris langsung ke jendela untuk mengimpor.",
                            ))
                            .size(11.0)
                            .color(pal.text_secondary),
                        );
                        ui.add_space(8.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(tr(lang, "Tutup")).clicked() {
                                close_btn = true;
                            }
                        });
                    });
                });
            self.shortcuts_open = is_open && !close_btn;
        }
    }
}
