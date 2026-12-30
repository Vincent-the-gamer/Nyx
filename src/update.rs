//! Self-update: GitHub release check, asset download, and detached install-on-exit helper.
//!
//! Nyx avoids adding an HTTP stack: checks and downloads shell out to `curl`, which ships
//! with every supported desktop OS.

use crate::config;
use crate::omp;
use std::cmp::Ordering;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UpdateChannel {
    /// Stable releases only.
    #[default]
    Stable,
    /// Stable releases plus alpha/beta pre-releases.
    Testing,
}

/// Normalize a proxy host or URL to include an HTTP scheme when the user omitted one.
pub fn normalize_proxy_url(raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        String::new()
    } else if raw.contains("://") {
        raw.to_string()
    } else {
        format!("http://{raw}")
    }
}

/// Resolve the proxy used by update checks and downloads. When the toggle is enabled and no
/// manual host/port is set, the operating system proxy is detected automatically.
pub fn resolve_proxy(cfg: &config::NyxConfig) -> Result<Option<String>, String> {
    if !cfg.update_proxy {
        return Ok(None);
    }
    let host = cfg.update_proxy_host.trim();
    let port = cfg.update_proxy_port.trim();
    if host.is_empty() && port.is_empty() {
        return Ok(detect_system_proxy());
    }
    if host.is_empty() || port.is_empty() {
        return Err("manual proxy requires both host and port".to_string());
    }
    let port: u16 = port
        .parse()
        .ok()
        .filter(|p| *p > 0)
        .ok_or_else(|| format!("invalid proxy port: {port}"))?;
    let base = normalize_proxy_url(host);
    Ok(Some(format!("{}:{port}", base.trim_end_matches('/'))))
}

fn append_proxy_args(args: &mut Vec<String>, proxy: Option<&str>) {
    match proxy.map(str::trim).filter(|p| !p.is_empty()) {
        Some(proxy) => {
            args.push("--proxy".to_string());
            args.push(proxy.to_string());
            args.push("--noproxy".to_string());
            args.push(String::new());
        }
        None => {
            // The toggle defaults to off, so make curl ignore inherited proxy environment vars.
            args.push("--noproxy".to_string());
            args.push("*".to_string());
        }
    }
}

fn env_proxy() -> Option<String> {
    for key in [
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
        "ALL_PROXY",
        "all_proxy",
    ] {
        if let Ok(value) = std::env::var(key) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(normalize_proxy_url(trimmed));
            }
        }
    }
    None
}

/// Detect the operating system's HTTP(S) proxy. Returns `None` when no proxy is configured.
pub fn detect_system_proxy() -> Option<String> {
    #[cfg(windows)]
    {
        if let Some(proxy) = windows_system_proxy() {
            return Some(proxy);
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(proxy) = macos_system_proxy() {
            return Some(proxy);
        }
    }
    env_proxy()
}

#[cfg(windows)]
fn windows_system_proxy() -> Option<String> {
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings";
    let query = |value: &str| {
        omp::run_command(
            "reg",
            &[
                "query".to_string(),
                key.to_string(),
                "/v".to_string(),
                value.to_string(),
            ],
            Duration::from_secs(3),
            None,
        )
        .ok()
        .filter(|out| out.success)
        .and_then(|out| registry_last_value(&out.stdout, value))
    };
    let enabled = query("ProxyEnable")?;
    if enabled != "0x1" && enabled != "1" {
        return None;
    }
    let raw = query("ProxyServer")?;
    parse_windows_proxy_server(&raw)
}

#[cfg(windows)]
fn registry_last_value(output: &str, name: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let mut tokens = line.split_whitespace();
        if tokens.next() == Some(name) {
            tokens.last().map(str::to_string)
        } else {
            None
        }
    })
}

#[cfg(any(windows, test))]
fn parse_windows_proxy_server(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let parts: Vec<&str> = raw.split(';').filter(|p| !p.trim().is_empty()).collect();
    let candidate = parts
        .iter()
        .find_map(|part| part.trim().strip_prefix("https="))
        .or_else(|| parts.iter().find_map(|part| part.trim().strip_prefix("http=")))
        .or_else(|| parts.first().copied())
        .map(str::trim)?;
    if candidate.is_empty() {
        None
    } else {
        Some(normalize_proxy_url(candidate))
    }
}

#[cfg(target_os = "macos")]
fn macos_system_proxy() -> Option<String> {
    let out = omp::run_command(
        "scutil",
        &["--proxy".to_string()],
        Duration::from_secs(3),
        None,
    )
    .ok()?;
    if !out.success {
        return None;
    }
    parse_scutil_proxy(&out.stdout)
}

#[cfg(any(target_os = "macos", test))]
fn parse_scutil_proxy(output: &str) -> Option<String> {
    let value = |key: &str| {
        output.lines().find_map(|line| {
            let (name, val) = line.split_once(':')?;
            (name.trim() == key).then(|| val.trim().to_string())
        })
    };
    for (enable, host_key, port_key, scheme) in [
        ("HTTPSEnable", "HTTPSProxy", "HTTPSPort", "http://"),
        ("HTTPEnable", "HTTPProxy", "HTTPPort", "http://"),
        ("SOCKSEnable", "SOCKSProxy", "SOCKSPort", "socks5h://"),
    ] {
        if value(enable).as_deref() == Some("1") {
            if let (Some(host), Some(port)) = (value(host_key), value(port_key)) {
                if !host.is_empty() && !port.is_empty() {
                    return Some(format!("{scheme}{host}:{port}"));
                }
            }
        }
    }
    None
}

impl UpdateChannel {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "testing" | "test" | "beta" | "prerelease" | "pre-release" => Self::Testing,
            _ => Self::Stable,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Testing => "testing",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Release {
    pub version: String,
    pub tag: String,
    pub name: String,
    pub notes: String,
    pub html_url: String,
    pub published_at: String,
    pub prerelease: bool,
    pub asset: Option<ReleaseAsset>,
}

#[derive(Default)]
pub struct UpdateState {
    pub current: String,
    pub channel: UpdateChannel,
    pub checking: bool,
    pub checked: bool,
    pub latest: Option<Release>,
    pub error: Option<String>,
    pub downloading: bool,
    pub download_bytes: u64,
    pub download_total: u64,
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

    pub fn reset_for_channel(&mut self, channel: UpdateChannel) {
        self.channel = channel;
        self.checking = false;
        self.checked = false;
        self.latest = None;
        self.error = None;
        self.downloading = false;
        self.download_bytes = 0;
        self.download_total = 0;
        self.staged = None;
        self.install_error = None;
        self.install_started = false;
        self.dismissed = false;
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
    let without_build = trimmed.split('+').next().unwrap_or(trimmed);
    let (core, pre) = match without_build.split_once('-') {
        Some((c, p)) => (c, Some(p.to_ascii_lowercase())),
        None => (without_build, None),
    };
    let mut nums = [0u64; 3];
    for (i, part) in core.split('.').take(3).enumerate() {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        nums[i] = digits.parse().unwrap_or(0);
    }
    (nums, pre)
}

pub fn is_prerelease_version(raw: &str) -> bool {
    parse_version(raw).1.is_some()
}

fn cmp_prerelease(a: Option<&str>, b: Option<&str>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let mut ai = a.split('.');
            let mut bi = b.split('.');
            loop {
                match (ai.next(), bi.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(x), Some(y)) => {
                        let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
                            (Ok(xn), Ok(yn)) => xn.cmp(&yn),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => x.cmp(y),
                        };
                        if ord != Ordering::Equal {
                            return ord;
                        }
                    }
                }
            }
        }
    }
}

/// SemVer ordering used for channel selection and update checks.
pub fn cmp_versions(a: &str, b: &str) -> Ordering {
    let (an, ap) = parse_version(a);
    let (bn, bp) = parse_version(b);
    an.cmp(&bn).then_with(|| cmp_prerelease(ap.as_deref(), bp.as_deref()))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    cmp_versions(latest, current) == Ordering::Greater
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
        if n.ends_with(".zip") || n.contains(".app") {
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

/// Query GitHub Releases for the selected channel. `Ok(None)` means no eligible release exists.
pub fn check(channel: UpdateChannel, proxy: Option<&str>) -> Result<Option<Release>, String> {
    let url = match channel {
        UpdateChannel::Stable => format!("https://api.github.com/repos/{REPO}/releases/latest"),
        UpdateChannel::Testing => format!("https://api.github.com/repos/{REPO}/releases?per_page=100"),
    };
    let mut args = vec![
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
    ];
    append_proxy_args(&mut args, proxy);
    args.push(url);
    let out = omp::run_command("curl", &args, Duration::from_secs(40), None)
        .map_err(|e| format!("update check needs curl on PATH: {e}"))?;
    if !out.success {
        return Err(format!("update check failed: {}", out.stderr.trim()));
    }
    let (body, status) = match out.stdout.rsplit_once('\n') {
        Some((b, s)) => (b, s.trim().parse::<u16>().unwrap_or(0)),
        None => (out.stdout.as_str(), 0),
    };
    parse_release_response(body, status, channel)
}

fn parse_release_json(json: &serde_json::Value) -> Option<Release> {
    let tag = json.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if tag.is_empty() {
        return None;
    }
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    let flagged_prerelease = json.get("prerelease").and_then(|v| v.as_bool()).unwrap_or(false);
    let assets = json.get("assets").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    Some(Release {
        prerelease: flagged_prerelease || is_prerelease_version(&version),
        version,
        tag,
        name: json.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        notes: json.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        html_url: json.get("html_url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        published_at: json.get("published_at").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        asset: pick_asset(&assets),
    })
}

fn parse_release_response(
    body: &str,
    status: u16,
    channel: UpdateChannel,
) -> Result<Option<Release>, String> {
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
    match channel {
        UpdateChannel::Stable => {
            // `/releases/latest` omits pre-releases, but also reject a tag-suffixed alpha/beta
            // if a repository ever marks one as stable by mistake.
            Ok(parse_release_json(&json).filter(|r| !r.prerelease))
        }
        UpdateChannel::Testing => {
            let list = json.as_array().ok_or_else(|| "invalid release list JSON".to_string())?;
            Ok(list
                .iter()
                .filter_map(parse_release_json)
                .max_by(|a, b| cmp_versions(&a.version, &b.version)))
        }
    }
}

/// Temporary working directory for update downloads and extraction.
/// Defaults to `~/.nyx/temp` and can be overridden by `tempDir` in `~/.nyx/config.json`.
pub fn updates_dir() -> PathBuf {
    config::resolve_temp_dir(&config::load_nyx_config().temp_dir)
}

/// Download a release asset into the configured temp directory and return its path.
pub fn download(
    release: &Release,
    proxy: Option<&str>,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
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

    let mut args = vec![
        "-fL".to_string(),
        "--retry".to_string(),
        "2".to_string(),
        "--connect-timeout".to_string(),
        "20".to_string(),
        "--max-time".to_string(),
        "900".to_string(),
        "-o".to_string(),
        tmp.to_string_lossy().to_string(),
    ];
    append_proxy_args(&mut args, proxy);
    args.push(asset.url.clone());
    let total = asset.size;
    let args_for_worker = args;
    let worker = std::thread::spawn(move || {
        omp::run_command("curl", &args_for_worker, Duration::from_secs(930), None)
    });
    let mut last_reported = 0u64;
    while !worker.is_finished() {
        let downloaded = fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
        if downloaded != last_reported {
            last_reported = downloaded;
            on_progress(downloaded, total);
        }
        std::thread::sleep(Duration::from_millis(80));
    }
    let out = worker.join().map_err(|_| "download worker panicked".to_string())?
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
    on_progress(len, total);
    fs::rename(&tmp, &dest).map_err(|e| format!("stage update: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(0o755));
    }
    Ok(dest)
}

#[cfg(windows)]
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
            "$ErrorActionPreference='Stop'; Wait-Process -Id {pid} -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 600; $installed=$false; try {{ Copy-Item -LiteralPath {} -Destination {} -Force; $installed=$true; Start-Process -FilePath {} }} catch {{ $_ | Out-File -FilePath {} -Append }}; if ($installed) {{ Remove-Item -LiteralPath {} -Force -ErrorAction SilentlyContinue }}",
            ps_quote(&staged.to_string_lossy()),
            ps_quote(&exe.to_string_lossy()),
            ps_quote(&exe.to_string_lossy()),
            ps_quote(&log.to_string_lossy()),
            ps_quote(&staged.to_string_lossy()),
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
    #[cfg(target_os = "macos")]
    {
        let is_zip = staged
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("zip"))
            .unwrap_or(false);
        if is_zip {
            let target = macos_app_target(&exe);
            let extract = updates_dir().join(format!("extract-{pid}"));
            let script = format!(
                "{{ while kill -0 {pid} 2>/dev/null; do sleep 0.2; done; rm -rf {extract}; mkdir -p {extract}; if ditto -x -k {staged} {extract} && NEW=$(find {extract} -maxdepth 2 -name 'Nyx.app' -print -quit) && [ -n \"$NEW\" ] && mkdir -p $(dirname {target}) && rm -rf {target} && ditto \"$NEW\" {target}; then rm -rf {extract}; rm -f {staged}; open {target}; fi; }} >>{log} 2>&1 &",
                staged = sh_quote(&staged.to_string_lossy()),
                extract = sh_quote(&extract.to_string_lossy()),
                target = sh_quote(&target.to_string_lossy()),
                log = sh_quote(&log.to_string_lossy()),
            );
            Command::new("sh")
                .arg("-c")
                .arg(script)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("start update helper: {e}"))?;
            return Ok(());
        }
    }
    #[cfg(not(windows))]
    {
        let script = format!(
            "{{ while kill -0 {pid} 2>/dev/null; do sleep 0.2; done; if cp -f {} {} && chmod +x {}; then rm -f {}; ( {} >/dev/null 2>&1 & ); fi; }} >>{} 2>&1 &",
            sh_quote(&staged.to_string_lossy()),
            sh_quote(&exe.to_string_lossy()),
            sh_quote(&exe.to_string_lossy()),
            sh_quote(&staged.to_string_lossy()),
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

#[cfg(target_os = "macos")]
fn macos_app_target(exe: &Path) -> PathBuf {
    exe.ancestors()
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
        .map(Path::to_path_buf)
        .unwrap_or_else(|| config::home_dir().join("Applications").join("Nyx.app"))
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
        assert!(is_newer("0.2.0-beta.10", "0.2.0-beta.2"));
        assert!(is_newer("0.2.0-beta.1", "0.2.0-alpha.9"));
        assert!(is_newer("0.2.0-alpha.1", "0.2.0-alpha"));
        assert!(is_newer("0.2.0-beta.1", "0.2.0-beta"));
    }

    #[test]
    fn release_response_parsing() {
        assert!(parse_release_response("{\"message\":\"Not Found\"}", 404, UpdateChannel::Stable).unwrap().is_none());
        let err = parse_release_response("{\"message\":\"API rate limit exceeded\"}", 403, UpdateChannel::Stable).unwrap_err();
        assert!(err.contains("rate limit"));
        let body = r#"{
            "tag_name": "v0.2.0",
            "name": "Nyx 0.2",
            "body": "Notes",
            "prerelease": false,
            "html_url": "https://github.com/Vincent-the-gamer/nyx/releases/tag/v0.2.0",
            "published_at": "2026-12-01T00:00:00Z",
            "assets": [
                {"name": "nyx-windows-x64.exe", "browser_download_url": "https://example.com/win", "size": 12},
                {"name": "nyx-macos-universal.zip", "browser_download_url": "https://example.com/mac", "size": 13},
                {"name": "nyx-linux-x64", "browser_download_url": "https://example.com/linux", "size": 14}
            ]
        }"#;
        let release = parse_release_response(body, 200, UpdateChannel::Stable).unwrap().unwrap();
        assert_eq!(release.version, "0.2.0");
        assert_eq!(release.tag, "v0.2.0");
        assert_eq!(release.notes, "Notes");
        assert!(!release.prerelease);
        let asset = release.asset.expect("platform asset selected");
        assert!(!asset.url.is_empty());
    }

    #[test]
    fn stable_channel_rejects_prerelease_even_if_unflagged() {
        let body = r#"{"tag_name":"v0.2.0-beta.1","prerelease":false,"assets":[]}"#;
        assert!(parse_release_response(body, 200, UpdateChannel::Stable).unwrap().is_none());
        let flagged = r#"{"tag_name":"v0.2.0","prerelease":true,"assets":[]}"#;
        assert!(parse_release_response(flagged, 200, UpdateChannel::Stable).unwrap().is_none());
    }

    #[test]
    fn testing_channel_selects_newest_alpha_or_beta() {
        let body = r#"[
            {"tag_name":"v0.1.0","name":"stable","prerelease":false,"assets":[{"name":"nyx-windows-x64.exe","browser_download_url":"https://example.com/stable","size":1}]},
            {"tag_name":"v0.2.0-alpha.2","name":"alpha2","prerelease":true,"assets":[]},
            {"tag_name":"v0.2.0-beta.1","name":"beta1","prerelease":true,"assets":[{"name":"nyx-windows-x64.exe","browser_download_url":"https://example.com/beta","size":2}]},
            {"tag_name":"v0.2.0-alpha.10","name":"alpha10","prerelease":true,"assets":[]}
        ]"#;
        let release = parse_release_response(body, 200, UpdateChannel::Testing).unwrap().unwrap();
        assert_eq!(release.version, "0.2.0-beta.1");
        assert!(release.prerelease);

        let stable_only = r#"[
            {"tag_name":"v0.1.0","prerelease":false,"assets":[]},
            {"tag_name":"v0.2.0","prerelease":false,"assets":[]}
        ]"#;
        let release = parse_release_response(stable_only, 200, UpdateChannel::Testing).unwrap().unwrap();
        assert_eq!(release.version, "0.2.0");
        assert!(!release.prerelease);

        let unmarked_alpha = r#"[
            {"tag_name":"v0.2.0","prerelease":false,"assets":[]},
            {"tag_name":"v0.3.0-alpha.1","prerelease":false,"assets":[]}
        ]"#;
        let release = parse_release_response(unmarked_alpha, 200, UpdateChannel::Testing).unwrap().unwrap();
        assert_eq!(release.version, "0.3.0-alpha.1");
        assert!(release.prerelease);

        // A stable release on the same core version sorts above its pre-releases.
        let same_core = r#"[
            {"tag_name":"v0.2.0","prerelease":false,"assets":[]},
            {"tag_name":"v0.2.0-beta.1","prerelease":true,"assets":[]}
        ]"#;
        let release = parse_release_response(same_core, 200, UpdateChannel::Testing).unwrap().unwrap();
        assert_eq!(release.version, "0.2.0");
        assert!(!release.prerelease);
    }

    #[test]
    fn parses_system_proxy_formats() {
        assert_eq!(
            parse_windows_proxy_server("http=127.0.0.1:7890;https=127.0.0.1:7891"),
            Some("http://127.0.0.1:7891".into())
        );
        assert_eq!(
            parse_windows_proxy_server("10.0.0.2:8080"),
            Some("http://10.0.0.2:8080".into())
        );
        assert_eq!(parse_windows_proxy_server("  "), None);

        let mac = "HTTPEnable : 0\nHTTPProxy : 127.0.0.1\nHTTPPort : 7890\nHTTPSEnable : 1\nHTTPSProxy : 10.0.0.5\nHTTPSPort : 8443\n";
        assert_eq!(parse_scutil_proxy(mac), Some("http://10.0.0.5:8443".into()));
        let socks = "HTTPEnable : 0\nSOCKSEnable : 1\nSOCKSProxy : 127.0.0.1\nSOCKSPort : 1080\n";
        assert_eq!(parse_scutil_proxy(socks), Some("socks5h://127.0.0.1:1080".into()));
    }

    #[test]
    fn proxy_resolution_respects_toggle_and_manual_fields() {
        let mut cfg = config::NyxConfig::default();
        assert_eq!(resolve_proxy(&cfg).unwrap(), None);

        cfg.update_proxy = true;
        cfg.update_proxy_host = "127.0.0.1".into();
        cfg.update_proxy_port = "7890".into();
        assert_eq!(resolve_proxy(&cfg).unwrap().as_deref(), Some("http://127.0.0.1:7890"));

        cfg.update_proxy_host = "socks5h://localhost".into();
        cfg.update_proxy_port = "1080".into();
        assert_eq!(resolve_proxy(&cfg).unwrap().as_deref(), Some("socks5h://localhost:1080"));

        cfg.update_proxy_host.clear();
        assert!(resolve_proxy(&cfg).is_err());
        cfg.update_proxy_host = "127.0.0.1".into();
        cfg.update_proxy_port = "0".into();
        assert!(resolve_proxy(&cfg).is_err());
    }

    #[test]
    fn human_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(2048), "2 KB");
        assert_eq!(human_size(3 * 1024 * 1024), "3.0 MB");
    }
}
