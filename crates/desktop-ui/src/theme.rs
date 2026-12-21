//! Token warna yang nyaman di mata dengan kontras WCAG AA ≥ 4.5:1 di seluruh tema.

use egui::{Color32, FontId, Margin, Stroke, TextStyle, vec2};
use sitasirs_core_model::Theme as CoreTheme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppPalette {
    pub bg_main: Color32,
    pub bg_sidebar: Color32,
    pub border: Color32,
    pub row_hover: Color32,
    pub text_main: Color32,
    pub text_secondary: Color32,
    pub accent: Color32,
    pub verified: Color32,
    pub needs_review: Color32,
    pub unresolved: Color32,
}

pub fn hex_color(hex: u32) -> Color32 {
    let r = ((hex >> 16) & 0xFF) as u8;
    let g = ((hex >> 8) & 0xFF) as u8;
    let b = (hex & 0xFF) as u8;
    Color32::from_rgb(r, g, b)
}

pub fn palette_for(theme: CoreTheme) -> AppPalette {
    match theme {
        CoreTheme::Light => AppPalette {
            bg_main: hex_color(0xFCFCFD),
            bg_sidebar: hex_color(0xF2F4F7),
            border: hex_color(0xDFE3E8),
            row_hover: hex_color(0xE9EEF5),
            text_main: hex_color(0x1E232A),
            text_secondary: hex_color(0x565F6D),
            accent: hex_color(0x255A96),
            verified: hex_color(0x1D7A4C),
            needs_review: hex_color(0x9E5D00),
            unresolved: hex_color(0xB42318),
        },
        CoreTheme::Dark => AppPalette {
            bg_main: hex_color(0x1A1C20),
            bg_sidebar: hex_color(0x22252B),
            border: hex_color(0x32363F),
            row_hover: hex_color(0x2A2E37),
            text_main: hex_color(0xDCE0E6),
            text_secondary: hex_color(0x949CA9),
            accent: hex_color(0x6EA0DB),
            verified: hex_color(0x55B480),
            needs_review: hex_color(0xDCA052),
            unresolved: hex_color(0xE07268),
        },
        CoreTheme::Sepia => AppPalette {
            bg_main: hex_color(0xF7F3E8),
            bg_sidebar: hex_color(0xECE5D5),
            border: hex_color(0xD8CEB8),
            row_hover: hex_color(0xE4DAC4),
            text_main: hex_color(0x2C251D),
            text_secondary: hex_color(0x645849),
            accent: hex_color(0x2C5B84),
            verified: hex_color(0x236B42),
            needs_review: hex_color(0x915400),
            unresolved: hex_color(0xA12A20),
        },
    }
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let k = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * k).round() as u8;
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}

fn build_visuals_for(theme: CoreTheme) -> egui::Visuals {
    let p = palette_for(theme);
    let is_dark = matches!(theme, CoreTheme::Dark);
    let mut visuals = if is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = p.bg_main;
    visuals.window_fill = p.bg_main;
    visuals.faint_bg_color = p.bg_sidebar;

    // Permukaan tombol & isian dibedakan dengan jelas dari latar window (`bg_main`) maupun kartu (`bg_sidebar`):
    // - Light/Sepia: isian input cerah (putih/kertas terang) dengan border kontrol jelas;
    // - Dark: isian & tombol sedikit lebih terang dari latar sehingga tidak menyatu dengan panel gelap.
    let input_bg = if is_dark {
        blend(p.bg_main, p.text_main, 0.06)
    } else if matches!(theme, CoreTheme::Sepia) {
        hex_color(0xFCF9F2)
    } else {
        Color32::WHITE
    };
    let btn_idle = if is_dark {
        blend(p.bg_main, p.text_main, 0.10)
    } else if matches!(theme, CoreTheme::Sepia) {
        hex_color(0xFFFCF4)
    } else {
        Color32::WHITE
    };
    let ctrl_border = blend(p.border, p.text_secondary, 0.26);

    visuals.extreme_bg_color = input_bg;
    visuals.text_edit_bg_color = Some(input_bg);
    visuals.override_text_color = Some(p.text_main);
    visuals.hyperlink_color = p.accent;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    // Placeholder & teks petunjuk redup tetap memakai token abu tema yang sudah memenuhi kontras WCAG AA.
    visuals.weak_text_color = Some(p.text_secondary);

    for w in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        w.bg_stroke = Stroke::new(1.0, ctrl_border);
        w.fg_stroke.color = p.text_main;
        w.fg_stroke.width = 1.5;
        w.corner_radius = egui::CornerRadius::same(5);
        w.expansion = 0.0;
    }
    // Label non-interaktif tidak ikut diberi kotak tombol.
    visuals.widgets.noninteractive.bg_fill = p.bg_main;
    visuals.widgets.noninteractive.weak_bg_fill = p.bg_main;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);

    // `weak_bg_fill` adalah latar yang benar-benar digambar tombol bawaan egui.
    visuals.widgets.inactive.bg_fill = btn_idle;
    visuals.widgets.inactive.weak_bg_fill = btn_idle;
    visuals.widgets.hovered.bg_fill = p.row_hover;
    visuals.widgets.hovered.weak_bg_fill = p.row_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, blend(p.accent, p.border, 0.35));
    visuals.widgets.active.bg_fill = blend(p.row_hover, p.accent, 0.16);
    visuals.widgets.active.weak_bg_fill = blend(p.row_hover, p.accent, 0.16);
    visuals.widgets.open.bg_fill = p.row_hover;
    visuals.widgets.open.weak_bg_fill = p.row_hover;

    // Pilihan aktif (tema/bahasa pada kontrol lain, item dropdown, menu) jelas berbeda dari tombol biasa.
    visuals.selection.bg_fill = blend(p.bg_main, p.accent, 0.17);
    visuals.selection.stroke = Stroke::new(1.0, p.accent);
    visuals
}

/// Menerapkan palet tema ke `egui::Visuals` (untuk theme Dark dan Light sekaligus) tanpa glow/gradien,
/// serta menetapkan skala tipografi & jarak yang stabil di seluruh resolusi/DPI.
pub fn apply_theme(ctx: &egui::Context, theme: CoreTheme) {
    let dark = matches!(theme, CoreTheme::Dark);
    ctx.set_theme(if dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    ctx.set_visuals_of(egui::Theme::Dark, build_visuals_for(CoreTheme::Dark));
    ctx.set_visuals_of(egui::Theme::Light, build_visuals_for(CoreTheme::Light));
    ctx.set_visuals(build_visuals_for(theme));
    ctx.all_styles_mut(|style| {
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(11.0));
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(12.5));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(12.5));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(12.0));
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(15.0));

        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(10.0, 4.0);
        style.spacing.interact_size = vec2(40.0, 26.0);
        style.spacing.window_margin = Margin::same(12);
        style.spacing.menu_margin = Margin::same(8);
        style.spacing.combo_width = 180.0;
        style.spacing.indent = 16.0;
        style.animation_time = 0.14;
    });
}

pub fn verification_status_label(r: &sitasirs_core_model::Reference) -> &'static str {
    use sitasirs_core_model::VerificationStatus;
    match r.verification_status {
        VerificationStatus::Verified => "Terverifikasi",
        VerificationStatus::NeedsReview => "Perlu Cek",
        VerificationStatus::Unresolved => "Belum Jelas",
    }
}

pub fn verification_color(p: &AppPalette, r: &sitasirs_core_model::Reference) -> Color32 {
    use sitasirs_core_model::VerificationStatus;
    match r.verification_status {
        VerificationStatus::Verified => p.verified,
        VerificationStatus::NeedsReview => p.needs_review,
        VerificationStatus::Unresolved => p.unresolved,
    }
}
