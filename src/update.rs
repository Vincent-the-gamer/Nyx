//! Self-update: GitHub release check, asset download, and detached install-on-exit helper.
//!
//! Nyx avoids adding an HTTP stack: checks and downloads shell out to `curl`, which ships
//! with every supported desktop OS.

use crate::config;
use crate::omp;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

pub const REPO: &str = "Vincent-the-gamer/nyx";

#[derive(Clone, Debug, Default)]
pub struct ReleaseAsset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Release {
    pub version: String,
    pub tag: String,
    pub name: String,
    pub notes: String,
    pub html_url: String,
    pub published_at: String,
    pub asset: Option<ReleaseAsset>,
}

#[derive(Default)]
pub struct UpdateState {
    pub current: String,
    pub checking: bool,
    pub checked: bool,
    pub latest: Option<Release>,
    pub error: Option<String>,
    pub downloading: bool,
    pub staged: Option<PathBuf>,
    pub install_error: Option<String>,
    /// Set once the install helper has been launched so Drop will not launch it twice.
    pub install_started: bool,
    pub dismissed: bool,
}

impl UpdateState {
    pub fn new() -> Self {
        Self { current: env!("CARGO_PKG_VERSION").to_string(), ..Default::default() }
    }

    pub fn update_available(&self) -> bool {
        self.latest
            .as_ref()
            .map(|r| is_newer(&r.version, &self.current))
            .unwrap_or(false)
    }
}

/// A prerelease suffix sorts before the same numeric version.
pub fn parse_version(raw: &str) -> ([u64; 3], Option<String>) {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let (core, pre) = match trimmed.split_once('-') {
        Some((c, p)) => (c, Some(p.to_ascii_lowercase())),
        None => (trimmed, None),
    };
    let mut nums = [0u64; 3];
    for (i, part) in core.split('.').take(3).enumerate() {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        nums[i] = digits.parse().unwrap_or(0);
    }
    (nums, pre)
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let (l, lp) = parse_version(latest);
    let (c, cp) = parse_version(current);
    if l != c {
        return l > c;
    }
    match (lp, cp) {
        (None, Some(_)) => true,
        (Some(_), None) => false,
        (Some(a), Some(b)) => a > b,
        (None, None) => false,
    }
}

fn platform_asset_score(name: &str) -> i32 {
    let n = name.to_ascii_lowercase();
    let mut score = 0;
    if cfg!(target_os = "windows") {
        if n.contains("windows") || n.ends_with(".exe") {
            score += 4;
        }
        if n.contains("x64") || n.contains("x86_64") || n.contains("amd64") {
            score += 1;
        }
    } else if cfg!(target_os = "macos") {
        if n.contains("macos") || n.contains("darwin") || n.contains("mac") {
            score += 4;
        }
        if n.contains("universal") {
            score += 2;
        }
    } else {
        if n.contains("linux") {
            score += 4;
        }
        if n.contains("x64") || n.contains("x86_64") || n.contains("amd64") {
            score += 1;
        }
    }
    score
}

fn pick_asset(assets: &[serde_json::Value]) -> Option<ReleaseAsset> {
    let mut best: Option<(i32, ReleaseAsset)> = None;
    for a in assets {
        let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let url = a.get("browser_download_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if name.is_empty() || url.is_empty() {
            continue;
        }
        let score = platform_asset_score(&name);
        if score <= 0 {
            continue;
        }
        let size = a.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        let asset = ReleaseAsset { name, url, size };
        if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best = Some((score, asset));
        }
    }
    best.map(|(_, a)| a)
}

/// Query the latest published GitHub release. `Ok(None)` means the repo has no releases yet.
pub fn check() -> Result<Option<Release>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let args = vec![
        "-sS".to_string(),
        "-L".to_string(),
        "--connect-timeout".to_string(),
        "15".to_string(),
        "--max-time".to_string(),
        "30".to_string(),
        "-H".to_string(),
        "Accept: application/vnd.github+json".to_string(),
        "-H".to_string(),
        format!("User-Agent: Nyx/{}", env!("CARGO_PKG_VERSION")),
        "-w".to_string(),
        "\n%{http_code}".to_string(),
        url,
    ];
    let out = omp::run_command("curl", &args, Duration::from_secs(40), None)
        .map_err(|e| format!("update check needs curl on PATH: {e}"))?;
    if !out.success {
        return Err(format!("update check failed: {}", out.stderr.trim()));
    }
    let (body, status) = match out.stdout.rsplit_once('\n') {
        Some((b, s)) => (b, s.trim().parse::<u16>().unwrap_or(0)),
        None => (out.stdout.as_str(), 0),
    };
    parse_release_response(body, status)
}

fn parse_release_response(body: &str, status: u16) -> Result<Option<Release>, String> {
    if status == 404 {
        return Ok(None);
    }
    if !(200..300).contains(&status) {
        let message = serde_json::from_str::<serde_json::Value>(body)
            .ok()
            .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(str::to_string))
            .unwrap_or_else(|| format!("HTTP {status}"));
        return Err(format!("GitHub: {message}"));
    }
    let json: serde_json::Value =
        serde_json::from_str(body).map_err(|e| format!("invalid release JSON: {e}"))?;
    let tag = json.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if tag.is_empty() {
        return Ok(None);
    }
    let assets = json.get("assets").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    Ok(Some(Release {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        tag,
        name: json.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        notes: json.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        html_url: json.get("html_url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        published_at: json.get("published_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        asset: pick_asset(&assets),
    }))
}

pub fn updates_dir() -> PathBuf {
    config::nyx_dir().join("updates")
}

/// Download a release asset into `~/.nyx/updates/` and return its path.
pub fn download(release: &Release) -> Result<PathBuf, String> {
    let asset = release
        .asset
        .as_ref()
        .ok_or_else(|| "this release has no binary asset for this platform".to_string())?;
    let safe_name: String = asset
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    let safe_version: String = release
        .version
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    let dir = updates_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let dest = dir.join(format!("nyx-{safe_version}-{safe_name}"));
    let tmp = dir.join(format!("nyx-{safe_version}-{safe_name}.part"));
    let _ = fs::remove_file(&tmp);

    let args = vec![
        "-fL".to_string(),
        "--retry".to_string(),
        "2".to_string(),
        "--connect-timeout".to_string(),
        "20".to_string(),
        "--max-time".to_string(),
        "900".to_string(),
        "-o".to_string(),
        tmp.to_string_lossy().to_string(),
        asset.url.clone(),
    ];
    let out = omp::run_command("curl", &args, Duration::from_secs(930), None)
        .map_err(|e| format!("download failed: {e}"))?;
    if !out.success {
        let _ = fs::remove_file(&tmp);
        return Err(format!("download failed: {}", out.stderr.trim()));
    }
    let len = fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if len == 0 {
        let _ = fs::remove_file(&tmp);
        return Err("downloaded update file is empty".into());
    }
    fs::rename(&tmp, &dest).map_err(|e| format!("stage update: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(0o755));
    }
    Ok(dest)
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

#[cfg(not(windows))]
fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Spawn a detached helper that waits for this process to exit, replaces the executable with
/// `staged`, and relaunches it. Returns once the helper has been started.
pub fn launch_install(staged: &Path) -> Result<(), String> {
    if !staged.is_file() {
        return Err(format!("staged update is missing: {}", staged.display()));
    }
    let exe = std::env::current_exe().map_err(|e| format!("resolve current executable: {e}"))?;
    let pid = std::process::id();
    let log = config::nyx_dir().join("update-install.log");
    if let Some(parent) = log.parent() {
        let _ = fs::create_dir_all(parent);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = format!(
            "$ErrorActionPreference='Stop'; Wait-Process -Id {pid} -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 600; try {{ Copy-Item -LiteralPath {} -Destination {} -Force; Start-Process -FilePath {} }} catch {{ $_ | Out-File -FilePath {} -Append }}",
            ps_quote(&staged.to_string_lossy()),
            ps_quote(&exe.to_string_lossy()),
            ps_quote(&exe.to_string_lossy()),
            ps_quote(&log.to_string_lossy()),
        );
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        cmd.spawn().map_err(|e| format!("start update helper: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let script = format!(
            "{{ while kill -0 {pid} 2>/dev/null; do sleep 0.2; done; cp -f {} {} && chmod +x {} && ( {} >/dev/null 2>&1 & ); }} >>{} 2>&1 &",
            sh_quote(&staged.to_string_lossy()),
            sh_quote(&exe.to_string_lossy()),
            sh_quote(&exe.to_string_lossy()),
            sh_quote(&exe.to_string_lossy()),
            sh_quote(&log.to_string_lossy()),
        );
        Command::new("sh")
            .arg("-c")
            .arg(script)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("start update helper: {e}"))?;
        Ok(())
    }
}

/// Human-readable byte size.
pub fn human_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_ordering() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(is_newer("v0.10.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("0.2.0", "0.2.0-beta.1"));
        assert!(!is_newer("0.2.0-beta.2", "0.2.0"));
        assert!(is_newer("0.2.0-beta.2", "0.2.0-beta.1"));
    }

    #[test]
    fn release_response_parsing() {
        assert!(parse_release_response("{\"message\":\"Not Found\"}", 404).unwrap().is_none());
        let err = parse_release_response("{\"message\":\"API rate limit exceeded\"}", 403).unwrap_err();
        assert!(err.contains("rate limit"));
        let body = r#"{
            "tag_name": "v0.2.0",
            "name": "Nyx 0.2",
            "body": "Notes",
            "html_url": "https://github.com/Vincent-the-gamer/nyx/releases/tag/v0.2.0",
            "published_at": "2026-12-01T00:00:00Z",
            "assets": [
                {"name": "nyx-windows-x64.exe", "browser_download_url": "https://example.com/win", "size": 12},
                {"name": "nyx-macos-universal", "browser_download_url": "https://example.com/mac", "size": 13},
                {"name": "nyx-linux-x64", "browser_download_url": "https://example.com/linux", "size": 14}
            ]
        }"#;
        let release = parse_release_response(body, 200).unwrap().unwrap();
        assert_eq!(release.version, "0.2.0");
        assert_eq!(release.tag, "v0.2.0");
        assert_eq!(release.notes, "Notes");
        let asset = release.asset.expect("platform asset selected");
        assert!(!asset.url.is_empty());
    }

    #[test]
    fn human_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(2048), "2 KB");
        assert_eq!(human_size(3 * 1024 * 1024), "3.0 MB");
    }
}
