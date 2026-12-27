//! Frameless window chrome: a draggable custom title bar with platform-native controls.
//!
//! The window is created with `decorations(false)`; this module paints the title bar and the
//! minimize / maximize / close controls in the style of the host OS (Windows, macOS, Linux),
//! and adds thin resize grips around the window edges when it is not maximized.
use crate::theme::{alpha, Palette};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontId, Id, PointerButton, Pos2, Rect, Sense, Stroke,
    StrokeKind, TextureHandle, Ui, Vec2, ViewportCommand,
};

pub const TITLEBAR_H: f32 = 38.0;
pub const WINDOW_RADIUS: f32 = 10.0;

#[cfg(target_os = "macos")]
static SHOW_REQUESTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(target_os = "macos")]
static REPAINT_CTX: std::sync::Mutex<Option<egui::Context>> = std::sync::Mutex::new(None);

/// Consume a macOS Dock reopen request captured by the application delegate hook.
pub fn take_show_request() -> bool {
    #[cfg(target_os = "macos")]
    {
        SHOW_REQUESTED.swap(false, std::sync::atomic::Ordering::SeqCst)
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

#[cfg(target_os = "macos")]
mod dock_reopen {
    use super::{REPAINT_CTX, SHOW_REQUESTED};
    use core::ffi::{c_char, c_void};
    use eframe::egui;
    use std::sync::OnceLock;

    static INSTALLED: OnceLock<()> = OnceLock::new();

    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn class_addMethod(
            cls: *mut c_void,
            name: *mut c_void,
            imp: *const c_void,
            types: *const c_char,
        ) -> bool;
        fn class_getInstanceMethod(cls: *mut c_void, name: *mut c_void) -> *mut c_void;
        fn method_setImplementation(method: *mut c_void, imp: *const c_void) -> *const c_void;
    }

    extern "C" fn on_reopen(
        _this: *mut c_void,
        _cmd: *mut c_void,
        _sender: *mut c_void,
        _has_visible_windows: i8,
    ) -> i8 {
        SHOW_REQUESTED.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(guard) = REPAINT_CTX.lock() {
            if let Some(ctx) = guard.as_ref() {
                ctx.request_repaint();
            }
        }
        1
    }

    pub fn install(ctx: &egui::Context) {
        if let Ok(mut guard) = REPAINT_CTX.lock() {
            *guard = Some(ctx.clone());
        }
        if INSTALLED.get().is_some() {
            return;
        }
        unsafe {
            let cls = objc_getClass(b"WinitApplicationDelegate\0".as_ptr() as *const c_char);
            if cls.is_null() {
                return;
            }
            let sel = sel_registerName(
                b"applicationShouldHandleReopen:hasVisibleWindows:\0".as_ptr() as *const c_char,
            );
            if sel.is_null() {
                return;
            }
            let types = b"c@:@c\0".as_ptr() as *const c_char;
            let imp = on_reopen as *const () as *const c_void;
            let installed = if class_addMethod(cls, sel, imp, types) {
                true
            } else {
                let method = class_getInstanceMethod(cls, sel);
                if method.is_null() {
                    false
                } else {
                    method_setImplementation(method, imp);
                    true
                }
            };
            if installed {
                let _ = INSTALLED.set(());
            }
        }
    }
}

/// Hook macOS's `applicationShouldHandleReopen:hasVisibleWindows:` on winit's application
/// delegate so clicking the Dock icon can restore a window hidden by close-to-tray.
pub fn install_dock_reopen_hook(ctx: &egui::Context) {
    #[cfg(target_os = "macos")]
    dock_reopen::install(ctx);
    #[cfg(not(target_os = "macos"))]
    let _ = ctx;
}

/// Ask the host compositor to clip the frameless window to rounded corners.
///
/// Windows 11 uses DWM's corner preference; macOS masks the content layer. Linux/X11
/// compositors vary by WM, so the inset rounded border remains the visual fallback.
pub fn apply_platform_shape(cc: &eframe::CreationContext<'_>) {
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(handle) = cc.window_handle() {
            if let RawWindowHandle::Win32(h) = handle.as_raw() {
                let hwnd = h.hwnd.get() as *mut core::ffi::c_void;
                const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
                const DWMWCP_ROUND: i32 = 2;
                #[link(name = "dwmapi")]
                unsafe extern "system" {
                    fn DwmSetWindowAttribute(
                        hwnd: *mut core::ffi::c_void,
                        attr: u32,
                        pv: *const core::ffi::c_void,
                        cb: u32,
                    ) -> i32;
                }
                let pref = DWMWCP_ROUND;
                unsafe {
                    DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_WINDOW_CORNER_PREFERENCE,
                        &pref as *const i32 as *const core::ffi::c_void,
                        std::mem::size_of::<i32>() as u32,
                    );
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        use core::ffi::c_void;
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        #[link(name = "objc")]
        unsafe extern "C" {
            fn objc_msgSend();
            fn sel_registerName(name: *const i8) -> *const c_void;
            fn objc_getClass(name: *const i8) -> *mut c_void;
        }
        unsafe fn send0(obj: *mut c_void, name: &[u8]) -> *mut c_void {
            let sel = unsafe { sel_registerName(name.as_ptr() as *const i8) };
            let f: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
                unsafe { std::mem::transmute(objc_msgSend as *const ()) };
            unsafe { f(obj, sel) }
        }
        unsafe fn send_bool(obj: *mut c_void, name: &[u8], value: bool) {
            let sel = unsafe { sel_registerName(name.as_ptr() as *const i8) };
            let f: unsafe extern "C" fn(*mut c_void, *const c_void, i8) =
                unsafe { std::mem::transmute(objc_msgSend as *const ()) };
            unsafe { f(obj, sel, i8::from(value)) };
        }
        unsafe fn send_f64(obj: *mut c_void, name: &[u8], value: f64) {
            let sel = unsafe { sel_registerName(name.as_ptr() as *const i8) };
            let f: unsafe extern "C" fn(*mut c_void, *const c_void, f64) =
                unsafe { std::mem::transmute(objc_msgSend as *const ()) };
            unsafe { f(obj, sel, value) };
        }
        unsafe fn send_ptr(obj: *mut c_void, name: &[u8], value: *mut c_void) {
            let sel = unsafe { sel_registerName(name.as_ptr() as *const i8) };
            let f: unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) =
                unsafe { std::mem::transmute(objc_msgSend as *const ()) };
            unsafe { f(obj, sel, value) };
        }
        if let Ok(handle) = cc.window_handle() {
            if let RawWindowHandle::AppKit(h) = handle.as_raw() {
                let view = h.ns_view.as_ptr() as *mut c_void;
                unsafe {
                    send_bool(view, b"setWantsLayer:\0", true);
                    let layer = send0(view, b"layer\0");
                    if !layer.is_null() {
                        send_f64(layer, b"setCornerRadius:\0", WINDOW_RADIUS as f64);
                        send_bool(layer, b"setMasksToBounds:\0", true);
                    }
                    let window = send0(view, b"window\0");
                    if !window.is_null() {
                        send_bool(window, b"setOpaque:\0", false);
                        let clear = send0(objc_getClass(b"NSColor\0".as_ptr() as *const i8), b"clearColor\0");
                        if !clear.is_null() {
                            send_ptr(window, b"setBackgroundColor:\0", clear);
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = cc;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Mac,
    Linux,
}

pub fn platform() -> Platform {
    if cfg!(target_os = "macos") {
        Platform::Mac
    } else if cfg!(target_os = "windows") {
        Platform::Windows
    } else {
        Platform::Linux
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

pub fn is_fullscreen(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
}

fn is_maximized(ctx: &egui::Context) -> bool {
    if cfg!(target_os = "macos") {
        is_fullscreen(ctx)
    } else {
        ctx.input(|i| i.viewport().maximized.unwrap_or(false))
    }
}

fn toggle_maximize(ctx: &egui::Context) {
    if cfg!(target_os = "macos") {
        // macOS's green traffic light is a real fullscreen toggle, not merely a zoom to
        // the work area. Native fullscreen also gives the system menu bar its normal
        // auto-hide/reveal behavior on pointer-at-top.
        let want = !is_fullscreen(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(want));
    } else {
        let want = !is_maximized(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Maximized(want));
    }
}

fn send_control(ctx: &egui::Context, control: Control) {
    match control {
        Control::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
        Control::Maximize => toggle_maximize(ctx),
        Control::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
    }
}

/// Paint the title bar inside a full-width top panel of height [`TITLEBAR_H`].
pub fn titlebar(
    ui: &mut Ui,
    ctx: &egui::Context,
    pal: &Palette,
    logo: Option<&TextureHandle>,
    title: &str,
) {
    let plat = platform();
    let full = ui.available_size();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(full.x, TITLEBAR_H), Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(7, 7, 12, 246));
    painter.line_segment(
        [Pos2::new(rect.left(), rect.bottom() - 0.5), Pos2::new(rect.right(), rect.bottom() - 0.5)],
        Stroke::new(1.0, alpha(pal.line, 170)),
    );

    // Control hit areas, ordered [minimize, maximize, close] visually left-to-right.
    let (controls, drag_rect) = match plat {
        Platform::Windows => {
            let bw = 46.0;
            let h = TITLEBAR_H;
            let start_x = rect.right() - bw * 3.0;
            let rects: Vec<(Control, Rect)> = [Control::Minimize, Control::Maximize, Control::Close]
                .into_iter()
                .enumerate()
                .map(|(i, c)| {
                    let r = Rect::from_min_size(
                        Pos2::new(start_x + i as f32 * bw, rect.top()),
                        Vec2::new(bw, h),
                    );
                    (c, r)
                })
                .collect();
            let drag = Rect::from_min_max(rect.min, Pos2::new(start_x, rect.bottom()));
            (rects, drag)
        }
        Platform::Linux => {
            let d = 26.0;
            let gap = 8.0;
            let right_pad = 12.0;
            let total = d * 3.0 + gap * 2.0;
            let start_x = rect.right() - right_pad - total;
            let cy = rect.center().y;
            let rects: Vec<(Control, Rect)> = [Control::Minimize, Control::Maximize, Control::Close]
                .into_iter()
                .enumerate()
                .map(|(i, c)| {
                    let cx = start_x + d * 0.5 + i as f32 * (d + gap);
                    let hit = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(d + 4.0, d + 4.0));
                    (c, hit)
                })
                .collect();
            let drag = Rect::from_min_max(rect.min, Pos2::new(start_x - 8.0, rect.bottom()));
            (rects, drag)
        }
        Platform::Mac => {
            // Traffic lights sit on the left: close, minimize, maximize.
            let d = 22.0;
            let step = 20.0;
            let start_x = 16.0;
            let cy = rect.center().y;
            let order = [Control::Close, Control::Minimize, Control::Maximize];
            let rects: Vec<(Control, Rect)> = order
                .into_iter()
                .enumerate()
                .map(|(i, c)| {
                    let cx = rect.left() + start_x + d * 0.5 + i as f32 * step;
                    let hit = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(22.0, 26.0));
                    (c, hit)
                })
                .collect();
            let drag = Rect::from_min_max(
                Pos2::new(rect.left() + start_x + d + step * 2.5, rect.top()),
                rect.max,
            );
            (rects, drag)
        }
    };

    // Title / brand.
    let title_font = FontId::new(12.6, egui::FontFamily::Proportional);
    match plat {
        Platform::Windows => {
            let mut x = rect.left() + 14.0;
            let size = 18.0;
            let logo_rect = Rect::from_min_size(Pos2::new(x, rect.center().y - size / 2.0), Vec2::splat(size));
            if let Some(tex) = logo {
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                painter.image(tex.id(), logo_rect, uv, Color32::WHITE);
            } else {
                painter.circle_filled(logo_rect.center(), size / 2.0, pal.accent);
            }
            x += size + 8.0;
            let g = painter.layout_no_wrap(title.to_string(), title_font, pal.text2);
            painter.galley(Pos2::new(x, rect.center().y - g.size().y / 2.0), g, pal.text2);
        }
        Platform::Linux | Platform::Mac => {
            let g = painter.layout_no_wrap(title.to_string(), title_font, pal.text2);
            painter.galley(
                Pos2::new(rect.center().x - g.size().x / 2.0, rect.center().y - g.size().y / 2.0),
                g,
                pal.text2,
            );
        }
    }

    // Controls.
    let maximized = is_maximized(ctx);
    let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
    let mut clicked: Option<Control> = None;
    for (ctrl, hit) in &controls {
        let resp = ui.interact(*hit, Id::unique(("nyx-window-control", *ctrl as u8)), Sense::click());
        if resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(*ctrl);
        }
        let hover_t = ctx.animate_bool_with_time(
            Id::unique(("nyx-window-control-hover", *ctrl as u8)),
            resp.hovered(),
            0.12,
        );
        draw_control(painter, pal, plat, *ctrl, *hit, hover_t, maximized, focused);
    }

    // Dragging and double-click maximize.
    let drag_resp = ui.interact(drag_rect, Id::unique("nyx-titlebar-drag"), Sense::click_and_drag());
    if drag_resp.double_clicked_by(PointerButton::Primary) {
        toggle_maximize(ctx);
    } else if drag_resp.drag_started_by(PointerButton::Primary) {
        if maximized {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
        }
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    } else if drag_resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::Default);
    }

    if let Some(ctrl) = clicked {
        send_control(ctx, ctrl);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_control(
    painter: &egui::Painter,
    pal: &Palette,
    plat: Platform,
    ctrl: Control,
    hit: Rect,
    hover: f32,
    maximized: bool,
    focused: bool,
) {
    let is_close = ctrl == Control::Close;
    match plat {
        Platform::Windows => {
            let fill = if is_close {
                if hover > 0.0 {
                    lerp_color(Color32::TRANSPARENT, Color32::from_rgb(196, 43, 28), hover)
                } else {
                    Color32::TRANSPARENT
                }
            } else if hover > 0.0 {
                alpha(Color32::WHITE, (16.0 * hover) as u8)
            } else {
                Color32::TRANSPARENT
            };
            if fill.a() > 0 {
                painter.rect_filled(hit, CornerRadius::ZERO, fill);
            }
            let fg = if is_close && hover > 0.0 {
                Color32::WHITE
            } else if hover > 0.0 {
                pal.text
            } else {
                pal.text2
            };
            let stroke = Stroke::new(1.1, fg);
            let c = hit.center();
            match ctrl {
                Control::Minimize => {
                    painter.line_segment([Pos2::new(c.x - 5.0, c.y), Pos2::new(c.x + 5.0, c.y)], stroke);
                }
                Control::Maximize => {
                    if maximized {
                        let back = Rect::from_min_size(Pos2::new(c.x - 4.0, c.y - 5.0), Vec2::new(8.0, 8.0));
                        let front = Rect::from_min_size(Pos2::new(c.x - 6.0, c.y - 3.0), Vec2::new(8.0, 8.0));
                        painter.rect_stroke(back, CornerRadius::same(1), stroke, StrokeKind::Inside);
                        painter.rect_filled(front, CornerRadius::same(1), Color32::from_rgba_unmultiplied(7, 7, 12, 246));
                        painter.rect_stroke(front, CornerRadius::same(1), stroke, StrokeKind::Inside);
                    } else {
                        let r = Rect::from_center_size(c, Vec2::splat(10.0));
                        painter.rect_stroke(r, CornerRadius::same(1), stroke, StrokeKind::Inside);
                    }
                }
                Control::Close => {
                    painter.line_segment([Pos2::new(c.x - 5.0, c.y - 5.0), Pos2::new(c.x + 5.0, c.y + 5.0)], stroke);
                    painter.line_segment([Pos2::new(c.x + 5.0, c.y - 5.0), Pos2::new(c.x - 5.0, c.y + 5.0)], stroke);
                }
            }
        }
        Platform::Linux => {
            // Adwaita-style circular buttons.
            let d = 24.0;
            let circle = Rect::from_center_size(hit.center(), Vec2::splat(d));
            let base = if is_close {
                Color32::from_rgb(58, 55, 74)
            } else {
                Color32::from_rgb(43, 41, 55)
            };
            let hover_fill = if is_close {
                Color32::from_rgb(224, 27, 36)
            } else {
                Color32::from_rgb(92, 88, 116)
            };
            let fill = lerp_color(base, hover_fill, hover);
            painter.circle_filled(circle.center(), d / 2.0, fill);
            painter.circle_stroke(circle.center(), d / 2.0, Stroke::new(1.0, alpha(Color32::WHITE, 18)));
            let fg = lerp_color(pal.text2, Color32::WHITE, hover.max(0.35));
            let stroke = Stroke::new(1.35, fg);
            let c = circle.center();
            match ctrl {
                Control::Minimize => {
                    painter.line_segment([Pos2::new(c.x - 4.5, c.y + 1.0), Pos2::new(c.x + 4.5, c.y + 1.0)], stroke);
                }
                Control::Maximize => {
                    if maximized {
                        let back = Rect::from_min_size(Pos2::new(c.x - 4.0, c.y - 4.5), Vec2::new(6.5, 6.5));
                        let front = Rect::from_min_size(Pos2::new(c.x - 2.5, c.y - 2.0), Vec2::new(6.5, 6.5));
                        painter.rect_stroke(back, CornerRadius::same(1), stroke, StrokeKind::Inside);
                        painter.rect_filled(front, CornerRadius::same(1), fill);
                        painter.rect_stroke(front, CornerRadius::same(1), stroke, StrokeKind::Inside);
                    } else {
                        let r = Rect::from_center_size(Pos2::new(c.x, c.y + 0.5), Vec2::splat(8.5));
                        painter.rect_stroke(r, CornerRadius::same(1), stroke, StrokeKind::Inside);
                    }
                }
                Control::Close => {
                    painter.line_segment([Pos2::new(c.x - 4.2, c.y - 4.2), Pos2::new(c.x + 4.2, c.y + 4.2)], stroke);
                    painter.line_segment([Pos2::new(c.x + 4.2, c.y - 4.2), Pos2::new(c.x - 4.2, c.y + 4.2)], stroke);
                }
            }
        }
        Platform::Mac => {
            // macOS traffic lights.
            let base = match ctrl {
                Control::Close => Color32::from_rgb(255, 95, 87),
                Control::Minimize => Color32::from_rgb(254, 188, 46),
                Control::Maximize => Color32::from_rgb(40, 200, 64),
            };
            let inactive = Color32::from_rgb(72, 70, 82);
            let base = if focused { base } else { inactive };
            let hovered = if is_close {
                lerp_color(base, Color32::from_rgb(232, 74, 65), hover)
            } else {
                lerp_color(base, Color32::WHITE, hover * 0.14)
            };
            let radius = 6.0;
            painter.circle_filled(hit.center(), radius, hovered);
            painter.circle_stroke(hit.center(), radius, Stroke::new(0.7, alpha(Color32::BLACK, 40)));
            // Glyphs only show while the pointer is over the control cluster.
            if hover > 0.0 {
                let glyph = Color32::from_rgba_unmultiplied(60, 20, 15, (220.0 * hover) as u8);
                let stroke = Stroke::new(1.25, glyph);
                let c = hit.center();
                match ctrl {
                    Control::Close => {
                        painter.line_segment([Pos2::new(c.x - 2.6, c.y - 2.6), Pos2::new(c.x + 2.6, c.y + 2.6)], stroke);
                        painter.line_segment([Pos2::new(c.x + 2.6, c.y - 2.6), Pos2::new(c.x - 2.6, c.y + 2.6)], stroke);
                    }
                    Control::Minimize => {
                        painter.line_segment([Pos2::new(c.x - 3.1, c.y), Pos2::new(c.x + 3.1, c.y)], stroke);
                    }
                    Control::Maximize => {
                        if maximized {
                            let back = Rect::from_min_size(Pos2::new(c.x - 2.0, c.y - 3.0), Vec2::new(4.5, 4.5));
                            let front = Rect::from_min_size(Pos2::new(c.x - 3.0, c.y - 1.8), Vec2::new(4.5, 4.5));
                            painter.rect_stroke(back, CornerRadius::same(1), stroke, StrokeKind::Inside);
                            painter.rect_stroke(front, CornerRadius::same(1), stroke, StrokeKind::Inside);
                        } else {
                            let r = Rect::from_center_size(c, Vec2::splat(5.6));
                            painter.rect_stroke(r, CornerRadius::same(1), stroke, StrokeKind::Inside);
                        }
                    }
                }
            }
        }
    }
    let _ = pal;
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

/// Subtle 1px perimeter so a frameless window still reads against dark or light desktops.
pub fn window_border(ctx: &egui::Context, pal: &Palette) {
    if is_maximized(ctx) {
        return;
    }
    let screen = ctx.content_rect();
    let layer = egui::LayerId::new(egui::Order::Foreground, Id::unique("nyx-window-border"));
    let painter = ctx.layer_painter(layer);
    painter.rect_stroke(
        screen.shrink(0.5),
        CornerRadius::same(WINDOW_RADIUS as u8),
        Stroke::new(1.0, alpha(pal.line_strong, 170)),
        StrokeKind::Inside,
    );
}

/// Thin invisible resize grips around the window. No-op while maximized.
pub fn resize_handles(ctx: &egui::Context) {
    if is_maximized(ctx) {
        return;
    }
    let screen = ctx.content_rect();
    let t = 5.0;
    let corners = 12.0;
    let l = screen.left();
    let r = screen.right();
    let top = screen.top();
    let bottom = screen.bottom();
    let grips: Vec<(egui::ResizeDirection, Rect, CursorIcon)> = vec![
        (
            egui::ResizeDirection::NorthWest,
            Rect::from_min_max(Pos2::new(l, top), Pos2::new(l + corners, top + corners)),
            CursorIcon::ResizeNwSe,
        ),
        (
            egui::ResizeDirection::NorthEast,
            Rect::from_min_max(Pos2::new(r - corners, top), Pos2::new(r, top + corners)),
            CursorIcon::ResizeNeSw,
        ),
        (
            egui::ResizeDirection::SouthWest,
            Rect::from_min_max(Pos2::new(l, bottom - corners), Pos2::new(l + corners, bottom)),
            CursorIcon::ResizeNeSw,
        ),
        (
            egui::ResizeDirection::SouthEast,
            Rect::from_min_max(Pos2::new(r - corners, bottom - corners), Pos2::new(r, bottom)),
            CursorIcon::ResizeNwSe,
        ),
        (
            egui::ResizeDirection::North,
            Rect::from_min_max(Pos2::new(l + corners, top), Pos2::new(r - corners, top + t)),
            CursorIcon::ResizeVertical,
        ),
        (
            egui::ResizeDirection::South,
            Rect::from_min_max(Pos2::new(l + corners, bottom - t), Pos2::new(r - corners, bottom)),
            CursorIcon::ResizeVertical,
        ),
        (
            egui::ResizeDirection::West,
            Rect::from_min_max(Pos2::new(l, top + corners), Pos2::new(l + t, bottom - corners)),
            CursorIcon::ResizeHorizontal,
        ),
        (
            egui::ResizeDirection::East,
            Rect::from_min_max(Pos2::new(r - t, top + corners), Pos2::new(r, bottom - corners)),
            CursorIcon::ResizeHorizontal,
        ),
    ];
    for (idx, (dir, rect, cursor)) in grips.into_iter().enumerate() {
        let area = egui::Area::new(Id::unique(("nyx-resize-grip", idx)))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min);
        area.show(ctx, |ui| {
            let (_, resp) = ui.allocate_exact_size(rect.size(), Sense::drag());
            if resp.hovered() {
                ctx.set_cursor_icon(cursor);
            }
            if resp.drag_started_by(PointerButton::Primary) {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
        });
    }
}
