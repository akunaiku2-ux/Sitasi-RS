//! Dialog kecil pendukung fitur menu bar, toolbar, dan sidebar:
//! Quick Add (DOI/PMID/Judul dengan pilihan koleksi tujuan eksplisit), dialog koleksi (baru, ganti nama,
//! konfirmasi hapus yang menegaskan referensi tidak ikut terhapus), konfirmasi Sampah, Tentang, dan Pintasan.

use egui::{Color32, FontId, Key, Label, RichText, Vec2};

use crate::app::SitasiRsApp;
use crate::logic::collection_breadcrumb;
use crate::theme::palette_for;
use crate::widgets::label_tool_button;

impl SitasiRsApp {
    pub(crate) fn show_quick_add_window(&mut self, ctx: &egui::Context) {
        if !self.quick_add_dialog_open {
            return;
        }
        let pal = palette_for(self.cfg.theme);
        let mut is_open = self.quick_add_dialog_open;
        let mut do_submit = false;
        let mut do_cancel_qa = false;

        egui::Window::new("Tambah Referensi Cepat (Quick Add)")
            .id(egui::Id::unique("win_quick_add_entry"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_width(490.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(
                        "Ambil metadata lengkap otomatis dari Crossref / DataCite / PubMed / OpenAlex.",
                    )
                    .size(12.0)
                    .color(pal.text_secondary),
                );
                ui.add_space(6.0);
                ui.label(RichText::new("DOI, URL DOI, PMID, atau judul artikel:").strong());
                let input = ui.add(
                    egui::TextEdit::singleline(&mut self.quick_add_input)
                        .hint_text(
                            "Contoh: https://doi.org/10.1093/jopart/muag033 atau judul lengkap artikel",
                        )
                        .desired_width(ui.available_width()),
                );
                if self.focus_quick_add_requested {
                    input.request_focus();
                    self.focus_quick_add_requested = false;
                }
                let enter_pressed =
                    ui.input(|i| i.key_pressed(Key::Enter)) && input.has_focus();
                if enter_pressed && !self.quick_add_input.trim().is_empty() {
                    do_submit = true;
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label("Koleksi tujuan:");
                    let cur_label = match &self.quick_add_target_col {
                        Some(cid) => self
                            .collections
                            .iter()
                            .find(|c| &c.id == cid)
                            .map(|c| c.name.clone())
                            .unwrap_or_else(|| "Koleksi aktif".to_string()),
                        None => "Otomatis (koleksi aktif, jika ada)".to_string(),
                    };
                    egui::ComboBox::from_id_salt("quick_add_modal_target_col")
                        .width(245.0)
                        .selected_text(RichText::new(cur_label).size(12.0))
                        .show_ui(ui, |ui| {
                            ui.set_min_width(260.0);
                            if ui
                                .selectable_label(self.quick_add_target_col.is_none(), "Otomatis")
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
                    RichText::new(
                        "Setelah tersimpan, filter lama dibersihkan dan item baru langsung dibuka & disorot.",
                    )
                    .size(11.0)
                    .color(pal.text_secondary),
                );

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let can = !self.quick_add_input.trim().is_empty();
                    if label_tool_button(
                        ui,
                        &pal,
                        crate::icons::IconKind::Globe,
                        "Ambil & Tambahkan",
                        can,
                        true,
                    )
                    .clicked()
                    {
                        do_submit = true;
                    }
                    if ui.button("Batal").clicked() {
                        do_cancel_qa = true;
                    }
                });
            });

        if do_cancel_qa {
            is_open = false;
        }
        self.quick_add_dialog_open = is_open;
        if do_submit {
            self.submit_quick_add();
            self.quick_add_dialog_open = false;
        }
    }

    pub(crate) fn show_collection_dialogs(&mut self, ctx: &egui::Context) {
        let pal = palette_for(self.cfg.theme);

        // 1) Dialog Koleksi Baru
        if self.new_collection_dialog_open {
            let mut is_open = true;
            let mut do_create = false;
            let mut do_cancel_new = false;
            egui::Window::new("Koleksi Baru")
                .id(egui::Id::unique("win_new_collection"))
                .open(&mut is_open)
                .collapsible(false)
                .resizable(false)
                .default_width(370.0)
                .show(ctx, |ui| {
                    if let Some(pid) = &self.new_collection_parent {
                        let bc = collection_breadcrumb(&self.collections, pid);
                        ui.label(
                            RichText::new(format!("Subkoleksi di dalam: {bc}"))
                                .size(12.0)
                                .color(pal.accent),
                        );
                    }
                    ui.label("Nama koleksi:");
                    let te = ui.add(
                        egui::TextEdit::singleline(&mut self.new_collection_name)
                            .desired_width(ui.available_width()),
                    );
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
                            "Buat Koleksi",
                            can,
                            true,
                        )
                        .clicked()
                        {
                            do_create = true;
                        }
                        if ui.button("Batal").clicked() {
                            do_cancel_new = true;
                        }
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
            egui::Window::new("Ganti Nama Koleksi")
                .id(egui::Id::unique("win_rename_collection"))
                .open(&mut is_open)
                .collapsible(false)
                .resizable(false)
                .default_width(350.0)
                .show(ctx, |ui| {
                    ui.label("Nama koleksi baru:");
                    let te = ui.add(
                        egui::TextEdit::singleline(&mut self.rename_collection_input)
                            .desired_width(ui.available_width()),
                    );
                    if te.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        do_ren = true;
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        let can = !self.rename_collection_input.trim().is_empty();
                        if label_tool_button(
                            ui,
                            &pal,
                            crate::icons::IconKind::Check,
                            "Simpan Nama",
                            can,
                            true,
                        )
                        .clicked()
                        {
                            do_ren = true;
                        }
                        if ui.button("Batal").clicked() {
                            do_cancel_ren = true;
                        }
                    });
                });
            if do_cancel_ren {
                is_open = false;
            }
            if do_ren {
                self.commit_rename_collection();
            }
            self.rename_collection_open = self.rename_collection_open && is_open;
            if !self.rename_collection_open {
                self.rename_collection_id = None;
            }
        }

        // 3) Konfirmasi Hapus Koleksi (referensi TIDAK ikut terhapus — sesuai perilaku DB asli)
        if let Some((cid, cname)) = self.delete_collection_confirm.clone() {
            let mut do_del = false;
            let mut do_cancel = false;
            egui::Window::new("Konfirmasi Hapus Koleksi")
                .id(egui::Id::unique("win_confirm_delete_col"))
                .collapsible(false)
                .resizable(false)
                .default_width(410.0)
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(format!("Hapus koleksi '{cname}'?"))
                            .size(13.5)
                            .strong()
                            .color(pal.text_main),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        Label::new(
                            RichText::new(
                                "Referensi di dalamnya TIDAK akan dihapus — seluruh item tetap aman di pustaka (buka 'Semua Referensi' untuk melihatnya). Subkoleksi di bawahnya otomatis naik satu tingkat.",
                            )
                            .size(12.0)
                            .color(pal.text_main),
                        )
                        .wrap()
                        .sense(egui::Sense::hover()),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Ya, Hapus Koleksi Saja")
                                        .color(Color32::WHITE),
                                )
                                .fill(pal.unresolved),
                            )
                            .clicked()
                        {
                            do_del = true;
                        }
                        if ui.button("Batal").clicked() {
                            do_cancel = true;
                        }
                    });
                });
            if do_del {
                self.execute_delete_collection(&cid);
            } else if do_cancel {
                self.delete_collection_confirm = None;
            }
        }
    }

    pub(crate) fn show_confirm_dialogs(&mut self, ctx: &egui::Context) {
        let pal = palette_for(self.cfg.theme);

        if self.empty_trash_confirm_open {
            let mut do_empty = false;
            let mut do_cancel = false;
            egui::Window::new("Konfirmasi Kosongkan Sampah")
                .id(egui::Id::unique("win_empty_trash"))
                .collapsible(false)
                .resizable(false)
                .default_width(410.0)
                .show(ctx, |ui| {
                    ui.add(
                        Label::new(
                            RichText::new(format!(
                                "Hapus permanen {} item di Sampah?",
                                self.trash_count
                            ))
                            .size(13.0)
                            .strong()
                            .color(pal.unresolved),
                        )
                        .wrap()
                        .sense(egui::Sense::hover()),
                    );
                    ui.label(
                        RichText::new("Tindakan ini permanen dan tidak dapat di-Undo.")
                            .size(12.0)
                            .color(pal.text_secondary),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Kosongkan Sampah Permanen")
                                        .color(Color32::WHITE),
                                )
                                .fill(pal.unresolved),
                            )
                            .clicked()
                        {
                            do_empty = true;
                        }
                        if ui.button("Batal").clicked() {
                            do_cancel = true;
                        }
                    });
                });
            if do_empty {
                self.empty_trash_now();
            } else if do_cancel {
                self.empty_trash_confirm_open = false;
            }
        }

        if !self.confirm_perm_delete_ids.is_empty() {
            let n = self.confirm_perm_delete_ids.len();
            let mut do_del = false;
            let mut do_cancel = false;
            egui::Window::new("Konfirmasi Hapus Permanen")
                .id(egui::Id::unique("win_perm_delete"))
                .collapsible(false)
                .resizable(false)
                .default_width(410.0)
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(format!(
                            "Hapus permanen {n} referensi terpilih dari database?"
                        ))
                        .size(13.0)
                        .strong()
                        .color(pal.unresolved),
                    );
                    ui.label(
                        RichText::new(
                            "Referensi ini tidak akan dipindah ke Sampah — langsung dihapus permanen.",
                        )
                        .size(12.0)
                        .color(pal.text_secondary),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Hapus Permanen").color(Color32::WHITE),
                                )
                                .fill(pal.unresolved),
                            )
                            .clicked()
                        {
                            do_del = true;
                        }
                        if ui.button("Batal").clicked() {
                            do_cancel = true;
                        }
                    });
                });
            if do_del {
                let ids = self.confirm_perm_delete_ids.clone();
                self.permanently_delete_ids(&ids);
                self.confirm_perm_delete_ids.clear();
            } else if do_cancel {
                self.confirm_perm_delete_ids.clear();
            }
        }
    }

    pub(crate) fn show_about_and_shortcuts(&mut self, ctx: &egui::Context) {
        let pal = palette_for(self.cfg.theme);

        if self.about_open {
            let mut is_open = self.about_open;
            let mut close_btn = false;
            egui::Window::new("Tentang SitasiRS")
                .id(egui::Id::unique("win_about_sitasirs"))
                .open(&mut is_open)
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(38.0, 38.0), egui::Sense::hover());
                        crate::icons::paint_icon(
                            ui.painter(),
                            rect,
                            crate::icons::IconKind::Library,
                            pal.accent,
                        );
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(concat!(
                                    "SitasiRS ",
                                    env!("CARGO_PKG_VERSION")
                                ))
                                .size(20.0)
                                .strong()
                                .color(pal.text_main),
                            );
                            ui.label(
                                RichText::new(
                                    "Manajemen referensi & sitasi akademik — 100% kode Rust.",
                                )
                                .size(12.0)
                                .color(pal.text_secondary),
                            );
                        });
                    });
                    ui.separator();
                    ui.label("Antarmuka native egui/eframe — tanpa Electron, tanpa WebView, tanpa CDN ikon.");
                    ui.label("Penyimpanan lokal SQLite (FTS5), format sitasi CSL, lampiran PDF lokal & pembaca PDF bawaan.");
                    let mode_txt = if self.is_portable {
                        "Mode Portabel aktif: seluruh basis data, PDF, pengaturan, dan cache tersimpan di folder aplikasi."
                    } else {
                        "Mode standar OS: data pustaka tersimpan di folder data aplikasi pengguna."
                    };
                    ui.label(RichText::new(mode_txt).size(11.5).color(pal.accent));
                    ui.label(
                        RichText::new(format!("Lokasi folder data: {}", self.data_root.display()))
                            .size(11.0)
                            .color(pal.text_secondary),
                    );
                    ui.label("Lisensi: MIT OR Apache-2.0");
                    ui.hyperlink_to(
                        "Repositori GitHub SitasiRS",
                        "https://github.com/akunaiku2-ux/Sitasi-RS",
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(
                            "Catatan verifikasi (jujur): kompilasi, unit test, clippy, dan smoke test CLI dijalankan di CI GitHub Actions. Verifikasi visual interaktif antarmuka dan integrasi Microsoft Word nyata tetap membutuhkan uji manual pengguna (needs-manual-uat).",
                        )
                        .size(11.0)
                        .color(pal.text_secondary),
                    );
                    ui.add_space(8.0);
                    if ui.button("Tutup").clicked() {
                        close_btn = true;
                    }
                });
            self.about_open = is_open && !close_btn;
        }

        if self.shortcuts_open {
            let mut is_open = self.shortcuts_open;
            let mut close_btn = false;
            egui::Window::new("Pintasan Keyboard & Tips")
                .id(egui::Id::unique("win_shortcuts_list"))
                .open(&mut is_open)
                .collapsible(false)
                .resizable(true)
                .default_width(540.0)
                .show(ctx, |ui| {
                    let rows: &[(&str, &str)] = &[
                        ("Ctrl+F", "Fokus ke kolom pencarian cepat"),
                        ("Ctrl+Shift+A", "Buka dialog Quick Add (DOI / PMID / Judul)"),
                        ("Ctrl+Shift+M", "Buka formulir Tambah Item Manual"),
                        ("Ctrl+Shift+C", "Salin sitasi referensi terpilih ke clipboard"),
                        ("Ctrl+Z / Ctrl+Y", "Urungkan (Undo) / Ulangi (Redo) — saat tidak mengetik"),
                        ("Ctrl+Shift+Z", "Ulangi (Redo) alternatif"),
                        ("Panah Atas / Bawah", "Pindahkan pilihan item ke atas / bawah di tabel"),
                        ("Enter", "Buka tab Detail & Edit untuk referensi terpilih"),
                        ("Delete", "Pindah ke Sampah (atau konfirmasi hapus permanen di Sampah)"),
                        ("F5", "Segarkan daftar pustaka & hitung ulang"),
                        ("Esc", "Bersihkan pencarian (atau tutup dialog kecil ini)"),
                    ];
                    for (keys, desc) in rows {
                        ui.horizontal(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(138.0, 21.0), egui::Sense::hover());
                            ui.painter().text(
                                egui::Pos2::new(rect.left(), rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                *keys,
                                FontId::monospace(12.0),
                                pal.accent,
                            );
                            ui.label(RichText::new(*desc).size(12.0).color(pal.text_main));
                        });
                    }
                    ui.separator();
                    ui.label(
                        RichText::new(format!("Info Word Bridge: {}", self.hotkey_info))
                            .size(11.5)
                            .color(pal.text_secondary),
                    );
                    ui.label(
                        RichText::new("Tips: seret file .pdf, .bib, atau .ris langsung dari File Explorer ke jendela SitasiRS.")
                            .size(11.0)
                            .color(pal.text_secondary),
                    );
                    ui.add_space(6.0);
                    if ui.button("Tutup").clicked() {
                        close_btn = true;
                    }
                });
            self.shortcuts_open = is_open && !close_btn;
        }
    }
}
