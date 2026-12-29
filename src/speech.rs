//! Speech-model preparation for Nyx dictation.
//!
//! omp's RPC dictation_start downloads a missing model inside the worker, but that
//! download has no RPC progress event. Nyx checks the model first and, when needed,
//! runs `omp setup speech` itself while streaming its progress into the composer strip.
//! Once the speech-to-text model is ready the process is stopped before omp spends time
//! downloading unrelated text-to-speech assets; the RPC worker then opens the microphone.

use crate::omp;
use serde_json::Value;
use std::collections::VecDeque;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct SpeechProgress {
    pub percent: Option<f32>,
    pub label: String,
}

/// Ask omp whether the configured speech-to-text model is already cached.
pub fn check_ready(omp_bin: &str, cwd: &Path) -> Result<bool, String> {
    let args: Vec<String> = ["setup", "speech", "--check", "--json"]
        .into_iter()
        .map(str::to_string)
        .collect();
    let out = omp::run_command_in(omp_bin, &args, Some(cwd), Duration::from_secs(25), None)
        .map_err(|e| format!("could not run `{omp_bin} setup speech --check`: {e}"))?;
    let stdout = out.stdout;
    if let Ok(value) = serde_json::from_str::<Value>(stdout.trim()) {
        if let Some(ready) = value
            .get("Speech-to-Text model")
            .and_then(|v| v.get("ready"))
            .and_then(Value::as_bool)
        {
            return Ok(ready);
        }
    }
    let stdout_text = stdout;
    let stderr = out.stderr;
    let detail = if stderr.trim().is_empty() {
        stdout_text.trim()
    } else {
        stderr.trim()
    };
    if detail.is_empty() {
        Err("could not read speech model status from omp".into())
    } else {
        Err(format!("could not read speech model status from omp: {detail}"))
    }
}

/// Run `omp setup speech`, stream the speech-to-text download percentage, and stop as
/// soon as the speech-to-text model is ready (so the TTS model is not downloaded as a
/// side effect of dictation).
pub fn download_model<F>(
    omp_bin: &str,
    cwd: &Path,
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<(), String>
where
    F: Fn(SpeechProgress) + Send + 'static,
{
    let mut cmd = Command::new(omp_bin);
    cmd.args(["setup", "speech"])
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    omp::prepare_child(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("could not start `{omp_bin} setup speech`: {e}"))?;
    let tracked = match omp::track_child(&child) {
        Ok(guard) => guard,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("omp setup speech: {e}"));
        }
    };
    let stdout = child.stdout.take().ok_or_else(|| "no stdout pipe for omp setup speech".to_string())?;
    let stderr = child.stderr.take().ok_or_else(|| "no stderr pipe for omp setup speech".to_string())?;

    let ready = Arc::new(AtomicBool::new(false));
    let stdout_tail = Arc::new(Mutex::new(VecDeque::<String>::new()));
    let stderr_tail = Arc::new(Mutex::new(VecDeque::<String>::new()));

    let ready_reader = ready.clone();
    let out_tail_reader = stdout_tail.clone();
    let out_thread = thread::spawn(move || {
        let mut reader = stdout;
        let mut buf = [0u8; 8192];
        let mut pending: Vec<u8> = Vec::new();
        let mut last_percent: Option<f32> = None;
        let mut last_label = String::new();
        loop {
            let n = match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            for &b in &buf[..n] {
                if b == b'\n' || b == b'\r' {
                    if !pending.is_empty() {
                        handle_output_line(
                            &pending,
                            &ready_reader,
                            &out_tail_reader,
                            &mut last_percent,
                            &mut last_label,
                            &on_progress,
                        );
                        pending.clear();
                    }
                } else {
                    pending.push(b);
                    if pending.len() > 8192 {
                        handle_output_line(
                            &pending,
                            &ready_reader,
                            &out_tail_reader,
                            &mut last_percent,
                            &mut last_label,
                            &on_progress,
                        );
                        pending.clear();
                    }
                }
            }
        }
        if !pending.is_empty() {
            handle_output_line(
                &pending,
                &ready_reader,
                &out_tail_reader,
                &mut last_percent,
                &mut last_label,
                &on_progress,
            );
        }
    });

    let err_tail_reader = stderr_tail.clone();
    let err_thread = thread::spawn(move || read_tail(stderr, err_tail_reader));

    let mut success = false;
    let mut cancelled = false;
    let mut exit_status = None;
    loop {
        if ready.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            success = true;
            break;
        }
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            cancelled = true;
            break;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                exit_status = Some(status);
                break;
            }
            Ok(None) => thread::sleep(Duration::from_millis(25)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("waiting for omp setup speech: {e}"));
            }
        }
    }
    drop(tracked);
    let _ = out_thread.join();
    let _ = err_thread.join();

    if cancelled || cancel.load(Ordering::SeqCst) {
        return Err("cancelled".into());
    }
    if success || ready.load(Ordering::SeqCst) {
        let _ = on_progress;
        return Ok(());
    }
    if exit_status.map(|s| s.success()).unwrap_or(false) {
        return Ok(());
    }
    let detail = tail_detail(&stdout_tail)
        .or_else(|| tail_detail(&stderr_tail))
        .unwrap_or_else(|| "omp setup speech failed".into());
    Err(format!("speech model download failed: {detail}"))
}

fn handle_output_line<F>(
    raw: &[u8],
    ready: &Arc<AtomicBool>,
    tail: &Arc<Mutex<VecDeque<String>>>,
    last_percent: &mut Option<f32>,
    last_label: &mut String,
    on_progress: &F,
) where
    F: Fn(SpeechProgress),
{
    let Some(line) = clean_line(raw) else { return };
    if ready.load(Ordering::Relaxed) {
        return;
    }
    push_tail(tail, &line);
    let lower = line.to_ascii_lowercase();
    if lower.contains("speech-to-text model ready") || line.contains("Speech-to-Text model ready") {
        ready.store(true, Ordering::SeqCst);
        *last_percent = Some(100.0);
        *last_label = "Speech-to-Text model ready".into();
        on_progress(SpeechProgress { percent: Some(100.0), label: "Speech-to-Text model ready".into() });
        return;
    }
    if let Some(percent) = last_percent_in(&line) {
        let label = download_label(&line);
        let pct = percent.clamp(0.0, 100.0);
        let changed_enough = last_percent.map(|p| (p - pct).abs() >= 1.0).unwrap_or(true);
        if changed_enough || *last_label != label {
            *last_percent = Some(pct);
            *last_label = label.clone();
            on_progress(SpeechProgress { percent: Some(pct), label });
        }
        return;
    }
    if line.starts_with("Preparing ") && line.to_ascii_lowercase().contains("model") {
        let label = line.trim_end_matches('.').to_string();
        if *last_label != label {
            *last_label = label.clone();
            on_progress(SpeechProgress { percent: None, label });
        }
    }
}

fn read_tail<R: Read>(mut reader: R, tail: Arc<Mutex<VecDeque<String>>>) {
    let mut buf = [0u8; 4096];
    let mut pending: Vec<u8> = Vec::new();
    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        for &b in &buf[..n] {
            if b == b'\n' || b == b'\r' {
                if let Some(line) = clean_line(&pending) {
                    push_tail(&tail, &line);
                }
                pending.clear();
            } else {
                pending.push(b);
            }
        }
    }
    if let Some(line) = clean_line(&pending) {
        push_tail(&tail, &line);
    }
}

fn push_tail(tail: &Arc<Mutex<VecDeque<String>>>, line: &str) {
    if let Ok(mut q) = tail.lock() {
        q.push_back(line.to_string());
        while q.len() > 24 {
            q.pop_front();
        }
    }
}

fn tail_detail(tail: &Arc<Mutex<VecDeque<String>>>) -> Option<String> {
    let q = tail.lock().ok()?;
    let lines: Vec<String> = q
        .iter()
        .rev()
        .filter(|l| !l.trim().is_empty())
        .take(4)
        .cloned()
        .collect();
    if lines.is_empty() {
        None
    } else {
        Some(lines.into_iter().rev().collect::<Vec<_>>().join(" · "))
    }
}

fn clean_line(raw: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(raw);
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for n in chars.by_ref() {
                    if n.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if !c.is_control() {
            out.push(c);
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn last_percent_in(line: &str) -> Option<f32> {
    let idx = line.rfind('%')?;
    let prefix = &line[..idx];
    let start = prefix
        .rfind(|c: char| !(c.is_ascii_digit() || c == '.'))
        .map(|i| i + 1)
        .unwrap_or(0);
    prefix[start..].trim().parse::<f32>().ok()
}

fn download_label(line: &str) -> String {
    if let Some(pos) = line.find("Downloading ") {
        let rest = &line[pos + "Downloading ".len()..];
        if let Some(paren) = rest.rfind(" (") {
            return rest[..paren].trim().to_string();
        }
        return rest.trim().to_string();
    }
    line.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_omp_progress_lines() {
        let line = "Downloading Fluid Speech Pro (SoTA) model (37%)";
        assert_eq!(last_percent_in(line), Some(37.0));
        assert_eq!(download_label(line), "Fluid Speech Pro (SoTA) model");
        assert_eq!(clean_line(b"\x1b[36mDownloading thing (1%)\x1b[0m").as_deref(), Some("Downloading thing (1%)"));
    }

    #[test]
    fn cli_progress_callback_emits_and_marks_ready() {
        let ready = Arc::new(AtomicBool::new(false));
        let tail = Arc::new(Mutex::new(VecDeque::new()));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let seen2 = seen.clone();
        let mut last_percent = None;
        let mut last_label = String::new();
        let cb = move |p: SpeechProgress| seen2.lock().unwrap().push((p.percent, p.label));
        handle_output_line(
            b"Downloading Fluid Speech Pro (SoTA) model (42%)",
            &ready,
            &tail,
            &mut last_percent,
            &mut last_label,
            &cb,
        );
        handle_output_line(
            b"Speech-to-Text model ready",
            &ready,
            &tail,
            &mut last_percent,
            &mut last_label,
            &cb,
        );
        assert!(ready.load(Ordering::SeqCst));
        let seen = seen.lock().unwrap();
        assert_eq!(seen[0].0, Some(42.0));
        assert_eq!(seen[0].1, "Fluid Speech Pro (SoTA) model");
        assert_eq!(seen.last().unwrap().0, Some(100.0));
    }

    #[test]
    fn progress_callback_is_throttled_until_percent_changes() {
        let ready = Arc::new(AtomicBool::new(false));
        let tail = Arc::new(Mutex::new(VecDeque::new()));
        let seen = Arc::new(Mutex::new(0usize));
        let seen2 = seen.clone();
        let mut last_percent = None;
        let mut last_label = String::new();
        let cb = move |_p: SpeechProgress| *seen2.lock().unwrap() += 1;
        for _ in 0..5 {
            handle_output_line(b"Downloading Model (0%)", &ready, &tail, &mut last_percent, &mut last_label, &cb);
        }
        handle_output_line(b"Downloading Model (1%)", &ready, &tail, &mut last_percent, &mut last_label, &cb);
        assert_eq!(*seen.lock().unwrap(), 2);
    }
}
