use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_WINDOW_WIDTH: f32 = 1440.0;
pub const DEFAULT_WINDOW_HEIGHT: f32 = 900.0;
pub const MIN_WINDOW_WIDTH: f32 = 1024.0;
pub const MIN_WINDOW_HEIGHT: f32 = 700.0;
const MAX_WINDOW_WIDTH: f32 = 16_384.0;
const MAX_WINDOW_HEIGHT: f32 = 16_384.0;

/// Saved normal window geometry (never the maximized/fullscreen rectangle).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowPlacement {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

impl Default for WindowPlacement {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: DEFAULT_WINDOW_WIDTH,
            height: DEFAULT_WINDOW_HEIGHT,
            maximized: false,
        }
    }
}

impl WindowPlacement {
    pub fn sanitized(self) -> Option<Self> {
        let finite = self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite();
        if !finite || self.width < 1.0 || self.height < 1.0 {
            return None;
        }
        Some(Self {
            x: self.x,
            y: self.y,
            width: self.width.clamp(MIN_WINDOW_WIDTH, MAX_WINDOW_WIDTH),
            height: self.height.clamp(MIN_WINDOW_HEIGHT, MAX_WINDOW_HEIGHT),
            maximized: self.maximized,
        })
    }
}

/// Nyx-owned preferences. Kept in `~/.nyx/config.json`, never mixed into omp's config.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NyxConfig {
    pub lang: String,
    pub accent: String,
    pub background: String,
    pub bg_motion: bool,
    pub reduce_motion: bool,
    pub font_scale: f32,
    pub density: String,
    pub show_thinking: bool,
    pub expand_tools: bool,
    pub send_key: String,
    pub queue_mode: String,
    pub show_welcome: bool,
    pub omp_path: String,
    /// Directory where speech models and runtimes are downloaded. Empty means `~/.nyx/models`.
    pub model_dir: String,
    /// Temporary directory used while downloading and staging updates. Empty means `~/.nyx/temp`.
    pub temp_dir: String,
    pub last_cwd: String,
    pub last_session: String,
    /// Workspace folders of the multi-worker setup, restored on the next launch.
    pub worker_workspaces: Vec<String>,
    /// Whether workspace selection was explicit. Configs written before this flag existed
    /// only contain the old current-directory bootstrap and migrate back to the temp workspace.
    pub workspace_explicit: bool,
    pub sidebar_collapsed: bool,
    /// Restore the last normal window size, position and maximized state on launch.
    pub remember_window: bool,
    pub window_placement: Option<WindowPlacement>,
    pub sound: bool,
    pub onboarding_done: bool,
    pub auto_update: bool,
    pub update_channel: String,
    /// Route GitHub update checks and downloads through an explicit or system proxy.
    pub update_proxy: bool,
    pub update_proxy_host: String,
    pub update_proxy_port: String,
    pub tray: bool,
}

impl Default for NyxConfig {
    fn default() -> Self {
        Self {
            lang: "en".into(),
            accent: "violet".into(),
            background: "constellation".into(),
            bg_motion: true,
            reduce_motion: false,
            font_scale: 1.0,
            density: "comfortable".into(),
            show_thinking: true,
            expand_tools: false,
            send_key: "enter".into(),
            queue_mode: "steer".into(),
            show_welcome: true,
            omp_path: String::new(),
            model_dir: String::new(),
            temp_dir: String::new(),
            last_cwd: String::new(),
            last_session: String::new(),
            worker_workspaces: Vec::new(),
            workspace_explicit: false,
            sidebar_collapsed: false,
            remember_window: true,
            window_placement: None,
            sound: false,
            onboarding_done: false,
            auto_update: false,
            update_channel: "stable".into(),
            update_proxy: false,
            update_proxy_host: String::new(),
            update_proxy_port: String::new(),
            tray: true,
        }
    }
}

impl NyxConfig {
    /// Restore saved workers only when they were intentionally configured, or when a legacy
    /// config already holds more than one worker (the old auto-bootstrap only ever added one).
    pub fn restore_saved_workspaces(&self) -> bool {
        self.workspace_explicit || self.worker_workspaces.len() > 1
    }

    pub fn sanitize(&mut self) {
        if !matches!(self.lang.as_str(), "en" | "zh-CN" | "zh-TW") {
            self.lang = "en".into();
        }
        if !matches!(self.background.as_str(), "constellation" | "aurora" | "plain") {
            self.background = "constellation".into();
        }
        if !matches!(self.density.as_str(), "comfortable" | "compact") {
            self.density = "comfortable".into();
        }
        if !matches!(self.send_key.as_str(), "enter" | "mod-enter") {
            self.send_key = "enter".into();
        }
        if !matches!(self.queue_mode.as_str(), "steer" | "follow-up") {
            self.queue_mode = "steer".into();
        }
        if !matches!(self.update_channel.as_str(), "stable" | "testing") {
            self.update_channel = "stable".into();
        }
        self.model_dir = self.model_dir.trim().to_string();
        self.temp_dir = self.temp_dir.trim().to_string();
        self.update_proxy_host = self.update_proxy_host.trim().to_string();
        self.update_proxy_port = self.update_proxy_port.trim().to_string();
        self.font_scale = self.font_scale.clamp(0.85, 1.25);
        if !matches!(self.accent.as_str(), "violet" | "orchid" | "plasma") {
            self.accent = "violet".into();
        }
        if !self.remember_window {
            self.window_placement = None;
        } else {
            self.window_placement = self.window_placement.and_then(WindowPlacement::sanitized);
        }
        let mut cleaned: Vec<String> = Vec::new();
        for raw in &self.worker_workspaces {
            let path = raw.trim();
            if path.is_empty() {
                continue;
            }
            let duplicate = cleaned.iter().any(|seen| {
                if cfg!(windows) {
                    seen.eq_ignore_ascii_case(path)
                } else {
                    seen == path
                }
            });
            if !duplicate {
                cleaned.push(path.to_string());
            }
            if cleaned.len() >= 32 {
                break;
            }
        }
        self.worker_workspaces = cleaned;
    }
}

pub fn home_dir() -> PathBuf {
    if let Ok(p) = std::env::var("NYX_HOME") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn nyx_dir() -> PathBuf {
    home_dir().join(".nyx")
}

/// Why a workspace folder could not be opened before starting an omp worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkspaceAccessError {
    Missing(PathBuf),
    NotDirectory(PathBuf),
    Denied(PathBuf),
    Unreadable { path: PathBuf, reason: String },
}

/// Verify that a workspace can actually be read before spawning `omp`.
///
/// On macOS, opening a folder inside Downloads/Desktop/Documents is what raises the TCC
/// consent dialog, and the `read_dir` call blocks until the user answers. Running this once,
/// in the worker-start thread and before any other workspace access, keeps macOS from
/// stacking one prompt per child process (`omp`, `git`) or per background probe. If the user
/// denies access we return an error and never start the worker, so nothing retries the
/// protected folder automatically.
pub fn ensure_workspace_accessible(cwd: &Path) -> Result<(), WorkspaceAccessError> {
    let meta = match fs::metadata(cwd) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(WorkspaceAccessError::Missing(cwd.to_path_buf()));
        }
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            return Err(WorkspaceAccessError::Denied(cwd.to_path_buf()));
        }
        Err(e) => {
            return Err(WorkspaceAccessError::Unreadable {
                path: cwd.to_path_buf(),
                reason: e.to_string(),
            });
        }
    };
    if !meta.is_dir() {
        return Err(WorkspaceAccessError::NotDirectory(cwd.to_path_buf()));
    }
    #[cfg(target_os = "macos")]
    match fs::read_dir(cwd) {
        Ok(mut entries) => {
            let _ = entries.next();
        }
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            return Err(WorkspaceAccessError::Denied(cwd.to_path_buf()));
        }
        Err(e) => {
            return Err(WorkspaceAccessError::Unreadable {
                path: cwd.to_path_buf(),
                reason: e.to_string(),
            });
        }
    }
    Ok(())
}

/// Neutral default workspace for a fresh launch, matching omp's terminal default instead of
/// inheriting the directory Nyx happened to be launched from. omp uses `/tmp` on Unix
/// (macOS exposes it as `/private/tmp`), not macOS's per-user sandboxed `TMPDIR`; Windows
/// uses its system temp directory.
pub fn default_workspace() -> PathBuf {
    #[cfg(unix)]
    {
        let tmp = PathBuf::from("/tmp");
        if tmp.is_dir() {
            return tmp;
        }
    }
    let temp = std::env::temp_dir();
    if temp.is_dir() {
        temp
    } else {
        home_dir()
    }
}

/// Resolve the directory used for temporary update downloads.
/// Empty means `~/.nyx/temp`; `~` expands to home and relative paths are relative to home.
pub fn resolve_temp_dir(raw: &str) -> PathBuf {
    let raw = raw.trim();
    if raw.is_empty() {
        return nyx_dir().join("temp");
    }
    if raw == "~" {
        return home_dir();
    }
    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        return home_dir().join(rest);
    }
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        path
    } else {
        home_dir().join(path)
    }
}

pub fn nyx_config_path() -> PathBuf {
    nyx_dir().join("config.json")
}

pub fn load_nyx_config() -> NyxConfig {
    let path = nyx_config_path();
    let mut cfg: NyxConfig = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    cfg.sanitize();
    cfg
}

pub fn save_nyx_config(cfg: &NyxConfig) -> Result<(), String> {
    let dir = nyx_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let tmp = dir.join("config.json.tmp");
    fs::write(&tmp, text).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, nyx_config_path()).map_err(|e| format!("replace config: {e}"))?;
    Ok(())
}

/// Resolve an existing omp executable, honouring a user override first.
pub fn resolve_omp(override_path: &str, home: &Path) -> String {
    let custom = override_path.trim();
    if !custom.is_empty() && Path::new(custom).exists() {
        return custom.to_string();
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            candidates.push(PathBuf::from(local).join("omp").join("omp.exe"));
        }
        candidates.push(home.join("AppData").join("Local").join("omp").join("omp.exe"));
        candidates.push(home.join(".local").join("bin").join("omp.exe"));
    } else {
        candidates.push(home.join(".local").join("bin").join("omp"));
        candidates.push(home.join(".bun").join("bin").join("omp"));
        candidates.push(PathBuf::from("/usr/local/bin/omp"));
        candidates.push(PathBuf::from("/opt/homebrew/bin/omp"));
    }
    for c in candidates {
        if c.is_file() {
            return c.to_string_lossy().to_string();
        }
    }
    if custom.is_empty() {
        "omp".into()
    } else {
        custom.into()
    }
}

/// True when omp is managed by Homebrew. Such installs must be updated through
/// `brew update && brew upgrade omp`; running `omp update` would bypass Homebrew.
pub fn is_homebrew_omp(omp_path: &str) -> bool {
    let path = Path::new(omp_path.trim());
    if path.as_os_str().is_empty() {
        return false;
    }
    if homebrew_path_hint(path) {
        return true;
    }
    fs::canonicalize(path)
        .map(|real| homebrew_path_hint(&real))
        .unwrap_or(false)
}

fn homebrew_path_hint(path: &Path) -> bool {
    let text = path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    text.starts_with("/opt/homebrew/")
        || text.starts_with("/home/linuxbrew/")
        || text.contains("/cellar/")
}

/// Find a git branch by walking up from `cwd` and reading `.git/HEAD` (also handles worktrees).
pub fn git_branch(cwd: &Path) -> Option<String> {
    let mut dir = Some(cwd.to_path_buf());
    while let Some(d) = dir {
        let dotgit = d.join(".git");
        if dotgit.is_dir() {
            if let Ok(head) = fs::read_to_string(dotgit.join("HEAD")) {
                return parse_head(&head);
            }
        } else if dotgit.is_file() {
            if let Ok(gitdir) = fs::read_to_string(&dotgit) {
                if let Some(rest) = gitdir.trim().strip_prefix("gitdir:") {
                    let gd = Path::new(rest.trim());
                    let gd = if gd.is_absolute() { gd.to_path_buf() } else { d.join(gd) };
                    if let Ok(head) = fs::read_to_string(gd.join("HEAD")) {
                        return parse_head(&head);
                    }
                }
            }
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    None
}

fn parse_head(head: &str) -> Option<String> {
    let h = head.trim();
    if let Some(r) = h.strip_prefix("ref:") {
        let r = r.trim();
        return Some(r.strip_prefix("refs/heads/").unwrap_or(r).to_string());
    }
    if h.len() >= 7 {
        Some(h.chars().take(7).collect())
    } else {
        None
    }
}

pub fn pretty_path(p: &Path) -> String {
    let s = p.to_string_lossy().to_string();
    if cfg!(windows) {
        s.trim_start_matches(r"\\?\").to_string()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_dedupes_worker_workspaces() {
        let mut cfg = NyxConfig {
            worker_workspaces: vec![" /work/a ".into(), "/work/a".into(), "  ".into(), "/work/b".into()],
            ..Default::default()
        };
        cfg.sanitize();
        assert_eq!(cfg.worker_workspaces, vec!["/work/a", "/work/b"]);
    }

    #[test]
    fn resolves_update_temp_directory() {
        assert_eq!(resolve_temp_dir(""), nyx_dir().join("temp"));
        assert_eq!(resolve_temp_dir("~/custom-temp"), home_dir().join("custom-temp"));
        assert_eq!(resolve_temp_dir("relative-temp"), home_dir().join("relative-temp"));
    }

    #[test]
    fn default_workspace_matches_omp_platform_default() {
        #[cfg(unix)]
        assert_eq!(default_workspace(), PathBuf::from("/tmp"));
        #[cfg(windows)]
        assert_eq!(default_workspace(), std::env::temp_dir());
    }

    #[test]
    fn detects_homebrew_managed_omp_paths() {
        assert!(homebrew_path_hint(Path::new("/opt/homebrew/bin/omp")));
        assert!(homebrew_path_hint(Path::new(
            "/usr/local/Cellar/omp/19.8.14/bin/omp"
        )));
        assert!(homebrew_path_hint(Path::new(
            "/home/linuxbrew/.linuxbrew/Cellar/omp/19.8.14/bin/omp"
        )));
        assert!(!homebrew_path_hint(Path::new("/usr/local/bin/omp")));
        assert!(!homebrew_path_hint(Path::new("/tmp/omp")));
    }

    #[test]
    fn workspace_preflight_reports_missing_paths() {
        let missing = std::env::temp_dir().join(format!("nyx-missing-workspace-{}", std::process::id()));
        assert!(matches!(
            ensure_workspace_accessible(&missing),
            Err(WorkspaceAccessError::Missing(_))
        ));
        assert!(ensure_workspace_accessible(&std::env::temp_dir()).is_ok());
    }

    #[test]
    fn rejects_regular_files_as_workspaces() {
        let file = std::env::temp_dir().join(format!("nyx-workspace-file-{}.tmp", std::process::id()));
        fs::write(&file, b"not a folder").unwrap();
        let result = ensure_workspace_accessible(&file);
        let _ = fs::remove_file(&file);
        assert!(matches!(result, Err(WorkspaceAccessError::NotDirectory(_))));
    }

    #[test]
    fn window_placement_is_remembered_by_default_and_sanitized() {
        let cfg = NyxConfig::default();
        assert!(cfg.remember_window);
        assert_eq!(cfg.window_placement, None);

        let mut cfg = NyxConfig {
            window_placement: Some(WindowPlacement {
                x: -1200.0,
                y: 48.0,
                width: 320.0,
                height: 200.0,
                maximized: true,
            }),
            ..Default::default()
        };
        cfg.sanitize();
        assert_eq!(
            cfg.window_placement,
            Some(WindowPlacement {
                x: -1200.0,
                y: 48.0,
                width: MIN_WINDOW_WIDTH,
                height: MIN_WINDOW_HEIGHT,
                maximized: true,
            })
        );

        let mut disabled = NyxConfig {
            remember_window: false,
            window_placement: cfg.window_placement,
            ..Default::default()
        };
        disabled.sanitize();
        assert_eq!(disabled.window_placement, None);

        let invalid = WindowPlacement { width: f32::NAN, ..Default::default() };
        assert_eq!(invalid.sanitized(), None);
    }

    #[test]
    fn restore_saved_workspaces_ignores_legacy_auto_bootstrap() {
        let mut legacy = NyxConfig {
            worker_workspaces: vec!["/dev/project".into()],
            ..Default::default()
        };
        assert!(!legacy.restore_saved_workspaces());
        legacy.workspace_explicit = true;
        assert!(legacy.restore_saved_workspaces());

        let multi = NyxConfig {
            worker_workspaces: vec!["/work/a".into(), "/work/b".into()],
            ..Default::default()
        };
        assert!(multi.restore_saved_workspaces());
        assert!(!NyxConfig::default().restore_saved_workspaces());
    }
}
