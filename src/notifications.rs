//! Cross-platform desktop notifications for Nyx.
//!
//! Windows uses the Windows Runtime toast API through PowerShell, macOS uses
//! `osascript` (Notification Center), and Linux uses `notify-send` with a
//! `gdbus` fallback to the freedesktop notification service. Every command runs
//! in a background thread so a slow desktop notification daemon never blocks
//! the egui event loop.

use crate::config::NyxConfig;
use crate::protocol::{Message, Role};
use serde_json::Value;
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotificationKind {
    Approval,
    Input,
    Complete,
    Error,
    Extension,
}

/// One notification-worthy event extracted from an omp RPC frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationEvent {
    pub kind: NotificationKind,
    pub detail: String,
}

impl NotificationEvent {
    fn new(kind: NotificationKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: normalize_inline(&detail.into(), 180),
        }
    }
}

pub fn event_enabled(cfg: &NyxConfig, kind: NotificationKind) -> bool {
    match kind {
        NotificationKind::Approval => cfg.notify_approval,
        NotificationKind::Input => cfg.notify_input,
        NotificationKind::Complete => cfg.notify_complete,
        NotificationKind::Error => cfg.notify_error,
        NotificationKind::Extension => cfg.notify_extension,
    }
}

pub fn enabled(cfg: &NyxConfig, kind: NotificationKind) -> bool {
    cfg.notifications_enabled && event_enabled(cfg, kind)
}

pub fn set_event_enabled(cfg: &mut NyxConfig, kind: NotificationKind, value: bool) {
    match kind {
        NotificationKind::Approval => cfg.notify_approval = value,
        NotificationKind::Input => cfg.notify_input = value,
        NotificationKind::Complete => cfg.notify_complete = value,
        NotificationKind::Error => cfg.notify_error = value,
        NotificationKind::Extension => cfg.notify_extension = value,
    }
}

/// Extract a system-notification event from an omp RPC frame.
///
/// `suppress_login_prompt` is true while the active worker is signing in, so
/// OAuth code-entry dialogs do not look like ordinary agent input requests.
pub fn event_from_frame(frame: &Value, suppress_login_prompt: bool) -> Option<NotificationEvent> {
    match frame.get("type").and_then(Value::as_str)? {
        "extension_ui_request" => event_from_ui_request(frame, suppress_login_prompt),
        "prompt_result" => event_from_prompt_result(frame),
        "nyx_session_closed" => {
            let detail = frame
                .get("stderr")
                .and_then(Value::as_str)
                .and_then(|s| s.lines().map(str::trim).find(|line| !line.is_empty()))
                .unwrap_or("");
            Some(NotificationEvent::new(NotificationKind::Error, detail))
        }
        _ => None,
    }
}

fn event_from_ui_request(frame: &Value, suppress_login_prompt: bool) -> Option<NotificationEvent> {
    let method = frame.get("method").and_then(Value::as_str)?;
    match method {
        "notify" => {
            let detail = frame
                .get("message")
                .or_else(|| frame.get("text"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if detail.trim().is_empty() {
                None
            } else {
                Some(NotificationEvent::new(NotificationKind::Extension, detail))
            }
        }
        "select"
            if frame
                .get("approval")
                .and_then(Value::as_bool)
                .unwrap_or(false) =>
        {
            Some(NotificationEvent::new(
                NotificationKind::Approval,
                ui_request_detail(frame),
            ))
        }
        "confirm" | "select" | "input" | "editor" | "ask" | "form" => {
            if suppress_login_prompt && matches!(method, "input" | "editor") {
                return None;
            }
            Some(NotificationEvent::new(
                NotificationKind::Input,
                ui_request_detail(frame),
            ))
        }
        _ => None,
    }
}

fn ui_request_detail(frame: &Value) -> String {
    let title = frame
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(title) = title {
        return title.to_string();
    }
    if let Some(message) = frame
        .get("message")
        .or_else(|| frame.get("body"))
        .or_else(|| frame.get("text"))
        .and_then(Value::as_str)
    {
        let first = message
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("");
        if !first.is_empty() {
            return first.to_string();
        }
    }
    if let Some(question) = frame
        .get("questions")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
    {
        for key in ["header", "question"] {
            if let Some(text) = question
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return text.to_string();
            }
        }
    }
    String::new()
}

fn event_from_prompt_result(frame: &Value) -> Option<NotificationEvent> {
    if frame.get("agentInvoked").and_then(Value::as_bool) == Some(false) {
        return None;
    }
    match frame.get("status").and_then(Value::as_str).unwrap_or("") {
        "completed" => Some(NotificationEvent::new(NotificationKind::Complete, "")),
        "error" => {
            let detail = frame
                .get("error")
                .and_then(|e| {
                    e.as_str()
                        .or_else(|| e.get("message").and_then(Value::as_str))
                })
                .or_else(|| frame.get("message").and_then(Value::as_str))
                .unwrap_or("");
            Some(NotificationEvent::new(NotificationKind::Error, detail))
        }
        _ => None,
    }
}

/// Latest assistant reply summary, used as the body of a completion notification.
pub fn last_assistant_preview(messages: &[Message]) -> Option<String> {
    for message in messages.iter().rev() {
        if message.role != Role::Assistant {
            continue;
        }
        let text = normalize_inline(&message.text(), 160);
        if !text.is_empty() {
            return Some(text);
        }
    }
    None
}

fn normalize_inline(raw: &str, max_chars: usize) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let count = collapsed.chars().count();
    if count <= max_chars {
        collapsed
    } else {
        let mut out: String = collapsed
            .chars()
            .take(max_chars.saturating_sub(1))
            .collect();
        out.push('…');
        out
    }
}

/// Show a native desktop notification. Never blocks the caller.
pub fn show(title: &str, body: &str) {
    let title = normalize_inline(title, 100);
    let body = normalize_inline(body, 300);
    if title.is_empty() && body.is_empty() {
        return;
    }
    let title = if title.is_empty() {
        "Nyx".to_string()
    } else {
        title
    };
    std::thread::spawn(move || {
        #[cfg(target_os = "windows")]
        show_windows(&title, &body);
        #[cfg(target_os = "macos")]
        show_macos(&title, &body);
        #[cfg(all(unix, not(target_os = "macos")))]
        show_linux(&title, &body);
        #[cfg(not(any(unix, windows)))]
        {
            let _ = (title, body);
        }
    });
}

#[cfg(target_os = "windows")]
fn show_windows(title: &str, body: &str) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = windows_toast_script(title, body);
    let encoded = utf16le_base64(&script);
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

#[cfg(target_os = "windows")]
fn utf16le_base64(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len() * 2);
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    crate::backend::encode_base64(&bytes)
}

#[cfg(target_os = "windows")]
fn windows_toast_script(title: &str, body: &str) -> String {
    let title_b64 = crate::backend::encode_base64(title.as_bytes());
    let body_b64 = crate::backend::encode_base64(body.as_bytes());
    format!(
        r#"$ErrorActionPreference = 'SilentlyContinue'
$appId = 'Nyx.Desktop'
$key = 'HKCU:\Software\Classes\AppUserModelId\' + $appId
if (-not (Test-Path $key)) {{
    New-Item -Path $key -Force | Out-Null
    Set-ItemProperty -Path $key -Name 'DisplayName' -Value 'Nyx' -ErrorAction SilentlyContinue
}}
$title = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{title_b64}'))
$body = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{body_b64}'))
[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null
$xml = New-Object Windows.Data.Xml.Dom.XmlDocument
$titleXml = [System.Security.SecurityElement]::Escape($title)
$bodyXml = [System.Security.SecurityElement]::Escape($body)
if ($bodyXml) {{
    $xml.LoadXml("<toast duration='short'><visual><binding template='ToastGeneric'><text>$titleXml</text><text>$bodyXml</text></binding></visual></toast>")
}} else {{
    $xml.LoadXml("<toast duration='short'><visual><binding template='ToastGeneric'><text>$titleXml</text></binding></visual></toast>")
}}
$toast = New-Object Windows.UI.Notifications.ToastNotification $xml
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($appId).Show($toast)
"#
    )
}

#[cfg(target_os = "macos")]
fn show_macos(title: &str, body: &str) {
    let script = format!(
        "display notification \"{}\" with title \"Nyx\" subtitle \"{}\"",
        applescript_escape(body),
        applescript_escape(title)
    );
    let _ = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(target_os = "macos")]
fn applescript_escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn show_linux(title: &str, body: &str) {
    let mut cmd = Command::new("notify-send");
    cmd.arg("-a").arg("Nyx").arg("-u").arg("normal").arg(title);
    if !body.is_empty() {
        cmd.arg(body);
    }
    let sent = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if sent {
        return;
    }
    let _ = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.Notifications",
            "--object-path",
            "/org/freedesktop/Notifications",
            "--method",
            "org.freedesktop.Notifications.Notify",
            "Nyx",
            "0",
            "",
            title,
            body,
            "[]",
            "{}",
            "5000",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn approval_select_emits_approval_event() {
        let event = event_from_frame(
            &json!({
                "type": "extension_ui_request",
                "id": "u1",
                "method": "select",
                "title": "Allow tool: bash",
                "approval": true,
                "options": ["Allow once", "Deny"]
            }),
            false,
        )
        .expect("approval notification");
        assert_eq!(event.kind, NotificationKind::Approval);
        assert_eq!(event.detail, "Allow tool: bash");
    }

    #[test]
    fn input_requests_emit_input_events_and_skip_login_prompts() {
        let ask = event_from_frame(
            &json!({
                "type": "extension_ui_request",
                "id": "u2",
                "method": "ask",
                "questions": [{"id": "q1", "header": "Choose a branch", "question": "Which branch?"}]
            }),
            false,
        )
        .expect("ask notification");
        assert_eq!(ask.kind, NotificationKind::Input);
        assert_eq!(ask.detail, "Choose a branch");

        assert!(event_from_frame(
            &json!({
                "type": "extension_ui_request",
                "id": "u3",
                "method": "input",
                "title": "Authorization code"
            }),
            true
        )
        .is_none());
    }

    #[test]
    fn notify_requests_emit_extension_events() {
        let event = event_from_frame(
            &json!({
                "type": "extension_ui_request",
                "id": "u4",
                "method": "notify",
                "message": "Build finished",
                "notifyType": "success"
            }),
            false,
        )
        .expect("extension notification");
        assert_eq!(event.kind, NotificationKind::Extension);
        assert_eq!(event.detail, "Build finished");
    }

    #[test]
    fn prompt_result_emits_completion_and_error_and_ignores_abort() {
        let done = event_from_frame(
            &json!({
                "type": "prompt_result",
                "agentInvoked": true,
                "status": "completed",
                "sessionSettled": true
            }),
            false,
        )
        .expect("completion notification");
        assert_eq!(done.kind, NotificationKind::Complete);

        let failed = event_from_frame(
            &json!({
                "type": "prompt_result",
                "agentInvoked": true,
                "status": "error",
                "sessionSettled": true,
                "error": {"message": "provider overloaded"}
            }),
            false,
        )
        .expect("error notification");
        assert_eq!(failed.kind, NotificationKind::Error);
        assert_eq!(failed.detail, "provider overloaded");

        assert!(event_from_frame(
            &json!({
                "type": "prompt_result",
                "agentInvoked": true,
                "status": "aborted",
                "sessionSettled": true
            }),
            false
        )
        .is_none());
    }

    #[test]
    fn notification_preferences_gate_each_event_kind() {
        let mut cfg = NyxConfig::default();
        assert!(enabled(&cfg, NotificationKind::Approval));
        assert!(enabled(&cfg, NotificationKind::Complete));
        set_event_enabled(&mut cfg, NotificationKind::Complete, false);
        assert!(!enabled(&cfg, NotificationKind::Complete));
        assert!(enabled(&cfg, NotificationKind::Approval));
        cfg.notifications_enabled = false;
        assert!(!enabled(&cfg, NotificationKind::Approval));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_toast_script_embeds_base64_payloads_and_app_id() {
        let script = windows_toast_script("Approval needed", "Session: Allow tool: bash");
        assert!(script.contains("CreateToastNotifier($appId)"));
        assert!(script.contains("Nyx.Desktop"));
        assert!(script.contains(&crate::backend::encode_base64("Approval needed".as_bytes())));
        assert!(script.contains(&crate::backend::encode_base64(
            "Session: Allow tool: bash".as_bytes()
        )));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn applescript_escape_escapes_quotes_and_backslashes() {
        assert_eq!(applescript_escape("a \"b\" \\ c"), "a \\\"b\\\" \\\\ c");
    }
}
