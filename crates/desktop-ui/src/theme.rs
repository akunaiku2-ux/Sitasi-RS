//! Token warna persis `docs/MASTER_PROMPT.md` §6.2 (WCAG AA ≥ 4.5:1), tanpa gradien, tanpa glow.

use egui::{Color32, Stroke};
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
            bg_main: hex_color(0xFFFFFF),
            bg_sidebar: hex_color(0xF6F7F9),
            border: hex_color(0xE3E6EC),
            row_hover: hex_color(0xEDF2F8),
            text_main: hex_color(0x17191C),
            text_secondary: hex_color(0x5B6270),
            accent: hex_color(0x1F5D99),
            verified: hex_color(0x1E7A46),
            needs_review: hex_color(0xA86400),
            unresolved: hex_color(0xB42318),
        },
        CoreTheme::Dark => AppPalette {
            bg_main: hex_color(0x15171A),
            bg_sidebar: hex_color(0x1C1F24),
            border: hex_color(0x2B3038),
            row_hover: hex_color(0x242B35),
            text_main: hex_color(0xE8EBF0),
            text_secondary: hex_color(0x9AA3B2),
            accent: hex_color(0x5B9BD5),
            verified: hex_color(0x42B874),
            needs_review: hex_color(0xE09B32),
            unresolved: hex_color(0xF06A5E),
        },
        CoreTheme::Sepia => AppPalette {
            bg_main: hex_color(0xF7F3E8),
            bg_sidebar: hex_color(0xEFE9DA),
            border: hex_color(0xDCD3BF),
            row_hover: hex_color(0xE6DEC9),
            text_main: hex_color(0x2C261F),
            text_secondary: hex_color(0x6B6052),
            accent: hex_color(0x2A5B84),
            verified: hex_color(0x236B40),
            needs_review: hex_color(0x945800),
            unresolved: hex_color(0xA6261C),
        },
    }
}

fn build_visuals_for(theme: CoreTheme) -> egui::Visuals {
    let p = palette_for(theme);
    let mut visuals = if matches!(theme, CoreTheme::Dark) {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = p.bg_main;
    visuals.window_fill = p.bg_main;
    visuals.faint_bg_color = p.bg_sidebar;
    visuals.extreme_bg_color = p.bg_sidebar;
    visuals.override_text_color = Some(p.text_main);
    visuals.hyperlink_color = p.accent;
    visuals.window_stroke = Stroke::new(1.0, p.border);

    for w in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        w.bg_stroke = Stroke::new(1.0, p.border);
        w.fg_stroke.color = p.text_main;
    }
    visuals.widgets.inactive.bg_fill = p.bg_sidebar;
    visuals.widgets.hovered.bg_fill = p.row_hover;
    visuals.widgets.active.bg_fill = p.row_hover;
    visuals.widgets.open.bg_fill = p.row_hover;
    visuals.selection.bg_fill = p.row_hover;
    visuals.selection.stroke.color = p.accent;
    visuals
}

/// Menerapkan palet tema ke `egui::Visuals` (untuk theme Dark dan Light sekaligus) tanpa glow/gradien.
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
}

pub fn verification_status_label(r: &sitasirs_core_model::Reference) -> &'static str {
    use sitasirs_core_model::VerificationStatus;
    match r.verification_status {
        VerificationStatus::Verified => "Verified",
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
