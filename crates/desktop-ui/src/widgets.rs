//! Komponen widget UI SitasiRS yang konsisten (ikon vektor, hover fade, animasi seleksi halus)
//! dengan kontrol piksel penuh sehingga teks, ikon, dan angka tidak pernah bertumpuk atau terpotong.

use egui::{Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::icons::{IconKind, paint_chevron, paint_icon};
use crate::theme::AppPalette;

/// Campur dua warna secara linear dengan faktor `t` (`0` = `bg`, `1` = `fg`).
pub(crate) fn mix_color(bg: Color32, fg: Color32, t: f32) -> Color32 {
    let k = t.clamp(0.0, 1.0);
    let lerp =
        |a: u8, b: u8| -> u8 { (f32::from(a) + (f32::from(b) - f32::from(a)) * k).round() as u8 };
    Color32::from_rgb(
        lerp(bg.r(), fg.r()),
        lerp(bg.g(), fg.g()),
        lerp(bg.b(), fg.b()),
    )
}

fn text_width(p: &egui::Painter, s: &str, font: &FontId) -> f32 {
    p.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x
}

/// Memotong string dengan elipsis `…` agar lebar piksel galley tidak melebihi `max_w`.
pub(crate) fn ellipsize_text(p: &egui::Painter, text: &str, font: &FontId, max_w: f32) -> String {
    if max_w <= 0.0 {
        return String::new();
    }
    if text_width(p, text, font) <= max_w {
        return text.to_string();
    }
    let ell = "…";
    let ew = text_width(p, ell, font);
    // Pencarian biner pada batas karakter: O(log n) pengukuran teks, bukan O(n²) seperti
    // versi lama yang melayout ulang seluruh awalan untuk setiap karakter (audit U-P2-06).
    let batas: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    let mut lo = 0_usize;
    let mut hi = batas.len();
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let end = batas.get(mid).copied().unwrap_or(text.len());
        if text_width(p, &text[..end], font) + ew <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let end = batas.get(lo).copied().unwrap_or(text.len());
    let mut hasil = String::with_capacity(end + ell.len());
    hasil.push_str(text.get(..end).unwrap_or(""));
    hasil.push_str(ell);
    hasil
}

/// Baris menu kustom dengan ikon opsional di kiri, label, dan pintasan di kanan.
/// Menutup menu induk secara otomatis saat diklik. Mengembalikan `true` saat diklik & aktif.
/// Label tombol modifier sesuai platform (audit U-P3-06).
///
/// Daftar pintasan sebelumnya selalu menulis "Ctrl" walau aplikasi memakai
/// `Modifiers::COMMAND` yang berarti ⌘ di macOS.
pub(crate) fn modifier_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl"
    }
}

/// Mengganti "Ctrl" pada teks pintasan dengan label platform yang sebenarnya.
pub(crate) fn platform_shortcut(text: &str) -> String {
    text.replace("Ctrl", modifier_label())
}

/// Menampilkan pesan validasi inline di bawah isian yang belum lengkap.
///
/// Sebelumnya tombol aksi hanya "mati" tanpa penjelasan sehingga pengguna tidak tahu
/// apa yang kurang (audit U-P2-15). Pesan memakai warna `needs_review` yang sudah lolos WCAG AA.
pub(crate) fn validation_hint(ui: &mut Ui, pal: &AppPalette, msg: &str) {
    if msg.trim().is_empty() {
        return;
    }
    ui.label(egui::RichText::new(msg).size(11.5).color(pal.needs_review));
}

/// Cincin fokus keyboard 2 px untuk widget yang dilukis manual.
///
/// Tanpa ini pengguna keyboard-saja tidak dapat melihat di mana fokus berada
/// (WCAG 2.4.7 Focus Visible). Dipanggil oleh seluruh kontrol custom (audit U-P1-06).
pub(crate) fn paint_focus_ring(ui: &Ui, pal: &AppPalette, resp: &Response) {
    if !resp.has_focus() {
        return;
    }
    ui.painter().rect_stroke(
        resp.rect.shrink(1.0),
        5_u8,
        Stroke::new(2.0, pal.accent),
        egui::StrokeKind::Inside,
    );
}

pub(crate) fn menu_item(
    ui: &mut Ui,
    pal: &AppPalette,
    icon: Option<IconKind>,
    label: &str,
    shortcut: &str,
    enabled: bool,
) -> bool {
    menu_item_tip(ui, pal, icon, label, shortcut, enabled, "")
}

/// Tombol ikon persegi untuk toolbar / baris aksi ringkas — bersih saat diam, muncul lembut saat hover.
/// Ambang minimum target ketuk (WCAG 2.5.8 mensyaratkan 24×24 CSS px).
///
/// Seluruh kontrol ikon memakai nilai ini agar tidak ada satu pun yang turun di bawah ambang
/// (audit `U-P2-02`, dikunci uji `target_ketuk_minimal_24_px`).
pub(crate) const MIN_HIT: f32 = 28.0;

pub(crate) fn icon_tool_button(
    ui: &mut Ui,
    pal: &AppPalette,
    icon: IconKind,
    tooltip: &str,
    enabled: bool,
    accent: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(MIN_HIT, MIN_HIT),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered() && enabled, 0.1);
    let box_rect = rect.shrink(1.0);
    if accent {
        ui.painter().rect_filled(
            box_rect,
            5_u8,
            mix_color(pal.bg_main, pal.accent, 0.11 + 0.09 * t),
        );
        ui.painter().rect_stroke(
            box_rect,
            5_u8,
            Stroke::new(1.0, mix_color(pal.border, pal.accent, 0.5)),
            egui::StrokeKind::Inside,
        );
    } else if t > 0.01 {
        ui.painter()
            .rect_filled(box_rect, 5_u8, mix_color(pal.bg_main, pal.row_hover, t));
    }
    let color = if !enabled {
        mix_color(pal.text_secondary, pal.bg_main, 0.35)
    } else if accent {
        pal.accent
    } else {
        pal.text_main
    };
    let ic = Rect::from_center_size(rect.center(), Vec2::new(16.0, 16.0));
    paint_icon(ui.painter(), ic, icon, color);
    // Pohon aksesibilitas: tanpa label, pembaca layar melihat kanvas kosong (audit U-P1-06).
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    paint_focus_ring(ui, pal, &resp);
    resp.on_hover_text(tooltip)
}

/// Tombol berlabel + ikon vektor dengan animasi hover yang lembut (tanpa kotak mati saat diam).
pub(crate) fn label_tool_button(
    ui: &mut Ui,
    pal: &AppPalette,
    icon: IconKind,
    label: &str,
    enabled: bool,
    accent: bool,
) -> Response {
    let font = FontId::proportional(12.5);
    let lw = text_width(ui.painter(), label, &font);
    let w = lw + 40.0;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(w, 28.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered() && enabled, 0.1);
    let box_rect = rect.shrink(0.5);
    if accent {
        ui.painter().rect_filled(
            box_rect,
            5_u8,
            mix_color(pal.bg_main, pal.accent, 0.12 + 0.1 * t),
        );
        ui.painter().rect_stroke(
            box_rect,
            5_u8,
            Stroke::new(1.0, mix_color(pal.border, pal.accent, 0.55)),
            egui::StrokeKind::Inside,
        );
    } else if t > 0.01 {
        ui.painter()
            .rect_filled(box_rect, 5_u8, mix_color(pal.bg_main, pal.row_hover, t));
    }
    let icon_color = if !enabled {
        mix_color(pal.text_secondary, pal.bg_main, 0.3)
    } else {
        pal.accent
    };
    paint_icon(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.left() + 15.0, rect.center().y),
            Vec2::new(14.0, 14.0),
        ),
        icon,
        icon_color,
    );
    let fg = if enabled {
        pal.text_main
    } else {
        pal.text_secondary
    };
    let lg = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    ui.painter().galley(
        Pos2::new(rect.left() + 28.0, rect.center().y - lg.size().y * 0.5),
        lg,
        fg,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    paint_focus_ring(ui, pal, &resp);
    resp
}

/// Garis vertikal pemisah kelompok fungsi pada toolbar (slot 12 px kelipatan 4).
pub(crate) fn toolbar_divider(ui: &mut Ui, pal: &AppPalette) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(12.0, 28.0), Sense::hover());
    let cx = r.center().x;
    ui.painter().line_segment(
        [
            Pos2::new(cx, r.center().y - 9.0),
            Pos2::new(cx, r.center().y + 9.0),
        ],
        Stroke::new(1.0, mix_color(pal.border, pal.text_secondary, 0.2)),
    );
}

/// Segmented control dengan segmen aktif solid berlatar `pal.accent` (kontras AA otomatis),
/// sangat kontras dibanding segmen nonaktif. Tiap label digambar sebagai satu galley utuh.
pub(crate) fn segmented_choice<T: Copy + PartialEq, L: AsRef<str>>(
    ui: &mut Ui,
    pal: &AppPalette,
    id_salt: &str,
    current: T,
    options: &[(T, L)],
    width: f32,
) -> Option<T> {
    if options.is_empty() {
        return None;
    }
    let font = FontId::proportional(12.0);
    let weights: Vec<f32> = options
        .iter()
        .map(|(_, lbl)| text_width(ui.painter(), lbl.as_ref(), &font) + 18.0)
        .collect();
    let sum_w: f32 = weights.iter().sum::<f32>().max(1.0);

    let (outer, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
    ui.painter().rect_filled(outer, 5_u8, pal.bg_sidebar);
    ui.painter().rect_stroke(
        outer.shrink(0.5),
        5_u8,
        Stroke::new(1.0, mix_color(pal.border, pal.text_secondary, 0.22)),
        egui::StrokeKind::Inside,
    );

    let inner = outer.shrink(3.0);
    let mut x = inner.left();
    let mut chosen: Option<T> = None;
    for (i, (val, lbl)) in options.iter().enumerate() {
        let seg_w = if i + 1 == options.len() {
            inner.right() - x
        } else {
            inner.width() * (weights[i] / sum_w)
        };
        let seg_rect = Rect::from_min_max(
            Pos2::new(x, inner.top()),
            Pos2::new((x + seg_w).min(inner.right()), inner.bottom()),
        );
        x += seg_w;

        let seg_id = ui.scope_id().with(("segmented_opt", id_salt, i));
        let resp = ui.interact(seg_rect, seg_id, Sense::click());
        let is_sel = *val == current;
        let hov_t =
            ui.ctx()
                .animate_bool_with_time(resp.id.with("hov"), resp.hovered() && !is_sel, 0.12);

        if is_sel {
            ui.painter().rect_filled(seg_rect, 4_u8, pal.accent);
        } else if hov_t > 0.01 {
            ui.painter().rect_filled(
                seg_rect,
                4_u8,
                mix_color(pal.bg_sidebar, pal.row_hover, hov_t),
            );
        }

        let fg = if is_sel {
            contrast_text_on(pal.accent)
        } else {
            pal.text_main
        };
        ui.painter().text(
            seg_rect.center(),
            Align2::CENTER_CENTER,
            lbl.as_ref(),
            font.clone(),
            fg,
        );

        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::RadioButton, true, is_sel, lbl.as_ref())
        });
        paint_focus_ring(ui, pal, &resp);
        if resp.clicked() {
            chosen = Some(*val);
        }
    }
    chosen
}

/// Bilah progres kerja panjang: teks "n/total", bilah 4 px, dan tombol batal opsional.
///
/// `total = None` dipakai untuk pekerjaan yang tidak terukur (lookup massal, sinkronisasi Word):
/// bilah diganti indikator putar yang beranimasi sehingga terlihat aplikasi masih bekerja
/// (audit `U-P1-04`).
pub(crate) fn progress_row(
    ui: &mut Ui,
    pal: &AppPalette,
    done: usize,
    total: Option<usize>,
    label: &str,
    cancel: Option<&str>,
) -> bool {
    let mut dibatalkan = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        match total {
            Some(t) => {
                let lebar = (ui.available_width() - 190.0).max(120.0);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(lebar, 18.0), Sense::hover());
                let bar = Rect::from_min_size(
                    Pos2::new(rect.left(), rect.center().y - 2.0),
                    Vec2::new(rect.width(), 4.0),
                );
                ui.painter().rect_filled(bar, 2.0, pal.bg_sidebar);
                let fraksi = if t == 0 {
                    0.0
                } else {
                    (done as f32 / t as f32).clamp(0.0, 1.0)
                };
                if fraksi > 0.0 {
                    let isi = Rect::from_min_size(bar.min, Vec2::new(bar.width() * fraksi, 4.0));
                    ui.painter().rect_filled(isi, 2.0, pal.accent);
                }
                resp.on_hover_text(format!("{label}: {done}/{t}"));
            }
            None => {
                ui.add(egui::Spinner::new().size(14.0));
            }
        }
        ui.label(
            egui::RichText::new(label)
                .size(11.5)
                .color(pal.text_secondary),
        );
        if let Some(t) = total {
            ui.label(
                egui::RichText::new(format!("{done}/{t}"))
                    .size(11.5)
                    .color(pal.text_main),
            );
        }
        if let Some(txt) = cancel
            && ui.button(txt).clicked()
        {
            dibatalkan = true;
        }
    });
    dibatalkan
}

/// Huruf besar untuk label seksi, dipusatkan di satu tempat (audit `U-P3-01`).
///
/// `str::to_uppercase()` memakai pemetaan Unicode **default** yang salah untuk bahasa dengan
/// aturan i/İ (Turki, Azerbaijan: `i` → `İ`). Aplikasi ini hanya menargetkan `id`/`en` (Latin)
/// sehingga pemetaan default benar; pemakaian tetap dipusatkan di sini agar penggantian ke
/// pemetaan berbasis-locale (ICU) hanya menyentuh satu titik. Ditambah *tracking* tipografis
/// (hair space) supaya rangkaian huruf besar tidak menyatu dan tetap terbaca sebagai label.
pub(crate) fn label_seksi(teks: &str) -> String {
    let mut out = String::with_capacity(teks.len() * 2);
    for (i, ch) in teks.chars().enumerate() {
        if i > 0 {
            out.push('\u{200A}');
        }
        for up in ch.to_uppercase() {
            out.push(up);
        }
    }
    out
}

/// Tab dengan garis bawah aksen beranimasi (ala Mendeley/Zotero).
pub(crate) fn tab_button(ui: &mut Ui, pal: &AppPalette, label: &str, active: bool) -> bool {
    let font = FontId::proportional(13.0);
    let lw = text_width(ui.painter(), label, &font);
    let w = lw + 22.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id, active, 0.14);
    if t > 0.0 {
        let bar_w = w * t;
        ui.painter().rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.center().x - bar_w * 0.5, rect.bottom() - 2.0),
                Pos2::new(rect.center().x + bar_w * 0.5, rect.bottom()),
            ),
            0.0,
            pal.accent,
        );
    }
    let fg = if active {
        pal.accent
    } else {
        pal.text_secondary
    };
    ui.painter().text(
        Pos2::new(rect.center().x, rect.center().y - 1.0),
        Align2::CENTER_CENTER,
        label,
        font,
        fg,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    paint_focus_ring(ui, pal, &resp);
    resp.clicked()
}

/// Header bagian sidebar yang dapat dilipat (`plus = true` menampilkan tombol `+` di kanan).
/// Mengembalikan `(diklik_toggle, diklik_plus)`.
pub(crate) fn section_header(
    ui: &mut Ui,
    pal: &AppPalette,
    label: &str,
    expanded: bool,
    plus: bool,
) -> (bool, bool) {
    let w = ui.available_width().max(80.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 27.0), Sense::click());
    let angle = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("sec_chev"), expanded, 0.14)
        * std::f32::consts::FRAC_PI_2;
    paint_chevron(
        ui.painter(),
        Pos2::new(rect.left() + 14.0, rect.center().y),
        13.0,
        angle,
        pal.text_secondary,
        1.5,
    );
    let font = FontId::proportional(11.5);
    let fg = pal.text_secondary;
    let upper = label_seksi(label);
    let txt = ellipsize_text(ui.painter(), &upper, &font, w - 56.0);
    let lg = ui.painter().layout_no_wrap(txt, font, fg);
    ui.painter().galley(
        Pos2::new(rect.left() + 28.0, rect.center().y - lg.size().y * 0.5),
        lg,
        fg,
    );

    // Target ketuk minimal 24x24 (WCAG 2.5.8); sebelumnya 22x22 (audit U-P2-02).
    let plus_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 16.0, rect.center().y),
        Vec2::new(28.0, 28.0),
    );
    let mut plus_clicked = false;
    if plus {
        let plus_resp = ui.interact(plus_rect, resp.id.with("sec_plus"), Sense::click());
        if plus_resp.hovered() {
            ui.painter().rect_filled(plus_rect, 4_u8, pal.row_hover);
        }
        paint_icon(
            ui.painter(),
            plus_rect.shrink(4.0),
            IconKind::Plus,
            pal.accent,
        );
        plus_clicked = plus_resp.clicked();
    }

    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, expanded, label));
    paint_focus_ring(ui, pal, &resp);
    let row_toggled = resp.clicked()
        && !(plus
            && resp
                .interact_pointer_pos()
                .is_some_and(|p| plus_rect.contains(p)));
    (row_toggled, plus_clicked)
}

/// Baris item pada pohon navigasi kiri (ikon, label terpotong rapi, jumlah di kanan).
/// Mengembalikan `(response_baris, apakah_chevron_diklik)`.
pub(crate) fn tree_row(
    ui: &mut Ui,
    pal: &AppPalette,
    depth: usize,
    icon: IconKind,
    icon_color: Color32,
    label: &str,
    count: &str,
    selected: bool,
    has_chevron: bool,
    chevron_expanded: bool,
) -> (Response, bool) {
    let w = ui.available_width().max(80.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 27.0), Sense::click());

    let sel_t = ui.ctx().animate_bool_with_time(resp.id, selected, 0.14);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("row_hov"), resp.hovered(), 0.12);
    if hov_t > 0.0 {
        ui.painter()
            .rect_filled(rect, 4_u8, mix_color(pal.bg_sidebar, pal.row_hover, hov_t));
    }
    if sel_t > 0.0 {
        ui.painter().rect_filled(
            rect,
            4_u8,
            mix_color(pal.bg_sidebar, pal.accent, 0.22 * sel_t),
        );
        ui.painter().rect_filled(
            Rect::from_min_max(
                rect.left_top(),
                Pos2::new(rect.left() + 3.0 * sel_t, rect.bottom()),
            ),
            0.0,
            pal.accent,
        );
    }

    let mut cursor_x = rect.left() + 8.0 + depth as f32 * 15.0;
    let cy = rect.center().y;
    let mut chev_zone_max_x = cursor_x;
    if has_chevron {
        chev_zone_max_x = cursor_x + 15.0;
        let ang = ui
            .ctx()
            .animate_bool_with_time(resp.id.with("chev"), chevron_expanded, 0.14)
            * std::f32::consts::FRAC_PI_2;
        paint_chevron(
            ui.painter(),
            Pos2::new(cursor_x + 5.0, cy),
            13.0,
            ang,
            pal.text_secondary,
            1.5,
        );
        cursor_x += 18.0;
    } else {
        cursor_x += 6.0;
    }

    paint_icon(
        ui.painter(),
        Rect::from_center_size(Pos2::new(cursor_x + 8.0, cy), Vec2::new(15.0, 15.0)),
        icon,
        if selected { pal.accent } else { icon_color },
    );
    let text_x = cursor_x + 22.0;

    let font = FontId::proportional(13.0);
    let sc_font = FontId::proportional(11.5);
    let cnt_w = if count.is_empty() {
        0.0
    } else {
        text_width(ui.painter(), count, &sc_font) + 16.0
    };
    let max_lw = (rect.right() - 8.0 - text_x - cnt_w).max(20.0);
    let shown = ellipsize_text(ui.painter(), label, &font, max_lw);
    let lg = ui.painter().layout_no_wrap(shown, font, pal.text_main);
    ui.painter()
        .galley(Pos2::new(text_x, cy - lg.size().y * 0.5), lg, pal.text_main);

    if !count.is_empty() {
        ui.painter().text(
            Pos2::new(rect.right() - 9.0, cy),
            Align2::RIGHT_CENTER,
            count,
            sc_font,
            pal.text_secondary,
        );
    }

    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::TreeItem, true, selected, label));
    paint_focus_ring(ui, pal, &resp);
    let chev_clicked = has_chevron
        && resp.clicked()
        && resp
            .interact_pointer_pos()
            .is_some_and(|p| p.x <= chev_zone_max_x);
    (resp, chev_clicked)
}

/// Tinggi title bar kustom (`MASTER_PROMPT.md` pasca-v0.2.0 — jendela tanpa dekorasi OS).
pub(crate) const TITLE_BAR_HEIGHT: f32 = 38.0;

/// Area layar tempat semua jendela modal boleh tampil: di bawah title bar kustom dan sedikit di dalam
/// tepi jendela agar tidak menutupi handle resize maupun tombol Min/Max/Close.
pub(crate) fn modal_bounds(ctx: &egui::Context) -> egui::Rect {
    let mut r = ctx.viewport_rect();
    r.min.y += TITLE_BAR_HEIGHT;
    r.min.x += 6.0;
    r.max.x -= 6.0;
    r.max.y -= 8.0;
    r
}

fn rel_lum(c: Color32) -> f32 {
    fn lin(u: u8) -> f32 {
        let f = f32::from(u) / 255.0;
        if f <= 0.03928 {
            f / 12.92
        } else {
            ((f + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

pub(crate) fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = rel_lum(a);
    let lb = rel_lum(b);
    let hi = if la > lb { la } else { lb };
    let lo = if la < lb { la } else { lb };
    (hi + 0.05) / (lo + 0.05)
}

/// Memilih warna teks `#FFFFFF` atau `#15171A` yang kontrasnya paling tinggi terhadap `bg`
/// (memenuhi WCAG AA ≥ 4.5 untuk aksen dan warna status palet di seluruh tema).
pub(crate) fn contrast_text_on(bg: Color32) -> Color32 {
    let dark_ink = Color32::from_rgb(0x15, 0x17, 0x1A);
    if contrast_ratio(Color32::WHITE, bg) >= contrast_ratio(dark_ink, bg) {
        Color32::WHITE
    } else {
        dark_ink
    }
}

/// Tombol primer solid berlatar `pal.accent` dengan teks kontras AA otomatis (`#FFFFFF` atau `#15171A`).
pub(crate) fn primary_button(
    ui: &mut Ui,
    pal: &AppPalette,
    label: &str,
    enabled: bool,
) -> Response {
    let font = FontId::proportional(12.5);
    let w = text_width(ui.painter(), label, &font) + 34.0;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(w.max(110.0), 30.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let fg_on_accent = contrast_text_on(pal.accent);
    let bg = if enabled {
        if resp.hovered() {
            mix_color(pal.accent, fg_on_accent, 0.1)
        } else {
            pal.accent
        }
    } else {
        pal.bg_sidebar
    };
    ui.painter().rect_filled(rect, 5_u8, bg);
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        5_u8,
        Stroke::new(1.0, if enabled { bg } else { pal.border }),
        egui::StrokeKind::Inside,
    );
    let fg = if enabled {
        fg_on_accent
    } else {
        pal.text_secondary
    };
    let lg = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    ui.painter().galley(
        Pos2::new(
            rect.center().x - lg.size().x * 0.5,
            rect.center().y - lg.size().y * 0.5,
        ),
        lg,
        fg,
    );
    resp
}

/// Tombol sekunder outline (tinggi & radius sama dengan `primary_button` untuk baris aksi yang serasi).
pub(crate) fn secondary_button(
    ui: &mut Ui,
    pal: &AppPalette,
    label: &str,
    enabled: bool,
) -> Response {
    let font = FontId::proportional(12.5);
    let w = text_width(ui.painter(), label, &font) + 32.0;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(w.max(96.0), 30.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let is_dark = pal.bg_main.r() < 60;
    let base_fill = if is_dark {
        mix_color(pal.bg_main, pal.text_main, 0.09)
    } else {
        pal.bg_main
    };
    let bg = if resp.hovered() && enabled {
        mix_color(base_fill, pal.accent, 0.1)
    } else {
        base_fill
    };
    ui.painter().rect_filled(rect, 5_u8, bg);
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        5_u8,
        Stroke::new(1.0, mix_color(pal.border, pal.text_secondary, 0.24)),
        egui::StrokeKind::Inside,
    );
    let fg = if enabled {
        pal.text_main
    } else {
        pal.text_secondary
    };
    let lg = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    ui.painter().galley(
        Pos2::new(
            rect.center().x - lg.size().x * 0.5,
            rect.center().y - lg.size().y * 0.5,
        ),
        lg,
        fg,
    );
    resp
}

/// Tombol destruktif solid (`pal.unresolved`) dengan teks `#FFFFFF`/`#15171A` kontras AA.
pub(crate) fn danger_button(ui: &mut Ui, pal: &AppPalette, label: &str, enabled: bool) -> Response {
    let font = FontId::proportional(12.5);
    let w = text_width(ui.painter(), label, &font) + 28.0;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(w.max(110.0), 28.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let bg = if enabled {
        pal.unresolved
    } else {
        pal.bg_sidebar
    };
    ui.painter().rect_filled(rect, 5_u8, bg);
    if !enabled {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            5_u8,
            Stroke::new(1.0, pal.border),
            egui::StrokeKind::Inside,
        );
    }
    let fg = if enabled {
        contrast_text_on(pal.unresolved)
    } else {
        pal.text_secondary
    };
    let lg = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    ui.painter().galley(
        Pos2::new(
            rect.center().x - lg.size().x * 0.5,
            rect.center().y - lg.size().y * 0.5,
        ),
        lg,
        fg,
    );
    resp
}

/// Sama seperti `menu_item`, dengan tooltip tambahan `tip` (termasuk saat `enabled` = false untuk
/// menjelaskan alasan menu tidak dapat diklik).
pub(crate) fn menu_item_tip(
    ui: &mut Ui,
    pal: &AppPalette,
    icon: Option<IconKind>,
    label: &str,
    shortcut: &str,
    enabled: bool,
    tip: &str,
) -> bool {
    let font = FontId::proportional(13.5);
    let sc_font = FontId::proportional(12.0);
    let left_pad = if icon.is_some() { 32.0 } else { 24.0 };
    let sc_w = if shortcut.is_empty() {
        0.0
    } else {
        text_width(ui.painter(), shortcut, &sc_font)
    };
    let w = ui.available_width().clamp(250.0, 360.0);

    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(w, 25.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let anim = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered() && enabled, 0.09);
    if anim > 0.001 {
        ui.painter().rect_filled(
            rect.shrink2(egui::vec2(2.0, 0.0)),
            4_u8,
            mix_color(pal.bg_main, pal.row_hover, anim),
        );
    }

    let cy = rect.center().y;
    let fg = if enabled {
        pal.text_main
    } else {
        pal.text_secondary
    };

    if let Some(kind) = icon {
        let ic_rect =
            Rect::from_center_size(Pos2::new(rect.left() + 16.0, cy), Vec2::new(14.0, 14.0));
        let ic_color = if enabled {
            pal.accent
        } else {
            pal.text_secondary
        };
        paint_icon(ui.painter(), ic_rect, kind, ic_color);
    }

    let max_label_w = (w - left_pad - sc_w - 26.0).max(40.0);
    let shown = ellipsize_text(ui.painter(), label, &font, max_label_w);
    let lg = ui.painter().layout_no_wrap(shown.clone(), font.clone(), fg);
    ui.painter().galley(
        Pos2::new(rect.left() + left_pad, cy - lg.size().y * 0.5),
        lg,
        fg,
    );

    if !shortcut.is_empty() {
        let sfg = pal.text_secondary;
        let sg = ui
            .painter()
            .layout_no_wrap(shortcut.to_string(), sc_font, sfg);
        ui.painter().galley(
            Pos2::new(rect.right() - 14.0 - sg.size().x, cy - sg.size().y * 0.5),
            sg,
            sfg,
        );
    }

    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    paint_focus_ring(ui, pal, &resp);
    if !tip.is_empty() {
        resp.clone().on_hover_text(tip);
    } else if shown != label {
        resp.clone().on_hover_text(label);
    }

    if enabled {
        resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    if enabled && resp.clicked() {
        egui::Popup::close_all(ui.ctx());
        return true;
    }
    false
}

/// Ikon bantuan kompak `(?)` untuk menyembunyikan istilah teknis ke dalam *tooltip* bersih.
pub(crate) fn info_help_dot(ui: &mut Ui, pal: &AppPalette, tooltip: &str) {
    let sz = Vec2::splat(16.0);
    let (rect, resp) = ui.allocate_exact_size(sz, Sense::hover());
    let hovered = resp.hovered();
    let bg = if hovered {
        mix_color(pal.bg_sidebar, pal.accent, 0.16)
    } else {
        pal.bg_sidebar
    };
    let stroke_c = if hovered { pal.accent } else { pal.border };
    let text_c = if hovered {
        pal.accent
    } else {
        pal.text_secondary
    };
    ui.painter()
        .circle(rect.center(), 7.0, bg, Stroke::new(1.0, stroke_c));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "?",
        FontId::proportional(10.0),
        text_c,
    );
    resp.on_hover_text(tooltip);
}

/// Header kompak & proporsional untuk semua jendela modal tanpa bingkai OS (`36 px`).
pub(crate) fn dialog_header(ui: &mut Ui, pal: &AppPalette, title: &str, open: &mut bool) {
    let w = ui.available_width();
    let h = 36.0;
    let (hdr_rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    ui.painter().rect_filled(hdr_rect, 0.0, pal.bg_sidebar);
    ui.painter().line_segment(
        [
            Pos2::new(hdr_rect.left(), hdr_rect.bottom()),
            Pos2::new(hdr_rect.right(), hdr_rect.bottom()),
        ],
        Stroke::new(1.0, pal.border),
    );
    // Target ketuk minimal 24x24 (WCAG 2.5.8); dinaikkan dari 26 menjadi 28 px.
    let close_size = Vec2::new(28.0, 28.0);
    let close_rect = Rect::from_center_size(
        Pos2::new(hdr_rect.right() - 20.0, hdr_rect.center().y),
        close_size,
    );
    let title_max_w = (close_rect.left() - hdr_rect.left() - 24.0).max(40.0);
    let title_font = FontId::proportional(13.0);
    let title_shown = ellipsize_text(ui.painter(), title, &title_font, title_max_w);
    ui.painter().text(
        Pos2::new(hdr_rect.left() + 14.0, hdr_rect.center().y),
        Align2::LEFT_CENTER,
        title_shown,
        title_font,
        pal.text_main,
    );
    let close_resp = ui.interact(
        close_rect,
        ui.scope_id().with(("dlg_close", title)),
        Sense::click(),
    );
    let hover = close_resp.hovered();
    if hover {
        ui.painter().rect_filled(
            close_rect,
            5.0,
            mix_color(pal.bg_sidebar, pal.unresolved, 0.14),
        );
    }
    paint_icon(
        ui.painter(),
        Rect::from_center_size(close_rect.center(), Vec2::new(13.0, 13.0)),
        IconKind::Close,
        if hover {
            pal.unresolved
        } else {
            pal.text_secondary
        },
    );
    // Label pembaca layar untuk tombol tutup dialog (audit U-P1-06). Header dialog tidak
    // menerima parameter bahasa, jadi dipakai istilah baku yang juga tercatat di tabel i18n.
    close_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Tutup"));
    paint_focus_ring(ui, pal, &close_resp);
    if close_resp.clicked() {
        *open = false;
    }
}

/// Frame luar modal tanpa bingkai OS (margin 0 agar `dialog_header` menempel penuh ke tepi atas).
pub(crate) fn modal_window_frame(pal: &AppPalette) -> egui::Frame {
    egui::Frame::NONE
        .fill(pal.bg_main)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(8_u8)
        .inner_margin(egui::Margin::ZERO)
}

/// Frame isi modal standar dengan margin nyaman dan rapi.
pub(crate) fn modal_body_frame(pal: &AppPalette) -> egui::Frame {
    egui::Frame::NONE
        .fill(pal.bg_main)
        .inner_margin(egui::Margin::symmetric(16, 12))
}

/// Label ramah pengguna untuk gaya sitasi CSL (bukan slug mentah seperti `apa`).
pub(crate) fn style_display_label(id: &str) -> String {
    let base = id.trim_end_matches(".csl").trim().to_ascii_lowercase();
    match base.as_str() {
        "apa" | "apa-7th" | "apa7" => "APA 7th".to_string(),
        "ieee" => "IEEE".to_string(),
        "vancouver" => "Vancouver".to_string(),
        "chicago-author-date" | "chicago" => "Chicago".to_string(),
        "harvard" | "harvard-cite-them-right" => "Harvard".to_string(),
        "mla" | "modern-language-association" => "MLA 9th".to_string(),
        "nature" => "Nature".to_string(),
        "" => "APA 7th".to_string(),
        other => other
            .split(['-', '_'])
            .filter(|s| !s.is_empty())
            .map(|w| {
                let mut ch = w.chars();
                match ch.next() {
                    Some(c) => c.to_ascii_uppercase().to_string() + ch.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Label ramah pengguna untuk tipe referensi CSL (bukan slug mentah seperti `article-journal`).
pub(crate) fn item_type_display_label(
    item_type: &sitasirs_core_model::ItemType,
    lang: sitasirs_core_model::UiLanguage,
) -> &'static str {
    let id_mode = matches!(lang, sitasirs_core_model::UiLanguage::Indonesian);
    match item_type.as_str() {
        "article-journal" => {
            if id_mode {
                "Artikel Jurnal"
            } else {
                "Journal Article"
            }
        }
        "article-magazine" => {
            if id_mode {
                "Artikel Majalah"
            } else {
                "Magazine Article"
            }
        }
        "article-newspaper" => {
            if id_mode {
                "Artikel Surat Kabar"
            } else {
                "Newspaper Article"
            }
        }
        "book" => {
            if id_mode {
                "Buku"
            } else {
                "Book"
            }
        }
        "chapter" => {
            if id_mode {
                "Bab Buku"
            } else {
                "Book Chapter"
            }
        }
        "paper-conference" => {
            if id_mode {
                "Prosiding Konferensi"
            } else {
                "Conference Paper"
            }
        }
        "thesis" => {
            if id_mode {
                "Skripsi / Tesis"
            } else {
                "Thesis"
            }
        }
        "report" => {
            if id_mode {
                "Laporan"
            } else {
                "Report"
            }
        }
        "webpage" | "post" | "post-weblog" => {
            if id_mode {
                "Halaman Web"
            } else {
                "Web Page"
            }
        }
        "dataset" => "Dataset",
        "software" => {
            if id_mode {
                "Perangkat Lunak"
            } else {
                "Software"
            }
        }
        "manuscript" => {
            if id_mode {
                "Naskah / Pracetak"
            } else {
                "Manuscript"
            }
        }
        _ => {
            if id_mode {
                "Dokumen"
            } else {
                "Document"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sitasirs_core_model::Theme;

    #[test]
    fn contrast_text_on_palette_status_and_accent_meets_wcag_aa() {
        for th in [Theme::Light, Theme::Dark, Theme::Sepia] {
            let p = crate::theme::palette_for(th);
            for bg in [
                p.accent,
                p.unresolved,
                p.verified,
                p.needs_review,
                p.bg_main,
                p.bg_sidebar,
                p.text_main,
            ] {
                assert!(
                    contrast_ratio(contrast_text_on(bg), bg) >= 4.5,
                    "teks kontras AA gagal untuk latar {bg:?} di tema {th:?}"
                );
            }
        }
    }
}

#[cfg(test)]
mod pintasan_tests {
    /// Audit U-P3-06: label pintasan mengikuti platform, bukan selalu "Ctrl".
    #[test]
    fn label_pintasan_mengikuti_platform() {
        let label = crate::widgets::modifier_label();
        assert!(
            label == "Ctrl" || label == "⌘",
            "label tak terduga: {label}"
        );
        let teks = crate::widgets::platform_shortcut("Ctrl+Shift+= / Ctrl+0");
        assert!(teks.contains(label), "label platform hilang: {teks}");
        if label == "Ctrl" {
            assert_eq!(teks, "Ctrl+Shift+= / Ctrl+0");
        } else {
            assert!(!teks.contains("Ctrl"), "masih ada 'Ctrl' di macOS: {teks}");
        }
    }

    #[test]
    fn label_seksi_uppercase_dan_bertracking() {
        let hasil = crate::widgets::label_seksi("Koleksi");
        assert!(hasil.starts_with('K'), "huruf besar: {hasil}");
        assert!(
            hasil.contains('\u{200A}'),
            "harus memakai tracking hair space"
        );
        assert_eq!(hasil.chars().filter(|c| *c == '\u{200A}').count(), 6);
        // Karakter non-ASCII tetap dipetakan benar (bukan panik/terpotong).
        assert!(!crate::widgets::label_seksi("Ñandú").is_empty());
    }

    /// Aturan tertulis `U-P3-03`: tidak boleh ada satu baris pun yang menulis `pal.text_main`
    /// bersamaan dengan warna aksen/status pekat (kontras 1,92–2,33:1). Semua teks di atas warna
    /// pekat wajib lewat `contrast_text_on()`.
    #[test]
    fn tidak_ada_teks_utama_di_atas_warna_aksen_atau_status() {
        let sumber = [
            ("widgets.rs", include_str!("widgets.rs")),
            ("views_center.rs", include_str!("views_center.rs")),
            ("views_right.rs", include_str!("views_right.rs")),
            ("views_left.rs", include_str!("views_left.rs")),
            ("views_menu.rs", include_str!("views_menu.rs")),
            ("views_rail.rs", include_str!("views_rail.rs")),
            (
                "views_dialogs/manual_add.rs",
                include_str!("views_dialogs/manual_add.rs"),
            ),
            (
                "views_dialogs/merger.rs",
                include_str!("views_dialogs/merger.rs"),
            ),
            (
                "views_dialogs/mod.rs",
                include_str!("views_dialogs/mod.rs"),
            ),
            (
                "views_dialogs/pdf_reader.rs",
                include_str!("views_dialogs/pdf_reader.rs"),
            ),
            (
                "views_dialogs/quick_picker.rs",
                include_str!("views_dialogs/quick_picker.rs"),
            ),
            (
                "views_dialogs/settings.rs",
                include_str!("views_dialogs/settings.rs"),
            ),
            (
                "views_dialogs/smart_folder.rs",
                include_str!("views_dialogs/smart_folder.rs"),
            ),
            (
                "views_dialogs/tools.rs",
                include_str!("views_dialogs/tools.rs"),
            ),
            (
                "views_dialogs/verify.rs",
                include_str!("views_dialogs/verify.rs"),
            ),
            ("views_extras.rs", include_str!("views_extras.rs")),
        ];
        let pekat = [
            "pal.accent",
            "pal.verified",
            "pal.needs_review",
            "pal.unresolved",
        ];
        for (nama, isi) in sumber {
            for (i, baris) in isi.lines().enumerate() {
                // Baris komentar tidak digambar, jadi tidak diperiksa.
                if baris.trim_start().starts_with("//") {
                    continue;
                }
                if !baris.contains("pal.text_main") {
                    continue;
                }
                // Pemilihan warna bersyarat (`if terpilih { accent } else { text_main }`)
                // menggambar teks DI ATAS latar biasa, bukan di atas warna pekat.
                if baris.contains("if ") || baris.contains("contrast_text_on") {
                    continue;
                }
                for warna in pekat {
                    assert!(
                        !baris.contains(warna),
                        "{nama}:{} menulis pal.text_main di baris yang sama dengan {warna}; \
                         gunakan contrast_text_on() (audit U-P3-03)",
                        i + 1
                    );
                }
            }
        }
    }

    #[test]
    fn target_ketuk_minimal_24_px() {
        // WCAG 2.5.8 (AA): minimal 24×24 px. Ambang aplikasi lebih ketat (28 px) dan dipakai
        // bersama oleh seluruh tombol ikon (audit U-P2-02/U-P4-05).
        let ambang = crate::widgets::MIN_HIT;
        assert!(
            ambang >= 24.0,
            "ambang target ketuk {ambang} px di bawah minimum WCAG 2.5.8 (24 px)"
        );
        assert!(
            ambang >= 28.0,
            "kebijakan internal memakai 28 px, dapat {ambang}"
        );
    }

    /// `U-P1-06` — setiap kontrol custom wajib punya cincin fokus **dan** label aksesibilitas.
    ///
    /// Penjaga ini memindai sumber widget sendiri: menambah kontrol yang dilukis manual tanpa
    /// `paint_focus_ring`/`widget_info` akan menggagalkan uji, sehingga pengguna keyboard-saja dan
    /// pembaca layar tidak diam-diam kehilangan kontrol lagi.
    #[test]
    fn setiap_kontrol_custom_punya_cincin_fokus_dan_label_aksesibilitas() {
        // Nama fungsi dicari tanpa tanda kurung karena sebagian signature memakai generik
        // (`segmented_choice<T, L>`).
        fn badan<'a>(src: &'a str, nama: &str) -> &'a str {
            let pola = format!("fn {nama}");
            let start = src
                .find(&pola)
                .unwrap_or_else(|| panic!("fungsi {nama} tidak ditemukan"));
            let sisa = &src[start..];
            let buka = sisa
                .find('{')
                .unwrap_or_else(|| panic!("badan fungsi {nama} tidak dibuka"));
            let badan = &sisa[buka..];
            let akhir = badan
                .find("\n}")
                .unwrap_or_else(|| panic!("badan fungsi {nama} tidak tertutup"));
            &badan[..akhir]
        }

        let widget = include_str!("widgets.rs");
        let rail = include_str!("views_rail.rs");
        for nama in [
            "icon_tool_button",
            "label_tool_button",
            "tab_button",
            "segmented_choice",
            "section_header",
            "tree_row",
            "menu_item_tip",
            "dialog_header",
        ] {
            let b = badan(widget, nama);
            assert!(
                b.contains("paint_focus_ring"),
                "{nama} belum melukis cincin fokus keyboard (U-P1-06)"
            );
            assert!(
                b.contains("widget_info"),
                "{nama} belum mendaftarkan label aksesibilitas (U-P1-06)"
            );
        }
        let b = badan(rail, "rail_button");
        assert!(
            b.contains("paint_focus_ring") && b.contains("widget_info"),
            "rail_button belum punya cincin fokus + label aksesibilitas (U-P1-06)"
        );
    }
}
