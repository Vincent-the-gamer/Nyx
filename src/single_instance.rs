//! Single-instance guard and window activation.
//!
//! Nyx is a multi-worker app: every workspace is managed inside the one window. Launching a
//! second process is blocked by an advisory lock in `~/.nyx/nyx.lock`; the existing process is
//! brought forward instead. A unique `NYX_HOME` keeps QA captures isolated from the user's
//! running instance.

use crate::config;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub enum AcquireOutcome {
    Primary(InstanceGuard),
    AlreadyRunning { pid: Option<u32> },
}

/// Keeps the lock file open and locked for the lifetime of the process.
pub struct InstanceGuard {
    _file: File,
}

fn lock_path() -> PathBuf {
    config::nyx_dir().join("nyx.lock")
}

fn pid_path(lock: &Path) -> PathBuf {
    lock.with_extension("pid")
}

pub fn acquire() -> Result<AcquireOutcome, String> {
    let path = lock_path();
    let outcome = acquire_at(&path)?;
    if matches!(outcome, AcquireOutcome::Primary(_)) {
        platform::install_show_handler();
    }
    Ok(outcome)
}

fn acquire_at(path: &Path) -> Result<AcquireOutcome, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|e| format!("open {}: {e}", path.display()))?;
    match file.try_lock() {
        Ok(()) => {
            // The Windows byte-range lock can block other handles from reading the lock file,
            // so the pid lives in a sibling file used only to activate the existing window.
            let _ = fs::write(pid_path(path), std::process::id().to_string());
            Ok(AcquireOutcome::Primary(InstanceGuard { _file: file }))
        }
        Err(TryLockError::WouldBlock) => {
            let pid = fs::read_to_string(pid_path(path))
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok());
            Ok(AcquireOutcome::AlreadyRunning { pid })
        }
        Err(TryLockError::Error(e)) => Err(format!("lock {}: {e}", path.display())),
    }
}

/// Bring the running Nyx window to the foreground. Best-effort; a failed activation still
/// leaves the second process exiting normally.
pub fn notify_existing(pid: Option<u32>) -> bool {
    let Some(pid) = pid else { return false };
    platform::notify_existing(pid)
}

static SHOW_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Consume a pending activation request posted by a second launch (Unix signal path).
pub fn take_show_request() -> bool {
    SHOW_REQUESTED.swap(false, Ordering::SeqCst)
}

#[cfg(unix)]
const SHOW_SIGNAL: i32 = if cfg!(target_os = "linux") { 10 } else { 30 };

#[cfg(unix)]
mod platform {
    use super::SHOW_REQUESTED;
    use super::SHOW_SIGNAL;
    use std::sync::atomic::Ordering;

    #[link(name = "c")]
    extern "C" {
        fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
        fn kill(pid: i32, sig: i32) -> i32;
    }

    extern "C" fn on_show_signal(_: i32) {
        SHOW_REQUESTED.store(true, Ordering::SeqCst);
    }

    pub fn install_show_handler() {
        // SAFETY: the handler only stores into an atomic, which is async-signal-safe.
        unsafe {
            signal(SHOW_SIGNAL, on_show_signal);
        }
    }

    pub fn notify_existing(pid: u32) -> bool {
        let Ok(pid) = i32::try_from(pid) else { return false };
        // SAFETY: kill(2) accepts any integer pid and signal.
        unsafe { kill(pid, SHOW_SIGNAL) == 0 }
    }
}

#[cfg(windows)]
mod platform {
    use core::ffi::c_void;

    type Bool = i32;
    type Hwnd = *mut c_void;
    type Lparam = isize;

    #[repr(C)]
    struct FocusTarget {
        pid: u32,
        hwnd: Hwnd,
    }

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(
            callback: Option<unsafe extern "system" fn(Hwnd, Lparam) -> Bool>,
            lparam: Lparam,
        ) -> Bool;
        fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
        fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
        fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
        fn IsIconic(hwnd: Hwnd) -> Bool;
        fn ShowWindow(hwnd: Hwnd, cmd: i32) -> Bool;
        fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
        fn BringWindowToTop(hwnd: Hwnd) -> Bool;
    }

    unsafe extern "system" fn find_main_window(hwnd: Hwnd, lparam: Lparam) -> Bool {
        let target = unsafe { &mut *(lparam as *mut FocusTarget) };
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        if pid != target.pid {
            return 1;
        }
        let len = unsafe { GetWindowTextLengthW(hwnd) };
        if len <= 0 {
            return 1;
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if copied <= 0 {
            return 1;
        }
        let title = String::from_utf16_lossy(&buf[..copied as usize]);
        if !title.contains("Nyx") {
            return 1;
        }
        target.hwnd = hwnd;
        0
    }

    pub fn install_show_handler() {}

    pub fn notify_existing(pid: u32) -> bool {
        let mut target = FocusTarget { pid, hwnd: std::ptr::null_mut() };
        // SAFETY: all pointers refer to stack data valid for the duration of EnumWindows.
        unsafe {
            EnumWindows(Some(find_main_window), &mut target as *mut _ as Lparam);
            if target.hwnd.is_null() {
                return false;
            }
            const SW_RESTORE: i32 = 9;
            const SW_SHOW: i32 = 5;
            if IsIconic(target.hwnd) != 0 {
                ShowWindow(target.hwnd, SW_RESTORE);
            } else {
                ShowWindow(target.hwnd, SW_SHOW);
            }
            SetForegroundWindow(target.hwnd) != 0 || BringWindowToTop(target.hwnd) != 0
        }
    }
}

#[cfg(not(any(unix, windows)))]
mod platform {
    pub fn install_show_handler() {}

    pub fn notify_existing(_pid: u32) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_acquire_is_blocked_until_first_drops() {
        let dir = std::env::temp_dir().join(format!("nyx-single-instance-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("nyx.lock");

        let first = acquire_at(&path).unwrap();
        assert!(matches!(first, AcquireOutcome::Primary(_)));
        assert!(matches!(acquire_at(&path).unwrap(), AcquireOutcome::AlreadyRunning { .. }));

        drop(first);
        let second = acquire_at(&path).unwrap();
        assert!(matches!(second, AcquireOutcome::Primary(_)));
        drop(second);
        let _ = fs::remove_dir_all(&dir);
    }
}
