//! Hand-painted icons and rounded controls. Everything here uses the active palette and the
//! same hover/press language so the app reads as one system.
use crate::theme::{alpha, Palette};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Margin, Pos2, Rect, Response, RichText, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Chat,
    Sessions,
    Models,
    Usage,
    Settings,
    Command,
    Plus,
    Search,
    ChevronDown,
    ChevronRight,
    ArrowUp,
    ArrowDown,
    ArrowRight,
    Paperclip,
    Stop,
    Shield,
    Brain,
    Bolt,
    Plan,
    Target,
    Folder,
    Sidebar,
    X,
    Trash,
    Edit,
    Refresh,
    Check,
    Info,
    Alert,
    Lock,
    External,
    File,
    User,
    Copy,
    Save,
    Globe,
    More,
    Agents,
    Integrations,
    Mic,
    Broadcast,
    Workers,
    Download,
}

fn p(center: Pos2, u: f32, x: f32, y: f32) -> Pos2 {
    Pos2::new(center.x + x * u, center.y + y * u)
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    // Icon geometry is authored on an -8..=8 grid, so one grid unit is 1/16 of the icon box.
    let u = rect.width().min(rect.height()) / 16.0;
    let w = (1.55 * (u / 0.9).clamp(0.75, 1.2)).max(1.1);
    let s = Stroke::new(w, color);
    let thin = Stroke::new(w * 0.85, color);

    let line = |pts: &[(f32, f32)]| -> Vec<Pos2> { pts.iter().map(|&(x, y)| p(c, u, x, y)).collect() };
    let poly = |painter: &egui::Painter, pts: &[(f32, f32)]| {
        painter.add(Shape::line(line(pts), s));
    };
    let circle = |painter: &egui::Painter, x: f32, y: f32, r: f32| {
        painter.circle_stroke(p(c, u, x, y), r * u, thin);
    };
    let dot = |painter: &egui::Painter, x: f32, y: f32, r: f32| {
        painter.circle_filled(p(c, u, x, y), r * u, color);
    };
    let rect_outline = |painter: &egui::Painter, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32| {
        let r = Rect::from_min_max(p(c, u, x0, y0), p(c, u, x1, y1));
        painter.rect_stroke(r, CornerRadius::same((radius * u).round().clamp(0.0, 12.0) as u8), thin, StrokeKind::Inside);
    };

    match icon {
        Icon::Chat => {
            rect_outline(painter, -8.0, -7.0, 8.0, 4.0, 4.5);
            poly(painter, &[(-3.5, 4.0), (-4.5, 8.0), (0.0, 4.0)]);
            dot(painter, -3.5, -1.5, 1.0);
            dot(painter, 0.0, -1.5, 1.0);
            dot(painter, 3.5, -1.5, 1.0);
        }
        Icon::Sessions => {
            circle(painter, 0.0, 0.0, 8.0);
            poly(painter, &[(0.0, -4.5), (0.0, 0.0), (3.5, 2.2)]);
        }
        Icon::Models => {
            let big = [p(c, u, 0.0, -8.5), p(c, u, 0.0, 3.5)];
            painter.line_segment(big, s);
            let h = [p(c, u, -6.5, -2.0), p(c, u, 4.0, -2.0)];
            painter.line_segment(h, s);
            poly(painter, &[(0.0, -6.5), (2.0, -3.6), (4.0, -2.4), (2.0, -1.2), (0.0, 1.5)]);
            poly(painter, &[(0.0, -6.5), (-2.0, -3.6), (-4.0, -2.4), (-2.0, -1.2), (0.0, 1.5)]);
            dot(painter, 5.5, 5.5, 1.2);
            dot(painter, 7.0, -6.5, 0.9);
        }
        Icon::Usage => {
            // Three rounded bars rising from a shared baseline.
            let y_bottom = p(c, u, 0.0, 7.0).y;
            for (x, top) in [(-5.2, 1.5), (0.0, -4.5), (5.2, -1.5)] {
                let x_pix = p(c, u, x, 0.0).x;
                let y_top = p(c, u, 0.0, top).y;
                let bar = Rect::from_min_max(
                    Pos2::new(x_pix - 1.35 * u, y_top),
                    Pos2::new(x_pix + 1.35 * u, y_bottom),
                );
                painter.rect_filled(bar, CornerRadius::same((0.7 * u).round().max(1.0) as u8), color);
            }
        }
        Icon::Settings => {
            circle(painter, 0.0, 0.0, 3.0);
            circle(painter, 0.0, 0.0, 7.2);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let (sa, ca) = a.sin_cos();
                painter.line_segment([p(c, u, ca * 7.2, sa * 7.2), p(c, u, ca * 9.0, sa * 9.0)], thin);
            }
        }
        Icon::Command => {
            let r = 2.6;
            circle(painter, -5.0, -5.0, r);
            circle(painter, 5.0, -5.0, r);
            circle(painter, -5.0, 5.0, r);
            circle(painter, 5.0, 5.0, r);
            painter.line_segment([p(c, u, -5.0, -5.0), p(c, u, 5.0, -5.0)], thin);
            painter.line_segment([p(c, u, -5.0, 5.0), p(c, u, 5.0, 5.0)], thin);
            painter.line_segment([p(c, u, -5.0, -5.0), p(c, u, -5.0, 5.0)], thin);
            painter.line_segment([p(c, u, 5.0, -5.0), p(c, u, 5.0, 5.0)], thin);
        }
        Icon::Plus => {
            painter.line_segment([p(c, u, -6.5, 0.0), p(c, u, 6.5, 0.0)], s);
            painter.line_segment([p(c, u, 0.0, -6.5), p(c, u, 0.0, 6.5)], s);
        }
        Icon::Search => {
            circle(painter, -1.8, -1.8, 5.4);
            painter.line_segment([p(c, u, 2.5, 2.5), p(c, u, 7.2, 7.2)], s);
        }
        Icon::ChevronDown => poly(painter, &[(-4.8, -2.4), (0.0, 2.6), (4.8, -2.4)]),
        Icon::ChevronRight => poly(painter, &[(-2.4, -4.8), (2.6, 0.0), (-2.4, 4.8)]),
        Icon::ArrowUp => {
            poly(painter, &[(-5.0, 1.8), (0.0, -3.6), (5.0, 1.8)]);
            painter.line_segment([p(c, u, 0.0, -3.6), p(c, u, 0.0, 7.0)], s);
        }
        Icon::ArrowDown => {
            poly(painter, &[(-5.0, -1.8), (0.0, 3.6), (5.0, -1.8)]);
            painter.line_segment([p(c, u, 0.0, 3.6), p(c, u, 0.0, -7.0)], s);
        }
        Icon::ArrowRight => {
            poly(painter, &[(-2.0, -5.0), (3.5, 0.0), (-2.0, 5.0)]);
            painter.line_segment([p(c, u, -7.0, 0.0), p(c, u, 3.5, 0.0)], s);
        }
        Icon::Paperclip => {
            poly(
                painter,
                &[(-3.0, 2.0), (-3.0, -4.2), (-1.5, -6.0), (1.5, -6.0), (3.0, -4.2), (3.0, 3.8), (1.2, 6.2), (-2.0, 6.2), (-4.2, 4.0), (-4.2, -2.5)],
            );
            poly(painter, &[(0.0, -2.0), (0.0, 2.8), (-1.0, 3.6), (-2.0, 2.8)]);
        }
        Icon::Stop => {
            let r = Rect::from_center_size(c, Vec2::splat(u * 10.5));
            painter.rect_filled(r, CornerRadius::same((2.5 * u / 8.0) as u8), color);
        }
        Icon::Shield => {
            poly(painter, &[(0.0, -8.0), (6.8, -5.0), (6.2, 1.5), (3.6, 6.0), (0.0, 8.0), (-3.6, 6.0), (-6.2, 1.5), (-6.8, -5.0), (0.0, -8.0)]);
            poly(painter, &[(-2.6, -0.2), (-0.5, 2.0), (3.0, -2.2)]);
        }
        Icon::Brain => {
            poly(painter, &[(0.0, -7.0), (2.6, -3.8), (5.8, -2.2), (3.2, -0.2), (0.0, 1.8), (-3.2, -0.2), (-5.8, -2.2), (-2.6, -3.8), (0.0, -7.0)]);
            poly(painter, &[(0.0, -0.8), (2.6, 2.4), (5.8, 4.0), (3.2, 6.0), (0.0, 8.0), (-3.2, 6.0), (-5.8, 4.0), (-2.6, 2.4), (0.0, -0.8)]);
        }
        Icon::Bolt => {
            let pts = line(&[(2.0, -8.5), (-4.5, 1.0), (-0.4, 1.0), (-2.4, 8.5), (4.8, -1.8), (0.6, -1.8), (2.0, -8.5)]);
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Plan => {
            rect_outline(painter, -7.0, -8.0, 7.0, 8.0, 3.0);
            painter.line_segment([p(c, u, -3.8, -3.4), p(c, u, 3.8, -3.4)], thin);
            painter.line_segment([p(c, u, -3.8, 0.4), p(c, u, 3.8, 0.4)], thin);
            painter.line_segment([p(c, u, -3.8, 4.2), p(c, u, 1.4, 4.2)], thin);
        }
        Icon::Target => {
            circle(painter, 0.0, 0.0, 7.6);
            circle(painter, 0.0, 0.0, 3.8);
            dot(painter, 0.0, 0.0, 1.2);
        }
        Icon::Folder => {
            poly(painter, &[(-8.0, -5.2), (-2.6, -5.2), (-0.8, -3.0), (8.0, -3.0), (8.0, 6.4), (-8.0, 6.4), (-8.0, -5.2)]);
            painter.line_segment([p(c, u, -8.0, -0.6), p(c, u, 8.0, -0.6)], thin);
        }
        Icon::Sidebar => {
            rect_outline(painter, -8.0, -6.5, 8.0, 6.5, 2.6);
            painter.line_segment([p(c, u, -2.2, -6.5), p(c, u, -2.2, 6.5)], thin);
        }
        Icon::X => {
            painter.line_segment([p(c, u, -5.2, -5.2), p(c, u, 5.2, 5.2)], s);
            painter.line_segment([p(c, u, 5.2, -5.2), p(c, u, -5.2, 5.2)], s);
        }
        Icon::Trash => {
            rect_outline(painter, -4.8, -3.4, 4.8, 7.4, 2.0);
            painter.line_segment([p(c, u, -6.6, -4.8), p(c, u, 6.6, -4.8)], s);
            poly(painter, &[(-2.2, -4.8), (-1.4, -7.0), (1.4, -7.0), (2.2, -4.8)]);
            painter.line_segment([p(c, u, -1.4, -0.8), p(c, u, -1.4, 4.8)], thin);
            painter.line_segment([p(c, u, 1.4, -0.8), p(c, u, 1.4, 4.8)], thin);
        }
        Icon::Edit => {
            poly(painter, &[(-5.8, 5.8), (-4.8, 2.2), (3.2, -5.8), (6.0, -3.0), (-2.0, 5.0), (-5.8, 5.8)]);
            painter.line_segment([p(c, u, 1.6, -4.2), p(c, u, 4.4, -1.4)], thin);
        }
        Icon::Refresh => {
            let pts: Vec<Pos2> = (0..26)
                .map(|i| {
                    let a = 0.55 + i as f32 / 25.0 * 4.9;
                    p(c, u, a.cos() * 6.1, a.sin() * 6.1)
                })
                .collect();
            painter.add(Shape::line(pts, s));
            poly(painter, &[(3.2, -7.0), (8.0, -5.6), (5.2, -1.6)]);
        }
        Icon::Check => poly(painter, &[(-6.2, 0.4), (-2.0, 4.6), (6.2, -4.4)]),
        Icon::Info => {
            circle(painter, 0.0, 0.0, 7.8);
            painter.line_segment([p(c, u, 0.0, -1.2), p(c, u, 0.0, 4.8)], s);
            dot(painter, 0.0, -4.4, 1.1);
        }
        Icon::Alert => {
            poly(painter, &[(0.0, -8.0), (8.2, 7.0), (-8.2, 7.0), (0.0, -8.0)]);
            painter.line_segment([p(c, u, 0.0, -2.6), p(c, u, 0.0, 3.2)], s);
            dot(painter, 0.0, 5.2, 0.9);
        }
        Icon::Lock => {
            rect_outline(painter, -6.0, -1.0, 6.0, 7.4, 2.4);
            poly(painter, &[(-4.0, -1.0), (-4.0, -4.2), (-2.5, -7.0), (0.0, -7.8), (2.5, -7.0), (4.0, -4.2), (4.0, -1.0)]);
            dot(painter, 0.0, 3.0, 1.2);
        }
        Icon::External => {
            poly(painter, &[(-1.0, -7.0), (-7.0, -7.0), (-7.0, 7.0), (7.0, 7.0), (7.0, 1.0)]);
            poly(painter, &[(-0.5, 0.5), (7.0, -7.0)]);
            poly(painter, &[(0.6, -7.0), (7.0, -7.0), (7.0, -0.6)]);
        }
        Icon::File => {
            poly(painter, &[(-6.0, -8.0), (1.8, -8.0), (6.2, -3.6), (6.2, 8.0), (-6.0, 8.0), (-6.0, -8.0)]);
            poly(painter, &[(1.8, -8.0), (1.8, -3.6), (6.2, -3.6)]);
            painter.line_segment([p(c, u, -3.4, 1.4), p(c, u, 3.6, 1.4)], thin);
            painter.line_segment([p(c, u, -3.4, 4.6), p(c, u, 1.6, 4.6)], thin);
        }
        Icon::User => {
            circle(painter, 0.0, -3.6, 3.2);
            poly(painter, &[(-6.8, 7.6), (-6.0, 3.4), (-3.2, 1.0), (3.2, 1.0), (6.0, 3.4), (6.8, 7.6)]);
        }
        Icon::Copy => {
            rect_outline(painter, -2.4, -2.4, 7.2, 7.2, 2.2);
            poly(painter, &[(-2.4, -1.6), (-7.2, -1.6), (-7.2, -7.2), (-1.6, -7.2), (-1.6, -2.4)]);
        }
        Icon::Save => {
            poly(painter, &[(-7.0, -7.0), (4.2, -7.0), (7.0, -4.2), (7.0, 7.0), (-7.0, 7.0), (-7.0, -7.0)]);
            rect_outline(painter, -3.8, -7.0, 2.8, -2.0, 1.0);
            rect_outline(painter, -4.4, 1.6, 4.4, 7.0, 1.0);
        }
        Icon::Globe => {
            circle(painter, 0.0, 0.0, 7.8);
            let pts: Vec<Pos2> = (0..25)
                .map(|i| {
                    let a = i as f32 / 24.0 * std::f32::consts::TAU;
                    p(c, u, a.cos() * 7.8, a.sin() * 7.8)
                })
                .collect();
            painter.add(Shape::line(pts, thin));
            painter.line_segment([p(c, u, 0.0, -7.8), p(c, u, 0.0, 7.8)], thin);
            let pts2: Vec<Pos2> = (0..25)
                .map(|i| {
                    let a = i as f32 / 24.0 * std::f32::consts::TAU;
                    p(c, u, a.cos() * 3.4, a.sin() * 7.4)
                })
                .collect();
            painter.add(Shape::line(pts2, thin));
            let pts3: Vec<Pos2> = (0..17)
                .map(|i| {
                    let a = i as f32 / 16.0 * std::f32::consts::TAU;
                    p(c, u, a.cos() * 7.4, a.sin() * 3.1)
                })
                .collect();
            painter.add(Shape::line(pts3, thin));
        }
        Icon::More => {
            dot(painter, -5.2, 0.0, 1.35);
            dot(painter, 0.0, 0.0, 1.35);
            dot(painter, 5.2, 0.0, 1.35);
        }
        Icon::Agents => {
            circle(painter, -5.0, -4.2, 2.6);
            circle(painter, 5.2, -3.4, 2.6);
            circle(painter, 0.2, 5.4, 2.6);
            poly(painter, &[(-3.4, -2.2), (-0.6, 3.2)]);
            poly(painter, &[(3.6, -1.6), (1.2, 3.2)]);
            poly(painter, &[(-2.8, -4.0), (2.8, -3.5)]);
        }
        Icon::Integrations => {
            rect_outline(painter, -7.0, -7.0, -1.0, -1.0, 1.6);
            rect_outline(painter, 1.0, -7.0, 7.0, -1.0, 1.6);
            rect_outline(painter, -7.0, 1.0, -1.0, 7.0, 1.6);
            circle(painter, 3.8, 3.8, 3.0);
            dot(painter, 3.8, 3.8, 1.2);
        }
        Icon::Mic => {
            rect_outline(painter, -3.0, -8.0, 3.0, 1.0, 3.0);
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (0.15 + 0.7 * i as f32 / 16.0);
                    p(c, u, -6.2 * a.cos(), 1.0 + 6.2 * a.sin())
                })
                .collect();
            painter.add(Shape::line(pts, thin));
            poly(painter, &[(0.0, 7.2), (0.0, 8.6)]);
            poly(painter, &[(-3.2, 8.6), (3.2, 8.6)]);
        }
        Icon::Workers => {
            rect_outline(painter, -7.6, -7.2, 7.6, 2.4, 2.2);
            poly(painter, &[(-7.0, 4.4), (-7.0, 7.2), (0.0, 7.2)]);
            poly(painter, &[(1.0, 4.4), (1.0, 7.2), (7.0, 7.2), (7.0, 4.4)]);
            dot(painter, -4.4, -2.4, 1.1);
            poly(painter, &[(-1.8, -2.4), (4.2, -2.4)]);
        }
        Icon::Download => {
            poly(painter, &[(0.0, -7.4), (0.0, 2.6)]);
            poly(painter, &[(-4.0, -1.2), (0.0, 2.8), (4.0, -1.2)]);
            poly(painter, &[(-6.6, 4.4), (-6.6, 7.2), (6.6, 7.2), (6.6, 4.4)]);
        }
        Icon::Broadcast => {
            dot(painter, 0.0, 0.0, 1.9);
            for radius in [4.6_f32, 7.6_f32] {
                let outer: Vec<Pos2> = (0..=10)
                    .map(|i| {
                        let a = -0.85 + 1.7 * i as f32 / 10.0;
                        p(c, u, radius * a.cos(), radius * a.sin())
                    })
                    .collect();
                painter.add(Shape::line(outer, thin));
                let inner: Vec<Pos2> = (0..=10)
                    .map(|i| {
                        let a = std::f32::consts::PI - 0.85 + 1.7 * i as f32 / 10.0;
                        p(c, u, radius * a.cos(), radius * a.sin())
                    })
                    .collect();
                painter.add(Shape::line(inner, thin));
            }
        }
    }
}

pub fn icon(ui: &mut Ui, which: Icon, size: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_icon(ui.painter(), rect, which, color);
    response
}

pub fn icon_button(ui: &mut Ui, which: Icon, active: bool, enabled: bool, tooltip: &str) -> Response {
    let size = 34.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), sense);
    let hover = ui.ctx().animate_bool_with_time(response.id.with("h"), response.hovered() && enabled, 0.12);
    let pal = ui.palette();
    if active {
        ui.painter().rect_filled(rect, CornerRadius::same(10), alpha(pal.accent, 38));
        ui.painter().rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, alpha(pal.accent, 110)), StrokeKind::Inside);
    } else if hover > 0.0 {
        ui.painter().rect_filled(rect, CornerRadius::same(10), alpha(pal.surface3, (hover * 230.0) as u8));
    }
    let color = if !enabled {
        pal.dim
    } else if active || response.hovered() {
        pal.text
    } else {
        pal.text2
    };
    paint_icon(ui.painter(), rect.shrink(8.5), which, color);
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

fn measure(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), font, Color32::WHITE).size().x)
}

/// A compact composer chip. Returns click response (disabled chips only hover).
pub fn chip(
    ui: &mut Ui,
    which: Icon,
    label: &str,
    active: bool,
    caret: bool,
    enabled: bool,
    tooltip: &str,
) -> Response {
    let pal = ui.palette();
    let font = FontId::new(12.8, egui::FontFamily::Proportional);
    let tw = measure(ui, label, font.clone());
    let height = 32.0;
    let width = 11.0 + 15.0 + 7.0 + tw + if caret { 15.0 } else { 2.0 } + 9.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let hover = ui.ctx().animate_bool_with_time(response.id.with("h"), response.hovered() && enabled, 0.1);
    let bg_lift = ui.ctx().animate_bool_with_time(response.id.with("a"), active, 0.15);
    let fill = if active {
        alpha(pal.accent, (32.0 + 12.0 * hover) as u8)
    } else if hover > 0.0 {
        alpha(pal.surface3, (170.0 + 70.0 * hover) as u8)
    } else {
        alpha(pal.surface2, 160)
    };
    let stroke = if active {
        alpha(pal.accent, (110.0 + 60.0 * hover) as u8)
    } else if hover > 0.0 {
        alpha(pal.line_strong, (180.0 + 60.0 * hover) as u8)
    } else {
        alpha(pal.line, 205)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
    ui.painter().rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, stroke), StrokeKind::Inside);
    let color = if !enabled {
        pal.dim
    } else if active {
        pal.text
    } else if response.hovered() {
        pal.text
    } else {
        pal.text2
    };
    let icon_rect = Rect::from_min_size(Pos2::new(rect.left() + 11.0, rect.center().y - 7.5), Vec2::splat(15.0));
    paint_icon(ui.painter(), icon_rect, which, if active { pal.accent2 } else { color });
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, color);
    let text_pos = Pos2::new(icon_rect.right() + 7.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(text_pos, galley, color);
    if caret {
        let cr = Rect::from_center_size(Pos2::new(rect.right() - 14.5, rect.center().y), Vec2::splat(11.0));
        paint_icon(ui.painter(), cr, Icon::ChevronDown, alpha(color, 190));
    }
    let _ = bg_lift;
    if tooltip.is_empty() || !enabled {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(ui: &mut Ui, label: &str, kind: ButtonKind, enabled: bool) -> Response {
    button_icon(ui, None, label, kind, enabled)
}

pub fn button_icon(ui: &mut Ui, which: Option<Icon>, label: &str, kind: ButtonKind, enabled: bool) -> Response {
    let pal = ui.palette();
    let font = FontId::new(13.5, egui::FontFamily::Proportional);
    let tw = measure(ui, label, font.clone());
    let icon_w = if which.is_some() { 15.0 + 7.0 } else { 0.0 };
    let height = 36.0;
    let width = (17.0 + icon_w + tw + 17.0).max(38.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let hover = ui.ctx().animate_bool_with_time(response.id.with("h"), response.hovered() && enabled, 0.1);
    let press = response.is_pointer_button_down_on() && enabled;

    let (fill, stroke, text_color, icon_color) = match kind {
        ButtonKind::Primary => (
            if enabled {
                Color32::from_rgb(
                    (pal.accent.r() as f32 * (1.0 + 0.08 * hover)) as u8,
                    (pal.accent.g() as f32 * (1.0 + 0.08 * hover)) as u8,
                    (pal.accent.b() as f32 * (1.0 + 0.08 * hover)) as u8,
                )
            } else {
                alpha(pal.surface3, 190)
            },
            Stroke::new(1.0, alpha(Color32::WHITE, if enabled { 36 } else { 18 })),
            if enabled { Color32::from_rgb(14, 9, 22) } else { pal.dim },
            if enabled { Color32::from_rgb(14, 9, 22) } else { pal.dim },
        ),
        ButtonKind::Secondary => (
            alpha(pal.surface2, (220.0 + 20.0 * hover) as u8),
            Stroke::new(1.0, if enabled { alpha(pal.line_strong, (170.0 + 70.0 * hover) as u8) } else { pal.line }),
            if enabled { pal.text } else { pal.dim },
            if enabled { pal.text2 } else { pal.dim },
        ),
        ButtonKind::Ghost => (
            if hover > 0.0 { alpha(pal.surface3, (hover * 220.0) as u8) } else { Color32::TRANSPARENT },
            Stroke::NONE,
            if enabled { if response.hovered() { pal.text } else { pal.text2 } } else { pal.dim },
            if enabled { pal.text2 } else { pal.dim },
        ),
        ButtonKind::Danger => (
            if hover > 0.0 { alpha(pal.red, (26.0 + 20.0 * hover) as u8) } else { alpha(pal.red, 16) },
            Stroke::new(1.0, alpha(pal.red, 110)),
            if enabled { pal.red } else { pal.dim },
            if enabled { pal.red } else { pal.dim },
        ),
    };
    let offset = if press { 1.0 } else { 0.0 };
    let r = rect.translate(Vec2::new(0.0, offset));
    ui.painter().rect_filled(r, CornerRadius::same(10), fill);
    if stroke.width > 0.0 {
        ui.painter().rect_stroke(r, CornerRadius::same(10), stroke, StrokeKind::Inside);
    }
    let content_w = icon_w + tw;
    let mut x = r.center().x - content_w / 2.0;
    if let Some(ic) = which {
        let ir = Rect::from_min_size(Pos2::new(x, r.center().y - 7.0), Vec2::splat(14.0));
        paint_icon(ui.painter(), ir, ic, icon_color);
        x += 21.0;
    }
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_color);
    ui.painter().galley(
        Pos2::new(x, r.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    response
}

/// Animated pill switch. Mutates `on` and returns the click response.
pub fn switch(ui: &mut Ui, on: &mut bool, enabled: bool) -> Response {
    let pal = ui.palette();
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(response.id.with("t"), *on, 0.14);
    let fill = if *on {
        alpha(pal.accent, (140.0 + 40.0 * t) as u8)
    } else {
        pal.surface3
    };
    ui.painter().rect_filled(rect, CornerRadius::same(11), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(1.0, if *on { alpha(pal.accent, 190) } else { pal.line_strong }),
        StrokeKind::Inside,
    );
    let knob_x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
    ui.painter().circle_filled(Pos2::new(knob_x, rect.center().y), 7.4, if *on { Color32::WHITE } else { pal.text2 });
    response
}

pub fn eyebrow(ui: &mut Ui, text: &str, color: Color32) {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: FontId::new(10.8, egui::FontFamily::Proportional),
            color,
            extra_letter_spacing: 1.65,
            ..Default::default()
        },
    );
    ui.add(egui::Label::new(job));
}

/// Wrapped body copy with a generous, consistent line height.
pub fn paragraph(ui: &mut Ui, text: &str, size: f32, color: Color32, max_width: f32) {
    let mut job = egui::text::LayoutJob::default();
    // Never ask for more width than the enclosing layout actually has: fixed wrap widths
    // silently push text past the right edge in narrow windows.
    let avail = ui.available_width();
    let width = if avail.is_finite() && avail > 1.0 { max_width.min(avail) } else { max_width };
    job.wrap.max_width = width.max(80.0);
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: FontId::new(size, egui::FontFamily::Proportional),
            color,
            line_height: Some((size * 1.5).round()),
            ..Default::default()
        },
    );
    ui.add(egui::Label::new(job));
}

pub fn badge(ui: &mut Ui, text: &str, color: Color32) -> Response {
    egui::Frame::new()
        .fill(alpha(color, 24))
        .stroke(Stroke::new(1.0, alpha(color, 80)))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(text).size(10.8).color(color)));
        })
        .response
}

pub fn stat_card(
    ui: &mut Ui,
    width: f32,
    label: &str,
    value: &str,
    small: &str,
    highlight: bool,
) {
    let pal = ui.palette();
    let fill = if highlight {
        Color32::from_rgb(18, 14, 29)
    } else {
        alpha(pal.surface, 235)
    };
    let stroke = if highlight {
        Stroke::new(1.0, alpha(pal.accent, 70))
    } else {
        Stroke::new(1.0, pal.line)
    };
    let w = width.max(130.0);
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(18, 16))
        .show(ui, |ui| {
            ui.set_width(w - 38.0);
            ui.set_min_height(60.0);
            eyebrow(ui, label, if highlight { pal.accent2 } else { pal.muted });
            ui.add_space(7.0);
            ui.horizontal(|ui| {
                let chars = value.chars().count();
                let size = if chars > 14 {
                    18.0
                } else if chars > 10 {
                    22.0
                } else {
                    25.5
                };
                ui.add(egui::Label::new(RichText::new(value).font(pal.display(size)).color(pal.text)).truncate());
                if !small.is_empty() {
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(small).size(11.2).color(pal.muted)));
                }
            });
        });
}

pub fn empty_state(ui: &mut Ui, which: Icon, title: &str, desc: &str) {
    let pal = ui.palette();
    ui.vertical_centered(|ui| {
        ui.add_space(26.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 22.0, alpha(pal.accent, 24));
        paint_icon(ui.painter(), rect.shrink(12.0), which, pal.accent2);
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(title).font(pal.display(18.0)).color(pal.text)));
        ui.add_space(4.0);
        paragraph(ui, desc, 12.6, pal.muted, 360.0);
        ui.add_space(20.0);
    });
}

pub fn spinner(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let pal = ui.palette();
    let t = ui.input(|i| i.time) as f32;
    let center = rect.center();
    let radius = size * 0.36;
    for i in 0..10 {
        let a = t * 4.0 + i as f32 * 0.42;
        let (sa, ca) = a.sin_cos();
        let alpha_v = ((i as f32 + 1.0) / 10.0 * 255.0) as u8;
        ui.painter().circle_filled(
            Pos2::new(center.x + ca * radius, center.y + sa * radius),
            (size * 0.075).max(1.2),
            alpha(pal.accent, alpha_v),
        );
    }
    ui.ctx().request_repaint();
}

pub fn progress_bar(ui: &mut Ui, width: f32, ratio: f32, color: Color32) {
    let pal = ui.palette();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 6.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(3), pal.surface3);
    let r = ratio.clamp(0.0, 1.0);
    if r > 0.0 {
        let fill = Rect::from_min_size(rect.min, Vec2::new((rect.width() * r).max(4.0), rect.height()));
        ui.painter().rect_filled(fill, CornerRadius::same(3), color);
    }
}

pub trait UiPalette {
    fn palette(&self) -> Palette;
}

impl UiPalette for Ui {
    fn palette(&self) -> Palette {
        self.ctx().data(|d| d.get_temp::<Palette>(egui::Id::unique("nyx-palette")))
            .unwrap_or_else(|| Palette::new("violet", "constellation"))
    }
}

pub fn kbd(ui: &mut Ui, text: &str) {
    let pal = ui.palette();
    egui::Frame::new()
        .fill(alpha(pal.surface3, 180))
        .stroke(Stroke::new(1.0, pal.line))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(text).font(pal.mono(11.0)).color(pal.text2)));
        });
}

#[allow(dead_code)]
pub fn desaturate(c: Color32, f: f32) -> Color32 {
    let l = (c.r() as f32 * 0.3 + c.g() as f32 * 0.59 + c.b() as f32 * 0.11) / 255.0;
    let v = (l * f * 255.0) as u8;
    Color32::from_rgb(v, v, v)
}
