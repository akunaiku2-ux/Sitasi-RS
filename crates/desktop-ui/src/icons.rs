//! Indikator titik status solid sederhana (tanpa emoji, tanpa glow, tanpa bayangan).

use egui::{Color32, Vec2};

pub fn paint_status_dot(ui: &mut egui::Ui, color: Color32, radius: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(radius * 2.0 + 4.0, radius * 2.0 + 4.0),
        egui::Sense::hover(),
    );
    ui.painter().circle_filled(rect.center(), radius, color);
    resp
}
