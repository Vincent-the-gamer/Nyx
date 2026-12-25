//! System tray integration: show/hide window, new session/worker, update check, quit.
//!
//! Uses `tray-icon` with the D-Bus `ksni` backend on Linux so no GTK event loop is required
//! alongside eframe/winit; Windows and macOS use the native tray/status item implementations.

use crate::i18n::{tr, Lang};
use eframe::egui;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, Once, OnceLock};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    Show,
    NewSession,
    NewWorker,
    CheckUpdate,
    Quit,
}

const ID_SHOW: &str = "nyx.show";
const ID_NEW_SESSION: &str = "nyx.new_session";
const ID_NEW_WORKER: &str = "nyx.new_worker";
const ID_CHECK_UPDATE: &str = "nyx.check_update";
const ID_QUIT: &str = "nyx.quit";

fn action_for_id(id: &str) -> Option<TrayAction> {
    match id {
        ID_SHOW => Some(TrayAction::Show),
        ID_NEW_SESSION => Some(TrayAction::NewSession),
        ID_NEW_WORKER => Some(TrayAction::NewWorker),
        ID_CHECK_UPDATE => Some(TrayAction::CheckUpdate),
        ID_QUIT => Some(TrayAction::Quit),
        _ => None,
    }
}

// Process-wide event channel + handlers. `tray-icon` only allows installing its event handlers
// once per process, so rebuilding the icon (language change, toggling the setting) must reuse
// the same handlers and route events through this channel.
static CHANNEL: OnceLock<(Sender<TrayAction>, Mutex<Receiver<TrayAction>>)> = OnceLock::new();
static REPAINT_CTX: Mutex<Option<egui::Context>> = Mutex::new(None);
static HANDLERS: Once = Once::new();

fn channel() -> &'static (Sender<TrayAction>, Mutex<Receiver<TrayAction>>) {
    CHANNEL.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        (tx, Mutex::new(rx))
    })
}

fn drain_actions() -> Vec<TrayAction> {
    let mut out = Vec::new();
    let (_, rx) = channel();
    if let Ok(rx) = rx.lock() {
        while let Ok(action) = rx.try_recv() {
            out.push(action);
        }
    }
    out
}

fn request_repaint() {
    if let Ok(guard) = REPAINT_CTX.lock() {
        if let Some(ctx) = guard.as_ref() {
            ctx.request_repaint();
        }
    }
}

pub struct TrayHandle {
    _icon: TrayIcon,
    _menu: Menu,
    _show: MenuItem,
    _new_session: MenuItem,
    _new_worker: MenuItem,
    _check_update: MenuItem,
    _sep_top: PredefinedMenuItem,
    _sep_bottom: PredefinedMenuItem,
    _quit: MenuItem,
}

impl TrayHandle {
    pub fn drain(&self) -> Vec<TrayAction> {
        drain_actions()
    }
}

fn tray_icon_image() -> Result<tray_icon::Icon, String> {
    #[cfg(target_os = "macos")]
    {
        // Monochrome template glyph (22pt @2x): macOS tints it to match the menu bar and
        // keeps it visible in both light and dark appearances.
        let img = image::load_from_memory(include_bytes!("../assets/tray-template.png"))
            .map_err(|e| format!("decode tray icon: {e}"))?
            .to_rgba8();
        let (w, h) = img.dimensions();
        return tray_icon::Icon::from_rgba(img.into_raw(), w, h).map_err(|e| format!("build tray icon: {e}"));
    }
    #[cfg(not(target_os = "macos"))]
    {
        let bytes = include_bytes!("../assets/icon.png");
        let img = image::load_from_memory(bytes)
            .map_err(|e| format!("decode tray icon: {e}"))?
            .resize(32, 32, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        let (w, h) = img.dimensions();
        tray_icon::Icon::from_rgba(img.into_raw(), w, h).map_err(|e| format!("build tray icon: {e}"))
    }
}

fn ensure_handlers() {
    HANDLERS.call_once(|| {
        let menu_tx = channel().0.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some(a) = action_for_id(event.id.as_ref()) {
                let _ = menu_tx.send(a);
                request_repaint();
            }
        })));

        let click_tx = channel().0.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click { button, button_state, .. } = event {
                if button == MouseButton::Left && button_state == MouseButtonState::Up {
                    let _ = click_tx.send(TrayAction::Show);
                    request_repaint();
                }
            }
        }));
    });
}

/// Create the system tray icon and menu. Must run on the UI thread after the event loop started.
pub fn init(ctx: &egui::Context, lang: Lang) -> Result<TrayHandle, String> {
    if let Ok(mut guard) = REPAINT_CTX.lock() {
        *guard = Some(ctx.clone());
    }
    ensure_handlers();
    let _ = drain_actions();

    let show = MenuItem::with_id(ID_SHOW, tr(lang, "Show Nyx", "显示 Nyx", "顯示 Nyx"), true, None);
    let new_session = MenuItem::with_id(
        ID_NEW_SESSION,
        tr(lang, "New session", "新建会话", "新增工作階段"),
        true,
        None,
    );
    let new_worker = MenuItem::with_id(
        ID_NEW_WORKER,
        tr(lang, "New worker…", "新建工作进程…", "新增工作程序…"),
        true,
        None,
    );
    let check_update = MenuItem::with_id(
        ID_CHECK_UPDATE,
        tr(lang, "Check for updates…", "检查更新…", "檢查更新…"),
        true,
        None,
    );
    let sep_top = PredefinedMenuItem::separator();
    let sep_bottom = PredefinedMenuItem::separator();
    let quit = MenuItem::with_id(ID_QUIT, tr(lang, "Quit Nyx", "退出 Nyx", "結束 Nyx"), true, None);

    let menu = Menu::new();
    menu.append_items(&[
        &show as &dyn tray_icon::menu::IsMenuItem,
        &sep_top,
        &new_session,
        &new_worker,
        &sep_bottom,
        &check_update,
        &quit,
    ])
    .map_err(|e| format!("build tray menu: {e}"))?;

    let icon = tray_icon_image()?;
    // All platforms share the same menu and click behaviour: left click restores the window,
    // right click opens the tray menu.
    let mut builder = TrayIconBuilder::new()
        .with_tooltip("Nyx")
        .with_menu(Box::new(menu.clone()))
        .with_menu_on_left_click(false)
        .with_menu_on_right_click(true);
    #[cfg(target_os = "macos")]
    {
        // Template image + text title guarantees a visible, identifiable menu-bar item.
        // The autosave name keeps its position stable across launches despite the title.
        builder = builder
            .with_icon_templated(icon)
            .with_title("Nyx")
            .with_autosave_name("nyx");
    }
    #[cfg(not(target_os = "macos"))]
    {
        builder = builder.with_icon(icon);
    }
    let tray = builder.build().map_err(|e| format!("create tray icon: {e}"))?;

    Ok(TrayHandle {
        _icon: tray,
        _menu: menu,
        _show: show,
        _new_session: new_session,
        _new_worker: new_worker,
        _check_update: check_update,
        _sep_top: sep_top,
        _sep_bottom: sep_bottom,
        _quit: quit,
    })
}

/// Drop a tray handle (used when disabling the tray setting or rebuilding for a new language).
pub fn teardown(handle: Option<TrayHandle>) {
    drop(handle);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_item_maps_to_its_action() {
        assert_eq!(action_for_id(ID_SHOW), Some(TrayAction::Show));
        assert_eq!(action_for_id(ID_NEW_SESSION), Some(TrayAction::NewSession));
        assert_eq!(action_for_id(ID_NEW_WORKER), Some(TrayAction::NewWorker));
        assert_eq!(action_for_id(ID_CHECK_UPDATE), Some(TrayAction::CheckUpdate));
        assert_eq!(action_for_id(ID_QUIT), Some(TrayAction::Quit));
        assert_eq!(action_for_id("nyx.unknown"), None);
    }
}
