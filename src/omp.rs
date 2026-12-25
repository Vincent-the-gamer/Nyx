use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const EVENT_CAP: usize = 6000;
const STDERR_CAP: usize = 60;
const MAX_REASSEMBLED: usize = 68 * 1024 * 1024;

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn hide_console(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

#[derive(Debug, Clone)]
pub struct RunOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Spawn a command, collect piped output, and enforce a wall-clock timeout.
pub fn run_command(
    program: &str,
    args: &[String],
    timeout: Duration,
    stdin_data: Option<&str>,
) -> Result<RunOutput, String> {
    let mut cmd = Command::new(program);
    cmd.args(args).stdin(if stdin_data.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| format!("spawn {program}: {e}"))?;
    if let Some(data) = stdin_data {
        if let Some(mut stdin) = child.stdin.take() {
            let owned = data.to_owned();
            thread::spawn(move || {
                let _ = stdin.write_all(owned.as_bytes());
                let _ = stdin.flush();
            });
        }
    }
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let out_thread = thread::spawn(move || {
        let mut s = String::new();
        if let Some(p) = out_pipe.as_mut() {
            let mut buf = Vec::new();
            let _ = p.read_to_end(&mut buf);
            s = String::from_utf8_lossy(&buf).into_owned();
        }
        s
    });
    let err_thread = thread::spawn(move || {
        let mut s = String::new();
        if let Some(p) = err_pipe.as_mut() {
            let mut buf = Vec::new();
            let _ = p.read_to_end(&mut buf);
            s = String::from_utf8_lossy(&buf).into_owned();
        }
        s
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let stderr = err_thread.join().unwrap_or_default();
                    return Err(format!(
                        "{program} timed out after {}s{}",
                        timeout.as_secs(),
                        tail_suffix(&stderr)
                    ));
                }
                thread::sleep(Duration::from_millis(25));
            }
            Err(e) => return Err(format!("wait {program}: {e}")),
        }
    };
    let stdout = out_thread.join().unwrap_or_default();
    let stderr = err_thread.join().unwrap_or_default();
    Ok(RunOutput { success: status.success(), stdout, stderr })
}

fn tail_suffix(stderr: &str) -> String {
    let t = stderr.trim();
    if t.is_empty() {
        return String::new();
    }
    let short: String = t.chars().rev().take(240).collect::<String>().chars().rev().collect();
    format!(": {}", short.replace('\n', " "))
}

pub fn find_agent_dir(omp: &str, home: &Path) -> PathBuf {
    if let Ok(out) = run_command(omp, &["config".into(), "path".into()], Duration::from_secs(10), None) {
        if out.success {
            let line = out.stdout.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
            if !line.is_empty() {
                return PathBuf::from(line);
            }
        }
    }
    home.join(".omp").join("agent")
}

// ---------------------------------------------------------------------------
// Long-lived `omp --mode rpc-ui` worker
// ---------------------------------------------------------------------------

struct ChunkAcc {
    count: usize,
    byte_len: usize,
    parts: Vec<Option<Vec<u8>>>,
    got: usize,
    total: usize,
}

pub struct OmpSession {
    pub id: String,
    pub cwd: PathBuf,
    pub resume: Option<String>,
    pub approval_mode: Option<String>,
    pub created_at: u64,
    child: Mutex<Child>,
    stdin: Mutex<ChildStdin>,
    events: Mutex<VecDeque<(u64, Value)>>,
    seq: AtomicU64,
    ready: AtomicBool,
    closed: AtomicBool,
    stderr: Mutex<VecDeque<String>>,
}

pub struct SpawnOptions {
    pub cwd: PathBuf,
    pub resume: Option<String>,
    pub model: Option<String>,
    pub thinking: Option<String>,
    pub approval_mode: Option<String>,
    pub prewalk: bool,
    pub advisor: bool,
    pub no_session: bool,
}

impl OmpSession {
    pub fn spawn(omp: &str, opts: SpawnOptions) -> Result<Arc<Self>, String> {
        let cwd = if opts.cwd.as_os_str().is_empty() {
            std::env::current_dir().map_err(|e| format!("current dir: {e}"))?
        } else {
            opts.cwd.clone()
        };
        if !cwd.is_dir() {
            return Err(format!("workspace does not exist: {}", cwd.display()));
        }
        let mut args: Vec<String> = vec!["--mode".into(), "rpc-ui".into(), "--cwd".into(), cwd.to_string_lossy().to_string()];
        if opts.no_session {
            args.push("--no-session".into());
        }
        if let Some(path) = &opts.resume {
            args.push("--resume".into());
            args.push(path.clone());
        }
        if let Some(model) = opts.model.as_ref().filter(|m| !m.trim().is_empty()) {
            args.push("--model".into());
            args.push(model.clone());
        }
        if let Some(level) = opts.thinking.as_ref().filter(|m| !m.trim().is_empty()) {
            args.push("--thinking".into());
            args.push(level.clone());
        }
        if let Some(mode) = opts.approval_mode.as_ref().filter(|m| !m.trim().is_empty()) {
            args.push("--approval-mode".into());
            args.push(mode.clone());
        }
        if opts.prewalk {
            args.push("--prewalk".into());
        }
        if opts.advisor {
            args.push("--advisor".into());
        }
        let mut cmd = Command::new(omp);
        cmd.args(&args)
            .current_dir(&cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_console(&mut cmd);
        let mut child = cmd.spawn().map_err(|e| format!("could not start `{omp}`: {e}"))?;
        let stdin = child.stdin.take().ok_or_else(|| "no stdin pipe".to_string())?;
        let stdout = child.stdout.take().ok_or_else(|| "no stdout pipe".to_string())?;
        let stderr = child.stderr.take().ok_or_else(|| "no stderr pipe".to_string())?;
        let id = format!("s{:x}{:x}", now_ms(), std::process::id());
        let session = Arc::new(OmpSession {
            id: id.clone(),
            cwd,
            resume: opts.resume,
            approval_mode: opts.approval_mode,
            created_at: now_ms(),
            child: Mutex::new(child),
            stdin: Mutex::new(stdin),
            events: Mutex::new(VecDeque::new()),
            seq: AtomicU64::new(0),
            ready: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            stderr: Mutex::new(VecDeque::new()),
        });
        let s_err = session.clone();
        thread::Builder::new()
            .name(format!("nyx-stderr-{id}"))
            .spawn(move || {
                for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                    let mut q = s_err.stderr.lock().unwrap();
                    q.push_back(line);
                    while q.len() > STDERR_CAP {
                        q.pop_front();
                    }
                }
            })
            .map_err(|e| format!("stderr thread: {e}"))?;
        let s_out = session.clone();
        thread::Builder::new()
            .name(format!("nyx-rpc-{id}"))
            .spawn(move || s_out.read_loop(stdout))
            .map_err(|e| format!("rpc thread: {e}"))?;
        Ok(session)
    }

    pub fn wait_ready(&self, timeout: Duration) -> Result<(), String> {
        let start = Instant::now();
        while start.elapsed() < timeout {
            if self.ready.load(Ordering::SeqCst) {
                return Ok(());
            }
            if self.closed.load(Ordering::SeqCst) {
                return Err(format!("omp exited before it was ready{}", tail_suffix(&self.stderr_tail())));
            }
            thread::sleep(Duration::from_millis(20));
        }
        Err(format!("omp did not become ready in {}s{}", timeout.as_secs(), tail_suffix(&self.stderr_tail())))
    }

    fn read_loop(self: Arc<Self>, stdout: std::process::ChildStdout) {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let mut chunks: HashMap<String, ChunkAcc> = HashMap::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let frame: Value = match serde_json::from_str(trimmed) {
                        Ok(v) => v,
                        Err(e) => {
                            self.push(json!({"type":"nyx_parse_error","error": format!("invalid JSON from omp: {e}")}));
                            continue;
                        }
                    };
                    if frame.get("type").and_then(Value::as_str) == Some("rpc_chunk") {
                        if let Some(logical) = reassemble_chunk(&mut chunks, &frame) {
                            match logical {
                                Ok(v) => self.emit(v),
                                Err(e) => self.push(json!({"type":"rpc_frame_error","error": e})),
                            }
                        }
                        continue;
                    }
                    self.emit(frame);
                }
                Err(_) => break,
            }
        }
        self.closed.store(true, Ordering::SeqCst);
        let stderr = self.stderr.lock().unwrap();
        let tail: Vec<String> = stderr.iter().rev().take(8).rev().cloned().collect();
        drop(stderr);
        self.push(json!({
            "type": "nyx_session_closed",
            "stderr": tail.join("\n"),
        }));
    }

    fn emit(&self, mut frame: Value) {
        if frame.get("type").and_then(Value::as_str) == Some("ready") {
            self.ready.store(true, Ordering::SeqCst);
        }
        // `get_state` carries the full system prompt and tool schemas. The GUI never renders
        // those, and forwarding them on every status refresh would bloat the event ring.
        if frame.get("type").and_then(Value::as_str) == Some("response")
            && frame.get("command").and_then(Value::as_str) == Some("get_state")
        {
            if let Some(data) = frame.get_mut("data").and_then(Value::as_object_mut) {
                data.remove("systemPrompt");
                data.remove("dumpTools");
            }
        }
        self.push(frame);
    }

    fn push(&self, frame: Value) {
        let seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        let mut q = self.events.lock().unwrap();
        q.push_back((seq, frame));
        while q.len() > EVENT_CAP {
            q.pop_front();
        }
    }

    pub fn send(&self, command: &Value) -> Result<(), String> {
        if self.closed.load(Ordering::SeqCst) {
            return Err("omp worker is closed".into());
        }
        let mut line = serde_json::to_string(command).map_err(|e| e.to_string())?;
        line.push('\n');
        let mut stdin = self.stdin.lock().unwrap();
        stdin.write_all(line.as_bytes()).map_err(|e| format!("write to omp: {e}"))?;
        stdin.flush().map_err(|e| format!("flush omp stdin: {e}"))
    }

    pub fn poll(&self, since: u64) -> Value {
        let q = self.events.lock().unwrap();
        let oldest = q.front().map(|(s, _)| *s).unwrap_or(0);
        let next = q.back().map(|(s, _)| *s).unwrap_or(since);
        let reset = since > next || (since != 0 && since + 1 < oldest);
        let frames: Vec<Value> = q
            .iter()
            .filter(|(s, _)| if reset { true } else { *s > since })
            .map(|(_, v)| v.clone())
            .collect();
        json!({
            "frames": frames,
            "next": if reset { next } else { next.max(since) },
            "reset": reset,
            "ready": self.ready.load(Ordering::SeqCst),
            "closed": self.closed.load(Ordering::SeqCst),
        })
    }

    pub fn stderr_tail(&self) -> String {
        let q = self.stderr.lock().unwrap();
        q.iter().rev().take(8).rev().cloned().collect::<Vec<_>>().join("\n")
    }

    pub fn info(&self) -> Value {
        json!({
            "id": self.id,
            "cwd": self.cwd.to_string_lossy(),
            "resume": self.resume,
            "approvalMode": self.approval_mode,
            "ready": self.ready.load(Ordering::SeqCst),
            "closed": self.closed.load(Ordering::SeqCst),
            "createdAt": self.created_at,
            "stderr": self.stderr_tail(),
        })
    }

    pub fn kill(&self) {
        let mut child = self.child.lock().unwrap();
        let _ = child.kill();
        let _ = child.wait();
        self.closed.store(true, Ordering::SeqCst);
    }
}

impl Drop for OmpSession {
    fn drop(&mut self) {
        let _ = self.child.lock().map(|mut c| {
            let _ = c.kill();
            let _ = c.wait();
        });
    }
}

fn reassemble_chunk(
    chunks: &mut HashMap<String, ChunkAcc>,
    frame: &Value,
) -> Option<Result<Value, String>> {
    let id = frame.get("chunkId").and_then(Value::as_str)?.to_string();
    let index = frame.get("index").and_then(Value::as_u64)? as usize;
    let count = frame.get("count").and_then(Value::as_u64)? as usize;
    let byte_len = frame.get("byteLength").and_then(Value::as_u64)? as usize;
    let data = frame.get("data").and_then(Value::as_str)?;
    if count == 0 || index >= count || byte_len > MAX_REASSEMBLED {
        chunks.remove(&id);
        return Some(Err("invalid rpc_chunk header".into()));
    }
    let acc = chunks.entry(id.clone()).or_insert_with(|| ChunkAcc {
        count,
        byte_len,
        parts: vec![None; count],
        got: 0,
        total: 0,
    });
    if acc.count != count || acc.byte_len != byte_len || acc.parts[index].is_some() {
        chunks.remove(&id);
        return Some(Err("inconsistent or duplicate rpc_chunk".into()));
    }
    let bytes = match decode_base64(data) {
        Ok(b) => b,
        Err(e) => {
            chunks.remove(&id);
            return Some(Err(format!("bad rpc_chunk base64: {e}")));
        }
    };
    acc.total += bytes.len();
    if acc.total > acc.byte_len {
        chunks.remove(&id);
        return Some(Err("rpc_chunk sequence exceeded byteLength".into()));
    }
    acc.parts[index] = Some(bytes);
    acc.got += 1;
    if acc.got < acc.count {
        return None;
    }
    let acc = chunks.remove(&id)?;
    let mut all = Vec::with_capacity(acc.byte_len);
    for part in acc.parts.into_iter() {
        match part {
            Some(p) => all.extend_from_slice(&p),
            None => return Some(Err("rpc_chunk sequence missing a part".into())),
        }
    }
    if all.len() != acc.byte_len {
        return Some(Err("rpc_chunk reassembled length mismatch".into()));
    }
    let text = match String::from_utf8(all) {
        Ok(t) => t,
        Err(_) => return Some(Err("rpc_chunk payload is not UTF-8".into())),
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(v) => Some(Ok(v)),
        Err(e) => Some(Err(format!("rpc_chunk payload is not JSON: {e}"))),
    }
}

pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut quad = [0u8; 4];
    let mut n = 0usize;
    for b in input.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => 64,
            _ => return Err("invalid character".into()),
        };
        quad[n] = val;
        n += 1;
        if n == 4 {
            if quad[0] == 64 || quad[1] == 64 {
                return Err("misplaced padding".into());
            }
            out.push((quad[0] << 2) | (quad[1] >> 4));
            if quad[2] != 64 {
                out.push((quad[1] << 4) | (quad[2] >> 2));
                if quad[3] != 64 {
                    out.push((quad[2] << 6) | quad[3]);
                }
            }
            n = 0;
        }
    }
    if n != 0 {
        return Err("truncated base64".into());
    }
    Ok(out)
}
