//! Toast status bawah (antre & gambar).

use super::*;

impl SitasiRsApp {
    pub(crate) fn show_toast(&mut self, msg: String) {
        // Bila masih ada toast aktif, antrekan agar pesan baru tidak menghapus pesan lama
        // sebelum terbaca (audit U-P2-04). Antrean dibatasi agar tidak menumpuk tanpa batas.
        if self.toast.is_some() {
            if self.toast_queue.len() < 8 {
                self.toast_queue.push_back(msg);
            }
            return;
        }
        self.toast = Some((msg, std::time::Instant::now()));
    }

    pub(crate) fn render_toast(&mut self, ctx: &egui::Context) {
        let pal = crate::theme::palette_for(self.cfg.theme);
        let Some((msg, started)) = self.toast.clone() else {
            return;
        };
        let lang = self.cfg.language;
        let undo_tersedia = self.db.undo_depth() > 0;
        let mut undo_diminta = false;
        if started.elapsed().as_secs_f32() >= 3.0 {
            // Tampilkan pesan berikutnya di antrean (bila ada) alih-alih diam.
            self.toast = self
                .toast_queue
                .pop_front()
                .map(|next| (next, std::time::Instant::now()));
            return;
        }
        egui::Area::new(egui::Id::unique("sitasi_notification_toast"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -38.0))
            // Area interaktif hanya bila ada tombol aksi, agar toast tanpa aksi tidak
            // menghalangi klik ke status bar di bawahnya (audit U-P2-04).
            .interactable(undo_tersedia)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.5, pal.accent))
                    .corner_radius(6_u8)
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.set_max_width(640.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&msg)
                                        .size(12.5)
                                        .strong()
                                        .color(pal.text_main),
                                )
                                .wrap(),
                            );
                            // Aksi langsung di toast: pengguna tidak harus mencari menu Undo
                            // saat operasi destruktif baru saja terjadi (audit U-P2-04).
                            if undo_tersedia
                                && ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(tr(lang, "Batalkan"))
                                                .size(12.0)
                                                .color(pal.accent),
                                        )
                                        .small(),
                                    )
                                    .clicked()
                            {
                                undo_diminta = true;
                            }
                        });
                    });
            });
        if undo_diminta {
            self.toast = None;
            self.undo_action();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }
}
