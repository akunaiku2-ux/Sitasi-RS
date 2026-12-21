//! Ikon vektor monokrom buatan sendiri untuk SitasiRS — digambar murni lewat `egui::Painter`
//! (tanpa file SVG/PNG eksternal, tanpa emoji, sangat ringan dan 100% Rust).
//! Semua ikon dirancang pada grid desain 24x24 dan diskalakan proporsional ke `rect` tujuan.

use egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind};

/// Katalog ikon monokrom yang dipakai di menu, toolbar, pohon sidebar, tabel, dan panel kanan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconKind {
    Library,
    Inbox,
    Clock,
    ShieldAlert,
    Trash,
    Folder,
    FolderOpen,
    FolderPlus,
    Plus,
    FileText,
    Book,
    Users,
    Graduation,
    Globe,
    Database,
    FilePdf,
    Quote,
    Pen,
    Refresh,
    Search,
    Filter,
    Tag,
    Copy,
    CheckList,
    Export,
    Import,
    Link,
    Undo,
    Redo,
    Check,
    Close,
    Settings,
    Info,
    Keyboard,
    PanelLeft,
    PanelRight,
    Sun,
    Moon,
    Contrast,
    SortAsc,
    SortDesc,
    Star,
    Note,
    OpenExternal,
    Word,
    FileX,
    AlertCircle,
    Calendar,
    BookOpen,
    Zap,
    Menu,
    LayoutCards,
    LayoutTable,
    Layers,
}

fn rect_pts(pnt: &impl Fn(f32, f32) -> Pos2, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<Pos2> {
    vec![pnt(x0, y0), pnt(x1, y0), pnt(x1, y1), pnt(x0, y1)]
}

/// Menggambar satu ikon vektor monokrom ke dalam `rect` dengan warna `color`.
pub(crate) fn paint_icon(p: &Painter, rect: Rect, kind: IconKind, color: Color32) {
    let size = rect.width().min(rect.height()).max(4.0);
    let ox = rect.left() + (rect.width() - size) * 0.5;
    let oy = rect.top() + (rect.height() - size) * 0.5;
    let u = size / 24.0;
    let pnt = move |x: f32, y: f32| -> Pos2 { Pos2::new(ox + x * u, oy + y * u) };
    let st = Stroke::new((size / 16.0).max(0.95) * 1.48, color);
    let thin = Stroke::new((size / 16.0).max(0.75) * 1.15, color);

    let line = |pts: Vec<Pos2>| {
        p.add(egui::Shape::line(pts, st));
    };
    let closed = |pts: Vec<Pos2>| {
        p.add(egui::Shape::closed_line(pts, st));
    };
    let seg = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([pnt(a.0, a.1), pnt(b.0, b.1)], st);
    };
    let circle = |cx: f32, cy: f32, r: f32| {
        p.circle_stroke(pnt(cx, cy), r * u, st);
    };
    let ellipse = |cx: f32, cy: f32, rx: f32, ry: f32| {
        let steps = 28.0_f32;
        let pts: Vec<Pos2> = (0..28)
            .map(|i| {
                let t = std::f32::consts::TAU * (i as f32) / steps;
                pnt(cx + rx * t.cos(), cy + ry * t.sin())
            })
            .collect();
        p.add(egui::Shape::closed_line(pts, st));
    };

    match kind {
        IconKind::Library => {
            closed(vec![
                pnt(4.0, 4.0),
                pnt(9.0, 4.0),
                pnt(9.0, 20.0),
                pnt(4.0, 20.0),
            ]);
            closed(vec![
                pnt(11.0, 4.0),
                pnt(16.0, 4.0),
                pnt(16.0, 20.0),
                pnt(11.0, 20.0),
            ]);
            line(vec![pnt(5.5, 8.0), pnt(7.5, 8.0)]);
            line(vec![pnt(12.5, 8.0), pnt(14.5, 8.0)]);
            line(vec![
                pnt(18.0, 5.2),
                pnt(21.2, 19.0),
                pnt(16.4, 20.4),
                pnt(15.5, 17.5),
            ]);
        }
        IconKind::Inbox => {
            closed(vec![
                pnt(4.0, 13.5),
                pnt(6.5, 5.0),
                pnt(17.5, 5.0),
                pnt(20.0, 13.5),
                pnt(20.0, 19.0),
                pnt(4.0, 19.0),
            ]);
            line(vec![
                pnt(4.0, 13.5),
                pnt(9.0, 13.5),
                pnt(10.5, 16.0),
                pnt(13.5, 16.0),
                pnt(15.0, 13.5),
                pnt(20.0, 13.5),
            ]);
        }
        IconKind::Clock => {
            circle(12.0, 12.0, 8.2);
            seg((12.0, 7.0), (12.0, 12.3));
            seg((12.0, 12.3), (15.8, 14.5));
        }
        IconKind::ShieldAlert => {
            closed(vec![
                pnt(12.0, 3.0),
                pnt(20.0, 6.0),
                pnt(20.0, 12.5),
                pnt(17.0, 18.5),
                pnt(12.0, 21.0),
                pnt(7.0, 18.5),
                pnt(4.0, 12.5),
                pnt(4.0, 6.0),
            ]);
            seg((12.0, 8.0), (12.0, 13.0));
            p.circle_filled(pnt(12.0, 16.4), 1.1 * u, color);
        }
        IconKind::Trash => {
            seg((3.5, 6.0), (20.5, 6.0));
            seg((8.5, 6.0), (8.5, 4.0));
            seg((8.5, 4.0), (15.5, 4.0));
            seg((15.5, 4.0), (15.5, 6.0));
            closed(vec![
                pnt(5.5, 6.5),
                pnt(18.5, 6.5),
                pnt(17.2, 20.5),
                pnt(6.8, 20.5),
            ]);
            seg((10.0, 10.0), (10.0, 17.0));
            seg((14.0, 10.0), (14.0, 17.0));
        }
        IconKind::Folder => {
            closed(vec![
                pnt(3.0, 6.0),
                pnt(9.0, 6.0),
                pnt(11.0, 8.0),
                pnt(21.0, 8.0),
                pnt(21.0, 19.0),
                pnt(3.0, 19.0),
            ]);
        }
        IconKind::FolderOpen => {
            closed(vec![
                pnt(3.0, 7.0),
                pnt(8.8, 7.0),
                pnt(10.8, 5.0),
                pnt(18.5, 5.0),
                pnt(18.5, 7.0),
            ]);
            closed(vec![
                pnt(3.0, 7.0),
                pnt(20.5, 7.0),
                pnt(18.8, 18.5),
                pnt(3.0, 18.5),
            ]);
        }
        IconKind::FolderPlus => {
            closed(vec![
                pnt(3.0, 6.0),
                pnt(9.0, 6.0),
                pnt(11.0, 8.0),
                pnt(21.0, 8.0),
                pnt(21.0, 19.0),
                pnt(3.0, 19.0),
            ]);
            seg((12.0, 11.0), (12.0, 16.5));
            seg((9.2, 13.75), (14.8, 13.75));
        }
        IconKind::Plus => {
            seg((12.0, 5.0), (12.0, 19.0));
            seg((5.0, 12.0), (19.0, 12.0));
        }
        IconKind::FileText => {
            closed(vec![
                pnt(6.0, 3.0),
                pnt(14.0, 3.0),
                pnt(19.0, 8.0),
                pnt(19.0, 21.0),
                pnt(6.0, 21.0),
            ]);
            line(vec![pnt(14.0, 3.0), pnt(14.0, 8.0), pnt(19.0, 8.0)]);
            seg((9.0, 12.0), (16.0, 12.0));
            seg((9.0, 15.5), (16.0, 15.5));
            seg((9.0, 18.5), (13.0, 18.5));
        }
        IconKind::Book => {
            closed(vec![
                pnt(4.0, 4.5),
                pnt(12.0, 6.5),
                pnt(20.0, 4.5),
                pnt(20.0, 18.5),
                pnt(12.0, 20.5),
                pnt(4.0, 18.5),
            ]);
            seg((12.0, 6.5), (12.0, 20.5));
        }
        IconKind::Users => {
            circle(9.0, 8.0, 3.4);
            line(vec![
                pnt(3.0, 19.5),
                pnt(3.0, 17.5),
                pnt(4.5, 14.5),
                pnt(8.0, 13.5),
                pnt(12.0, 13.5),
                pnt(14.5, 14.8),
            ]);
            line(vec![
                pnt(16.0, 5.0),
                pnt(18.5, 6.5),
                pnt(18.5, 10.0),
                pnt(16.5, 11.0),
            ]);
            line(vec![pnt(17.0, 13.8), pnt(20.5, 15.5), pnt(21.0, 19.5)]);
        }
        IconKind::Graduation => {
            line(vec![
                pnt(2.5, 9.5),
                pnt(12.0, 5.0),
                pnt(21.5, 9.5),
                pnt(12.0, 14.0),
                pnt(2.5, 9.5),
            ]);
            line(vec![
                pnt(6.0, 12.0),
                pnt(6.0, 17.0),
                pnt(12.0, 20.0),
                pnt(18.0, 17.0),
                pnt(18.0, 12.0),
            ]);
            seg((21.0, 10.0), (21.0, 16.5));
        }
        IconKind::Globe => {
            circle(12.0, 12.0, 8.5);
            ellipse(12.0, 12.0, 4.2, 8.5);
            seg((3.5, 12.0), (20.5, 12.0));
        }
        IconKind::Database => {
            ellipse(12.0, 6.0, 8.0, 3.0);
            line(vec![pnt(4.0, 6.0), pnt(4.0, 18.0)]);
            line(vec![pnt(20.0, 6.0), pnt(20.0, 18.0)]);
            line(vec![
                pnt(4.0, 18.0),
                pnt(6.5, 20.0),
                pnt(12.0, 20.6),
                pnt(17.5, 20.0),
                pnt(20.0, 18.0),
            ]);
            line(vec![
                pnt(4.0, 12.0),
                pnt(6.5, 14.0),
                pnt(12.0, 14.6),
                pnt(17.5, 14.0),
                pnt(20.0, 12.0),
            ]);
        }
        IconKind::FilePdf => {
            closed(vec![
                pnt(6.0, 3.0),
                pnt(14.0, 3.0),
                pnt(19.0, 8.0),
                pnt(19.0, 21.0),
                pnt(6.0, 21.0),
            ]);
            line(vec![pnt(14.0, 3.0), pnt(14.0, 8.0), pnt(19.0, 8.0)]);
            seg((8.5, 17.5), (8.5, 11.5));
            seg((8.5, 11.5), (10.0, 11.5));
            line(vec![
                pnt(10.0, 11.5),
                pnt(10.7, 12.4),
                pnt(10.0, 13.6),
                pnt(8.5, 13.6),
            ]);
            seg((12.5, 17.5), (12.5, 11.5));
            line(vec![
                pnt(12.5, 11.5),
                pnt(13.8, 11.5),
                pnt(14.5, 12.6),
                pnt(14.5, 16.2),
                pnt(13.8, 17.5),
                pnt(12.5, 17.5),
            ]);
        }
        IconKind::Quote => {
            line(vec![
                pnt(5.0, 15.5),
                pnt(6.5, 9.5),
                pnt(11.0, 9.5),
                pnt(11.0, 16.5),
                pnt(5.0, 16.5),
                pnt(5.0, 15.5),
            ]);
            line(vec![
                pnt(13.0, 15.5),
                pnt(14.5, 9.5),
                pnt(19.0, 9.5),
                pnt(19.0, 16.5),
                pnt(13.0, 16.5),
                pnt(13.0, 15.5),
            ]);
        }
        IconKind::Pen => {
            closed(vec![
                pnt(4.0, 20.0),
                pnt(4.8, 16.5),
                pnt(16.5, 4.8),
                pnt(19.2, 7.5),
                pnt(7.5, 19.2),
                pnt(4.0, 20.0),
            ]);
            seg((14.5, 6.8), (17.2, 9.5));
        }
        IconKind::Refresh => {
            line(vec![
                pnt(20.0, 11.0),
                pnt(19.2, 7.0),
                pnt(15.5, 4.5),
                pnt(11.0, 4.2),
                pnt(6.5, 6.0),
                pnt(4.2, 10.0),
                pnt(4.0, 14.0),
                pnt(6.5, 18.0),
                pnt(11.5, 19.8),
                pnt(17.5, 18.5),
                pnt(20.0, 14.5),
            ]);
            line(vec![pnt(20.2, 4.0), pnt(20.0, 10.0), pnt(15.0, 9.5)]);
        }
        IconKind::Search => {
            circle(10.5, 10.5, 6.5);
            seg((15.4, 15.4), (20.5, 20.5));
        }
        IconKind::Filter => {
            closed(vec![
                pnt(3.5, 5.0),
                pnt(20.5, 5.0),
                pnt(14.0, 12.5),
                pnt(14.0, 18.5),
                pnt(10.0, 20.0),
                pnt(10.0, 12.5),
            ]);
        }
        IconKind::Tag => {
            closed(vec![
                pnt(3.5, 12.5),
                pnt(3.5, 4.5),
                pnt(11.5, 4.5),
                pnt(20.0, 13.0),
                pnt(13.0, 20.0),
            ]);
            p.circle_filled(pnt(7.5, 8.0), 1.25 * u, color);
        }
        IconKind::Copy => {
            p.rect_stroke(
                Rect::from_min_max(pnt(9.0, 9.0), pnt(20.0, 20.5)),
                1.5 * u,
                st,
                StrokeKind::Inside,
            );
            line(vec![
                pnt(15.0, 9.0),
                pnt(15.0, 3.5),
                pnt(4.0, 3.5),
                pnt(4.0, 15.0),
                pnt(9.0, 15.0),
            ]);
        }
        IconKind::CheckList => {
            closed(vec![
                pnt(5.0, 4.5),
                pnt(9.0, 4.5),
                pnt(9.0, 3.0),
                pnt(15.0, 3.0),
                pnt(15.0, 4.5),
                pnt(19.0, 4.5),
                pnt(19.0, 20.5),
                pnt(5.0, 20.5),
            ]);
            line(vec![pnt(8.5, 12.0), pnt(10.8, 14.3), pnt(15.8, 9.5)]);
        }
        IconKind::Export => {
            closed(rect_pts(&pnt, 4.0, 10.0, 14.0, 20.0));
            seg((12.0, 3.5), (20.5, 3.5));
            seg((20.5, 3.5), (20.5, 12.0));
            seg((20.5, 3.5), (10.0, 14.0));
        }
        IconKind::Import => {
            closed(rect_pts(&pnt, 4.0, 10.0, 20.0, 20.0));
            seg((12.0, 3.0), (12.0, 15.5));
            seg((7.5, 11.0), (12.0, 15.5));
            seg((12.0, 15.5), (16.5, 11.0));
        }
        IconKind::Link => {
            line(vec![
                pnt(10.0, 14.0),
                pnt(14.5, 9.5),
                pnt(15.5, 6.5),
                pnt(18.0, 4.0),
                pnt(20.0, 4.5),
                pnt(20.5, 7.0),
                pnt(18.0, 10.0),
                pnt(15.5, 12.5),
            ]);
            line(vec![
                pnt(14.0, 10.0),
                pnt(9.5, 14.5),
                pnt(8.5, 17.5),
                pnt(6.0, 20.0),
                pnt(4.0, 19.5),
                pnt(3.5, 17.0),
                pnt(6.0, 14.0),
                pnt(8.5, 11.5),
            ]);
        }
        IconKind::Undo => {
            line(vec![
                pnt(4.5, 8.5),
                pnt(20.0, 8.5),
                pnt(20.0, 17.5),
                pnt(8.0, 17.5),
                pnt(5.0, 14.5),
            ]);
            line(vec![pnt(8.5, 4.0), pnt(4.0, 8.5), pnt(8.5, 13.0)]);
        }
        IconKind::Redo => {
            line(vec![
                pnt(19.5, 8.5),
                pnt(4.0, 8.5),
                pnt(4.0, 17.5),
                pnt(16.0, 17.5),
                pnt(19.0, 14.5),
            ]);
            line(vec![pnt(15.5, 4.0), pnt(20.0, 8.5), pnt(15.5, 13.0)]);
        }
        IconKind::Check => {
            line(vec![pnt(4.5, 12.5), pnt(9.8, 17.8), pnt(19.5, 6.5)]);
        }
        IconKind::Close => {
            seg((6.0, 6.0), (18.0, 18.0));
            seg((18.0, 6.0), (6.0, 18.0));
        }
        IconKind::Settings => {
            circle(12.0, 12.0, 3.2);
            for k in 0..8 {
                let angle = ((k as f32) * std::f32::consts::PI) / 4.0;
                let (sin, cos) = angle.sin_cos();
                p.line_segment(
                    [
                        pnt(12.0 + 5.2 * cos, 12.0 + 5.2 * sin),
                        pnt(12.0 + 8.6 * cos, 12.0 + 8.6 * sin),
                    ],
                    thin,
                );
            }
            circle(12.0, 12.0, 7.5);
        }
        IconKind::Info => {
            circle(12.0, 12.0, 8.5);
            seg((12.0, 11.0), (12.0, 16.5));
            p.circle_filled(pnt(12.0, 7.5), 1.1 * u, color);
        }
        IconKind::Keyboard => {
            p.rect_stroke(
                Rect::from_min_max(pnt(2.5, 6.5), pnt(21.5, 18.0)),
                1.5 * u,
                st,
                StrokeKind::Inside,
            );
            for (x, y) in [(5.5, 10.0), (9.0, 10.0), (12.5, 10.0), (16.0, 10.0)] {
                p.line_segment([pnt(x, y), pnt(x + 1.2, y)], thin);
            }
            seg((7.0, 14.5), (17.0, 14.5));
        }
        IconKind::PanelLeft => {
            p.rect_stroke(
                Rect::from_min_max(pnt(3.0, 4.5), pnt(21.0, 19.5)),
                1.5 * u,
                st,
                StrokeKind::Inside,
            );
            seg((9.0, 4.8), (9.0, 19.2));
        }
        IconKind::PanelRight => {
            p.rect_stroke(
                Rect::from_min_max(pnt(3.0, 4.5), pnt(21.0, 19.5)),
                1.5 * u,
                st,
                StrokeKind::Inside,
            );
            seg((15.0, 4.8), (15.0, 19.2));
        }
        IconKind::Sun => {
            circle(12.0, 12.0, 4.2);
            for k in 0..8 {
                let angle = ((k as f32) * std::f32::consts::PI) / 4.0;
                let (sin, cos) = angle.sin_cos();
                p.line_segment(
                    [
                        pnt(12.0 + 6.6 * cos, 12.0 + 6.6 * sin),
                        pnt(12.0 + 9.2 * cos, 12.0 + 9.2 * sin),
                    ],
                    thin,
                );
            }
        }
        IconKind::Moon => {
            let mut pts = Vec::with_capacity(28);
            for i in 0..=16 {
                let t = -std::f32::consts::FRAC_PI_2
                    + ((i as f32) / 16.0) * std::f32::consts::TAU * 0.72;
                pts.push(pnt(13.5 + 8.0 * t.cos(), 12.0 + 8.0 * t.sin()));
            }
            for i in (0..=14).rev() {
                let t = -std::f32::consts::FRAC_PI_2 + 1.3 + ((i as f32) / 14.0) * 2.9;
                pts.push(pnt(15.2 + 5.6 * t.cos(), 10.8 + 6.6 * t.sin()));
            }
            closed(pts);
        }
        IconKind::Contrast => {
            circle(12.0, 12.0, 8.5);
            p.circle_filled(pnt(12.0, 12.0), 4.5 * u, color);
        }
        IconKind::SortAsc => {
            seg((12.0, 20.0), (12.0, 4.5));
            seg((6.0, 10.0), (12.0, 4.0));
            seg((12.0, 4.0), (18.0, 10.0));
        }
        IconKind::SortDesc => {
            seg((12.0, 4.0), (12.0, 19.5));
            seg((6.0, 14.0), (12.0, 20.0));
            seg((12.0, 20.0), (18.0, 14.0));
        }
        IconKind::Star => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10_u32 {
                let radius = if i.is_multiple_of(2) { 9.0 } else { 4.2 };
                let ang = -std::f32::consts::FRAC_PI_2 + ((i as f32) * std::f32::consts::PI) / 5.0;
                pts.push(pnt(12.0 + radius * ang.cos(), 12.5 + radius * ang.sin()));
            }
            closed(pts);
        }
        IconKind::Note => {
            closed(rect_pts(&pnt, 5.0, 3.5, 19.0, 20.5));
            seg((8.5, 8.0), (15.5, 8.0));
            seg((8.5, 12.0), (15.5, 12.0));
            seg((8.5, 16.0), (13.0, 16.0));
        }
        IconKind::OpenExternal => {
            line(vec![
                pnt(11.0, 4.5),
                pnt(4.5, 4.5),
                pnt(4.5, 19.5),
                pnt(19.5, 19.5),
                pnt(19.5, 13.0),
            ]);
            line(vec![pnt(13.5, 4.5), pnt(19.5, 4.5), pnt(19.5, 10.5)]);
            seg((19.0, 5.0), (10.5, 13.5));
        }
        IconKind::Word => {
            closed(vec![
                pnt(5.5, 3.0),
                pnt(14.5, 3.0),
                pnt(19.5, 7.5),
                pnt(19.5, 21.0),
                pnt(5.5, 21.0),
            ]);
            line(vec![pnt(14.5, 3.0), pnt(14.5, 7.5), pnt(19.5, 7.5)]);
            line(vec![
                pnt(8.0, 11.0),
                pnt(9.2, 17.0),
                pnt(12.0, 13.2),
                pnt(14.8, 17.0),
                pnt(16.0, 11.0),
            ]);
        }
        IconKind::FileX => {
            closed(vec![
                pnt(6.0, 3.0),
                pnt(14.5, 3.0),
                pnt(19.0, 7.5),
                pnt(19.0, 21.0),
                pnt(6.0, 21.0),
            ]);
            line(vec![pnt(14.5, 3.0), pnt(14.5, 7.5), pnt(19.0, 7.5)]);
            seg((9.5, 11.5), (15.0, 17.0));
            seg((15.0, 11.5), (9.5, 17.0));
        }
        IconKind::AlertCircle => {
            circle(12.0, 12.0, 9.0);
            seg((12.0, 7.5), (12.0, 13.0));
            p.circle_filled(pnt(12.0, 16.5), (1.15 * u).max(0.9), color);
        }
        IconKind::Calendar => {
            closed(rect_pts(&pnt, 3.5, 5.5, 20.5, 20.5));
            seg((3.5, 10.0), (20.5, 10.0));
            seg((8.0, 3.0), (8.0, 7.0));
            seg((16.0, 3.0), (16.0, 7.0));
            seg((8.0, 14.2), (10.5, 14.2));
            seg((13.5, 14.2), (16.0, 14.2));
            seg((8.0, 17.2), (10.5, 17.2));
        }
        IconKind::BookOpen => {
            line(vec![
                pnt(12.0, 6.5),
                pnt(7.0, 5.0),
                pnt(3.0, 6.5),
                pnt(3.0, 18.5),
                pnt(7.0, 17.5),
                pnt(12.0, 19.0),
            ]);
            line(vec![
                pnt(12.0, 6.5),
                pnt(17.0, 5.0),
                pnt(21.0, 6.5),
                pnt(21.0, 18.5),
                pnt(17.0, 17.5),
                pnt(12.0, 19.0),
            ]);
            seg((12.0, 6.5), (12.0, 19.0));
        }
        IconKind::Zap => {
            closed(vec![
                pnt(13.2, 2.5),
                pnt(4.8, 13.2),
                pnt(11.4, 13.2),
                pnt(10.4, 21.5),
                pnt(19.2, 10.4),
                pnt(12.6, 10.4),
            ]);
        }
        IconKind::Menu => {
            seg((4.0, 7.0), (20.0, 7.0));
            seg((4.0, 12.0), (20.0, 12.0));
            seg((4.0, 17.0), (14.5, 17.0));
        }
        IconKind::LayoutCards => {
            closed(rect_pts(&pnt, 3.5, 4.0, 20.5, 10.2));
            closed(rect_pts(&pnt, 3.5, 13.6, 20.5, 19.8));
            seg((7.0, 7.1), (14.5, 7.1));
            seg((7.0, 16.7), (12.5, 16.7));
        }
        IconKind::LayoutTable => {
            closed(rect_pts(&pnt, 3.5, 4.5, 20.5, 19.5));
            seg((3.5, 9.5), (20.5, 9.5));
            seg((3.5, 14.5), (20.5, 14.5));
            seg((9.5, 4.5), (9.5, 19.5));
        }
        IconKind::Layers => {
            closed(vec![
                pnt(12.0, 3.5),
                pnt(20.5, 8.2),
                pnt(12.0, 12.9),
                pnt(3.5, 8.2),
            ]);
            line(vec![pnt(3.5, 12.5), pnt(12.0, 17.2), pnt(20.5, 12.5)]);
            line(vec![pnt(3.5, 16.3), pnt(12.0, 21.0), pnt(20.5, 16.3)]);
        }
    }
}

/// Menggambar chevron (panah arah) yang dapat diputar sesuai `angle_rad` radian (`0` = kanan, `PI/2` = bawah).
pub(crate) fn paint_chevron(
    p: &Painter,
    center: Pos2,
    size: f32,
    angle_rad: f32,
    color: Color32,
    stroke_w: f32,
) {
    let (sin, cos) = angle_rad.sin_cos();
    let rot = |dx: f32, dy: f32| -> Pos2 {
        Pos2::new(
            center.x + (dx * cos - dy * sin) * size,
            center.y + (dx * sin + dy * cos) * size,
        )
    };
    let st = Stroke::new(stroke_w, color);
    p.line_segment([rot(-0.25, -0.36), rot(0.22, 0.0)], st);
    p.line_segment([rot(0.22, 0.0), rot(-0.25, 0.36)], st);
}

/// Menggambar segitiga kecil untuk penanda arah sort pada header tabel.
pub(crate) fn paint_sort_marker(p: &Painter, rect: Rect, ascending: bool, color: Color32) {
    let c = rect.center();
    let hw = rect.width() * 0.28;
    let hh = rect.height() * 0.26;
    let pts = if ascending {
        vec![
            Pos2::new(c.x, c.y - hh),
            Pos2::new(c.x - hw, c.y + hh),
            Pos2::new(c.x + hw, c.y + hh),
        ]
    } else {
        vec![
            Pos2::new(c.x - hw, c.y - hh),
            Pos2::new(c.x + hw, c.y - hh),
            Pos2::new(c.x, c.y + hh),
        ]
    };
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Memetakan tipe referensi CSL ke ikon dokumen yang sesuai.
pub(crate) fn icon_for_item_type(item_type: &sitasirs_core_model::ItemType) -> IconKind {
    match item_type.as_str() {
        "book" | "collection" => IconKind::Book,
        "chapter" | "entry" | "entry-dictionary" | "entry-encyclopedia" => IconKind::Book,
        "paper-conference" => IconKind::Users,
        "thesis" => IconKind::Graduation,
        "webpage" | "post" | "post-weblog" => IconKind::Globe,
        "dataset" | "software" => IconKind::Database,
        "manuscript" => IconKind::FilePdf,
        _ => IconKind::FileText,
    }
}

/// Indikator titik status solid sederhana (tanpa emoji, tanpa glow, tanpa bayangan).
pub fn paint_status_dot(ui: &mut egui::Ui, color: Color32, radius: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        egui::Vec2::new(radius * 2.0 + 4.0, radius * 2.0 + 4.0),
        egui::Sense::hover(),
    );
    ui.painter().circle_filled(rect.center(), radius, color);
    resp
}
