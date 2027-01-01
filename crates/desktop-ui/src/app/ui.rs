//! Shell UI: `ui_contents` (satu frame penuh) serta zoom UI.

use super::*;

impl SitasiRsApp {
    /// Menggambar seluruh isi jendela utama (title bar, menu, toolbar, 3 panel, dialog modal,
    /// overlay drag-and-drop, resize handle, dan toast) ke `ui` root viewport.
    ///
    /// Dipisahkan dari `eframe::App::ui` supaya test integrasi dapat menjalankan frame UI lengkap
    /// pada `egui::Context` headless (`ctx.run_ui`) tanpa membuka jendela OS maupun membuat
    /// `eframe::Frame` yang konstruktornya tidak publik.
    pub(crate) fn ui_contents(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.applied_theme != Some(self.cfg.theme) {
            crate::theme::apply_theme(&ctx, self.cfg.theme);
            self.applied_theme = Some(self.cfg.theme);
        }

        if self.tray.take_quit_requested() {
            self.request_quit(&ctx);
        }
        if self.tray.poll_restored() && (self.hidden_to_tray || !self.picker_open) {
            self.restore_from_tray(&ctx);
        }
        if self
            .external_focus_flag
            .as_ref()
            .is_some_and(|f| f.swap(false, std::sync::atomic::Ordering::AcqRel))
        {
            self.restore_from_tray(&ctx);
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        let mut hotkey_triggered = false;
        while self.hotkey_rx.try_recv().is_ok() {
            hotkey_triggered = true;
        }
        if hotkey_triggered {
            self.restore_from_tray(&ctx);
            self.open_quick_picker();
        }
        if self.picker_open != self.picker_level_synced {
            let lvl = if self.picker_open {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(lvl));
            self.picker_level_synced = self.picker_open;
            ctx.request_repaint();
        }

        // Pesan status tidak boleh bertahan selamanya: catat waktu perubahan lalu buang
        // setelah 12 detik agar status bar tidak menampilkan keadaan lama (audit U-P2-03).
        if self.status_message != self.status_message_seen {
            self.status_message_seen.clone_from(&self.status_message);
            self.status_message_at = std::time::Instant::now();
        } else if !self.status_message.is_empty()
            && self.status_message_at.elapsed().as_secs_f32() > 12.0
        {
            self.status_message.clear();
            self.status_message_seen.clear();
        }

        self.handle_worker_events();
        self.poll_auto_sync();
        if self.sync_in_flight {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
        if self.filter_dirty {
            self.recompute_visible();
        }

        self.pump_pdf_import_queue();
        self.handle_keyboard_shortcuts(&ctx);

        // Pengaturan `minimize_to_tray`: saat jendela diminta ditutup (tombol X / klik tutup jendela OS),
        // batalkan penutupan aplikasi, pasang ikon baki sistem, lalu sembunyikan jendela secara nyata.
        // Bila ikon baki gagal dibuat, jendela diminimalkan ke taskbar agar aplikasi tidak pernah "hilang" tanpa kendali.
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.force_quit || !self.cfg.minimize_to_tray {
                self.tray.remove_tray_icon();
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.hide_to_tray(&ctx);
            }
        }

        let pal = crate::theme::palette_for(self.cfg.theme);

        egui::Panel::top("sitasi_titlebar")
            .resizable(false)
            .exact_size(crate::widgets::TITLE_BAR_HEIGHT)
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(0, 0)),
            )
            .show(ui, |ui| {
                self.ui_title_bar(ui);
            });

        egui::Panel::bottom("sitasi_status_bar")
            .resizable(false)
            .exact_size(28.0)
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(ui, |ui| {
                self.ui_status_bar(ui);
            });

        egui::Panel::left("sitasi_activity_rail")
            .resizable(false)
            .exact_size(52.0)
            .frame(
                egui::Frame::NONE
                    .fill(crate::widgets::mix_color(
                        pal.bg_sidebar,
                        pal.text_main,
                        0.03,
                    ))
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(4, 6)),
            )
            .show(ui, |ui| {
                self.ui_activity_rail(ui);
            });

        egui::Panel::top("sitasi_main_toolbar")
            .resizable(false)
            .exact_size(44.0)
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_main)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                self.ui_main_toolbar(ui);
            });

        // Strip progres hanya muncul saat ada pekerjaan panjang, sehingga tidak memakan ruang
        // ketika idle (audit U-P1-04).
        if self.ada_pekerjaan_panjang() {
            egui::Panel::top("sitasi_progress_strip")
                .resizable(false)
                .exact_size(26.0)
                .frame(
                    egui::Frame::NONE
                        .fill(pal.bg_main)
                        .stroke(egui::Stroke::new(1.0, pal.border))
                        .inner_margin(egui::Margin::symmetric(12, 3)),
                )
                .show(ui, |ui| {
                    self.ui_progress_strip(ui);
                });
        }

        let mut left_open = self.show_left_panel;
        let _ = egui::Panel::left("sitasi_left_nav")
            .default_size(238.0)
            .min_size(185.0)
            .max_size(400.0)
            .resizable(true)
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(8, 6)),
            )
            .show_collapsible(ui, &mut left_open, |ui| {
                self.ui_left_nav(ui);
            });
        self.show_left_panel = left_open;

        // Di bawah 1180 px (mis. 1366×768 dengan kedua panel), panel detail ditutup otomatis
        // agar tabel tengah tidak meluap tanpa jalan gulir (audit U-P2-14, opsi b+c).
        let layar_sempit = ui.available_width() + 238.0 < 1180.0;
        if self.show_right_panel && !layar_sempit {
            let mut right_open = true;
            let _ = egui::Panel::right("sitasi_right_detail")
                .default_size(368.0)
                .min_size(300.0)
                .max_size(600.0)
                .resizable(true)
                .frame(
                    egui::Frame::NONE
                        .fill(pal.bg_main)
                        .stroke(egui::Stroke::new(1.0, pal.border))
                        .inner_margin(egui::Margin::symmetric(12, 8)),
                )
                .show_collapsible(ui, &mut right_open, |ui| {
                    self.ui_right_panel(ui);
                });
            if !right_open {
                self.show_right_panel = false;
            }
        }

        egui::CentralPanel::default_margins()
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_main)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                self.ui_center_panel(ui);
            });

        // Latar modal: menangkap seluruh klik di luar dialog sehingga tabel/panel di belakangnya
        // tidak dapat berubah tanpa sengaja (audit U-P1-07).
        if self.any_modal_open() {
            let layar = ctx.viewport_rect();
            egui::Area::new(egui::Id::unique("sitasi_modal_backdrop"))
                .order(egui::Order::Middle)
                .fixed_pos(layar.min)
                .show(&ctx, |ui| {
                    let (rect, _) = ui.allocate_exact_size(layar.size(), egui::Sense::click());
                    ui.painter()
                        .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(48));
                });
        }

        self.update_file_drop_overlay(&ctx);
        self.show_manual_add_window(&ctx);
        self.show_quick_picker_window(&ctx);
        self.show_pdf_reader_window(&ctx);
        self.show_verify_window(&ctx);
        self.show_merger_window(&ctx);
        self.show_tools_window(&ctx);
        self.show_settings_window(&ctx);
        self.show_quick_add_window(&ctx);
        self.show_collection_dialogs(&ctx);
        self.show_smart_folder_dialog(&ctx);
        self.show_confirm_dialogs(&ctx);
        self.show_about_and_shortcuts(&ctx);
        self.show_command_palette(&ctx);
        self.show_window_resize_handles(ui);
        self.render_toast(&ctx);
    }

    /// Memperbesar/memperkecil seluruh antarmuka (termasuk teks) dalam rentang 80%–160%.
    ///
    /// Memakai `pixels_per_point` sehingga ukuran ikon, jarak, dan teks ikut menyesuaikan —
    /// sebelumnya tidak ada cara memperbesar teks antarmuka selain zoom OS (audit U-P2-09).
    pub(crate) fn adjust_ui_zoom(&mut self, ctx: &egui::Context, delta: f32) {
        let next = (ctx.pixels_per_point() + delta).clamp(0.8, 1.6);
        ctx.set_pixels_per_point(next);
        let persen = (next * 100.0).round() as i32;
        self.show_toast(format!(
            "{} {persen}%",
            tr(self.cfg.language, "Perbesaran antarmuka:")
        ));
    }

    /// Mengembalikan perbesaran antarmuka ke 100%.
    pub(crate) fn reset_ui_zoom(&mut self, ctx: &egui::Context) {
        ctx.set_pixels_per_point(1.0);
        self.show_toast(
            tr(
                self.cfg.language,
                "Perbesaran antarmuka dikembalikan ke 100%.",
            )
            .to_string(),
        );
    }
}
