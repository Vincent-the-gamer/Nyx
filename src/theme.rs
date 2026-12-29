//! Nyx visual system: midnight grounds, white type, violet light, and custom fonts.
use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Pos2, Rect,
    Stroke, Style, TextStyle, Visuals,
};
use std::sync::Arc;

pub const FONT_DISPLAY: &str = "display";
pub const FONT_CONTENT: &str = "content";

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub surface3: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub muted: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent2: Color32,
    pub accent3: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub red: Color32,
    pub blue: Color32,
}

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

impl Palette {
    pub fn new(accent: &str, background: &str) -> Self {
        let (accent, accent2, accent3) = match accent {
            "orchid" => (
                Color32::from_rgb(215, 92, 230),
                Color32::from_rgb(245, 143, 199),
                Color32::from_rgb(142, 107, 255),
            ),
            "plasma" => (
                Color32::from_rgb(143, 100, 255),
                Color32::from_rgb(83, 199, 247),
                Color32::from_rgb(190, 128, 255),
            ),
            _ => (
                Color32::from_rgb(169, 112, 255),
                Color32::from_rgb(228, 112, 245),
                Color32::from_rgb(108, 124, 255),
            ),
        };
        let bg = match background {
            "aurora" => Color32::from_rgb(5, 6, 12),
            "plain" => Color32::from_rgb(7, 7, 11),
            _ => Color32::from_rgb(5, 5, 10),
        };
        Self {
            bg,
            surface: Color32::from_rgb(17, 16, 26),
            surface2: Color32::from_rgb(25, 23, 37),
            surface3: Color32::from_rgb(35, 32, 51),
            line: Color32::from_rgb(43, 40, 59),
            line_strong: Color32::from_rgb(74, 67, 102),
            text: Color32::from_rgb(247, 244, 253),
            text2: Color32::from_rgb(217, 211, 233),
            muted: Color32::from_rgb(168, 162, 190),
            dim: Color32::from_rgb(126, 120, 152),
            accent,
            accent2,
            accent3,
            green: Color32::from_rgb(106, 232, 176),
            amber: Color32::from_rgb(255, 201, 107),
            red: Color32::from_rgb(255, 110, 125),
            blue: Color32::from_rgb(118, 174, 255),
        }
    }

    pub fn display(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(FONT_DISPLAY.into()))
    }

    pub fn mono(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Monospace)
    }

    /// Monospaced transcript/content family: JetBrains Mono for Latin glyphs with Chinese
    /// kept on Noto Sans SC. Use this for reasoning, markdown bodies and tool I/O.
    pub fn content(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(FONT_CONTENT.into()))
    }

    pub fn body(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Proportional)
    }
}

// All faces ship inside the binary so typography is identical on Windows, macOS and Linux.
// Licences: SIL Open Font License 1.1 (see assets/fonts/OFL-*.txt).
const PLUS_JAKARTA_SANS_MEDIUM: &[u8] = include_bytes!("../assets/fonts/PlusJakartaSans-Medium.ttf");
const SPACE_GROTESK_BOLD: &[u8] = include_bytes!("../assets/fonts/SpaceGrotesk-Bold.ttf");
const JETBRAINS_MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf");
const NOTO_SANS_SC_MEDIUM: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Medium.ttf");
const NOTO_SANS_SC_BOLD: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Bold.ttf");

/// Register bundled faces: Plus Jakarta Sans Medium + Noto Sans SC Medium for interface text,
/// Space Grotesk Bold + Noto Sans SC Bold for display type, and JetBrains Mono for content/code
/// (with Chinese fallback pinned to Noto Sans SC).
/// Chinese fallbacks are present in every family, so mixed-language text looks deliberate
/// even when the interface is English. Egui's own families stay at the tail for emoji/rare glyphs.
pub fn setup_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let mut register = |name: &str, bytes: &'static [u8]| {
        defs.font_data.insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
        name.to_string()
    };

    let body = register("nyx-body", PLUS_JAKARTA_SANS_MEDIUM);
    let display = register("nyx-display", SPACE_GROTESK_BOLD);
    let cjk_bold = register("nyx-display-cjk", NOTO_SANS_SC_BOLD);
    let sans_cjk = register("nyx-cjk", NOTO_SANS_SC_MEDIUM);
    let mono = register("nyx-mono", JETBRAINS_MONO);

    let families = &mut defs.families;

    let prop = families.entry(FontFamily::Proportional).or_default();
    let mut stack = vec![body.clone(), sans_cjk.clone()];
    stack.append(prop);
    *prop = stack;

    let mono_defaults = families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let mut mono_stack = vec![mono.clone(), sans_cjk.clone()];
    mono_stack.extend(mono_defaults);
    *families.entry(FontFamily::Monospace).or_default() = mono_stack.clone();
    families.insert(FontFamily::Name(FONT_CONTENT.into()), mono_stack);

    let mut display_stack = vec![display, cjk_bold, sans_cjk];
    if let Some(default_display) = families.get(&FontFamily::Name(FONT_DISPLAY.into())) {
        display_stack.extend(default_display.clone());
    }
    if let Some(default_prop) = families.get(&FontFamily::Proportional) {
        // Proportional already ends with egui's built-ins; skip duplicating our own prefix.
        display_stack.extend(default_prop.iter().skip(2).cloned());
    }
    families.insert(FontFamily::Name(FONT_DISPLAY.into()), display_stack);

    ctx.set_fonts(defs);
}

pub fn corner(radius: u8) -> CornerRadius {
    CornerRadius::same(radius)
}

pub fn popup_frame(pal: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgb(13, 12, 20))
        .stroke(Stroke::new(1.0, pal.line_strong))
        .corner_radius(corner(14))
        .inner_margin(Margin::same(6))
        .shadow(egui::epaint::Shadow {
            offset: [0, 16],
            blur: 36,
            spread: 0,
            color: Color32::from_black_alpha(130),
        })
}

pub fn apply_style(ctx: &egui::Context, pal: &Palette, font_scale: f32, density: &str) {
    let compact = density == "compact";
    let s = font_scale.clamp(0.85, 1.25);

    let mut style = Style::default();
    let mut v = Visuals::dark();
    v.dark_mode = true;
    v.override_text_color = Some(pal.text);
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = Color32::from_rgb(13, 12, 20);
    v.window_stroke = Stroke::new(1.0, pal.line_strong);
    v.window_corner_radius = corner(16);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 18],
        blur: 40,
        spread: 0,
        color: Color32::from_black_alpha(150),
    };
    v.popup_shadow = v.window_shadow;
    v.menu_corner_radius = corner(12);
    v.extreme_bg_color = Color32::from_rgb(10, 9, 16);
    v.faint_bg_color = alpha(pal.surface2, 160);
    v.selection.bg_fill = alpha(pal.accent, 88);
    v.selection.stroke = Stroke::new(1.0, pal.accent);
    v.hyperlink_color = pal.accent2;
    v.text_cursor = egui::style::TextCursorStyle {
        stroke: Stroke::new(2.0, pal.accent2),
        preview: false,
        blink: true,
        on_duration: 0.55,
        off_duration: 0.55,
    };

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = Color32::TRANSPARENT;
    w.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    w.noninteractive.bg_stroke = Stroke::new(1.0, pal.line);
    w.noninteractive.fg_stroke = Stroke::new(1.0, pal.text2);
    w.noninteractive.corner_radius = corner(10);
    w.inactive.bg_fill = pal.surface2;
    w.inactive.weak_bg_fill = pal.surface2;
    w.inactive.bg_stroke = Stroke::new(1.0, pal.line);
    w.inactive.fg_stroke = Stroke::new(1.0, pal.text);
    w.inactive.corner_radius = corner(10);
    w.hovered.bg_fill = pal.surface3;
    w.hovered.weak_bg_fill = pal.surface3;
    w.hovered.bg_stroke = Stroke::new(1.0, pal.line_strong);
    w.hovered.fg_stroke = Stroke::new(1.0, pal.text);
    w.hovered.corner_radius = corner(10);
    w.active.bg_fill = alpha(pal.accent, 55);
    w.active.weak_bg_fill = alpha(pal.accent, 55);
    w.active.bg_stroke = Stroke::new(1.0, pal.accent);
    w.active.fg_stroke = Stroke::new(1.0, pal.text);
    w.active.corner_radius = corner(10);
    w.open.bg_fill = pal.surface3;
    w.open.weak_bg_fill = pal.surface3;
    w.open.bg_stroke = Stroke::new(1.0, alpha(pal.accent, 120));
    w.open.fg_stroke = Stroke::new(1.0, pal.text);
    w.open.corner_radius = corner(10);
    v.widgets = w.clone();

    style.visuals = v;
    let pad_y = if compact { 5.0 } else { 7.0 };
    style.spacing.item_spacing = egui::vec2(10.0, if compact { 7.0 } else { 10.0 });
    style.spacing.button_padding = egui::vec2(14.0, pad_y + 1.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.menu_margin = Margin::same(10);
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    style.spacing.interact_size.y = if compact { 32.0 } else { 36.0 };
    style.spacing.text_edit_width = 260.0;
    style.spacing.extra_text_line_spacing = 2.6;

    style.text_styles.insert(TextStyle::Small, FontId::new(12.0 * s, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Body, FontId::new(14.6 * s, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Button, FontId::new(13.6 * s, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Heading, pal.display(28.0 * s));
    style.text_styles.insert(TextStyle::Monospace, FontId::new(13.0 * s, FontFamily::Monospace));

    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
}

/// Midnight ground, soft violet haze, and a quiet constellation. When motion is enabled the
/// stars drift and twinkle; with reduced motion the same composition is rendered as a still.
pub fn paint_background(
    painter: &egui::Painter,
    rect: Rect,
    pal: &Palette,
    mode: &str,
    motion: bool,
    reduce: bool,
    t: f32,
) {
    let time = if motion && !reduce { t } else { 11.0 };
    painter.rect_filled(rect, 0.0, pal.bg);

    // Soft radial grounds, stacked from wide/low alpha to tight. Fakes a gradient without a shader.
    let w = rect.width();
    let h = rect.height();
    let steps = 10;
    if mode != "aurora" {
        let center = Pos2::new(rect.left() + w * 0.86, rect.top() + h * 0.86);
        for i in 0..steps {
            let k = i as f32 / (steps - 1) as f32;
            let radius = 430.0 - k * 270.0;
            let a = (3.0 + k * 5.0) as u8;
            painter.circle_filled(center, radius, alpha(pal.accent2, a));
        }
        let center2 = Pos2::new(rect.left() + w * 0.12, rect.top() - h * 0.06);
        for i in 0..6 {
            let k = i as f32 / 5.0;
            painter.circle_filled(
                center2,
                480.0 - k * 300.0,
                alpha(pal.accent3, (2.0 + k * 4.0) as u8),
            );
        }
    } else {
        let c1 = Pos2::new(
            rect.left() + w * (0.28 + 0.06 * (time * 0.12).sin()),
            rect.top() + h * (0.18 + 0.05 * (time * 0.09).cos()),
        );
        let c2 = Pos2::new(
            rect.left() + w * (0.78 + 0.05 * (time * 0.08).cos()),
            rect.top() + h * (0.72 + 0.06 * (time * 0.11).sin()),
        );
        for i in 0..steps {
            let k = i as f32 / (steps - 1) as f32;
            painter.circle_filled(c1, 500.0 - k * 320.0, alpha(pal.accent3, (2.0 + k * 4.0) as u8));
            painter.circle_filled(c2, 460.0 - k * 300.0, alpha(pal.accent2, (2.0 + k * 5.0) as u8));
        }
    }

    if mode == "plain" {
        return;
    }

    // Constellation: stable pseudo-random layout with visible but calm motion. Each mote
    // bounces between edges (triangle wave) so it stays continuous instead of wrapping/jumping.
    const COUNT: usize = 88;
    let mut pts = [(Pos2::ZERO, 0.0f32, 0.0f32); COUNT];
    let tri = |t: f32| {
        let p = t.rem_euclid(1.0);
        if p < 0.5 { p * 2.0 } else { 2.0 - p * 2.0 }
    };
    for (i, slot) in pts.iter_mut().enumerate() {
        let seed = (i as f32 * 12.9898 + 4.1414).sin() * 43758.547;
        let base_x = seed.fract().abs();
        let seed2 = (i as f32 * 78.233 + 1.3).sin() * 24634.634;
        let base_y = seed2.fract().abs();
        let seed3 = (i as f32 * 39.425 + 7.7).sin() * 19021.17;
        let speed_x = 0.0028 + seed3.fract().abs() * 0.0036;
        let seed4 = (i as f32 * 93.989 + 2.1).sin() * 51293.77;
        let speed_y = 0.0018 + seed4.fract().abs() * 0.0026;
        let x = tri(base_x + time * speed_x);
        let y = tri(base_y + time * speed_y);
        let p = Pos2::new(rect.left() + x * w, rect.top() + y * h);
        let twinkle = 0.5 + 0.5 * ((time * 1.15) + i as f32 * 1.77).sin();
        *slot = (p, twinkle, 0.35 + seed4.fract().abs() * 0.65);
    }

    if mode == "aurora" {
        // Fewer connection lines, just floating luminous dust in the aurora.
        for (idx, (p, twinkle, depth)) in pts.iter().enumerate() {
            if idx % 2 == 0 {
                let c = if idx % 5 == 0 { pal.accent2 } else { pal.accent3 };
                painter.circle_filled(*p, 1.1 + depth * 0.5 + twinkle * 1.1, alpha(c, (36.0 + twinkle * 82.0) as u8));
            }
        }
        return;
    }

    for i in 0..pts.len() {
        for j in (i + 1)..pts.len() {
            let d = pts[i].0.distance(pts[j].0);
            if d < 165.0 {
                let a = ((1.0 - d / 165.0) * (24.0 + 10.0 * pts[i].1)) as u8;
                painter.line_segment([pts[i].0, pts[j].0], Stroke::new(0.7, alpha(pal.accent3, a)));
            }
        }
    }
    for (idx, (p, twinkle, depth)) in pts.iter().enumerate() {
        let color = match idx % 6 {
            0 => pal.accent2,
            1 => pal.accent3,
            _ => Color32::from_rgb(218, 212, 255),
        };
        // Smaller/farther motes stay dim; nearer ones pulse more strongly.
        let radius = 0.8 + depth * 0.8 + twinkle * 1.25;
        let alpha_v = 34.0 + depth * 38.0 + twinkle * 92.0;
        if idx % 9 == 0 {
            painter.circle_filled(*p, radius * 4.2, alpha(color, (10.0 + twinkle * 16.0) as u8));
        }
        painter.circle_filled(*p, radius, alpha(color, alpha_v as u8));
    }
}
