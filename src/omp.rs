use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, Weak};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const EVENT_CAP: usize = 6000;
const STDERR_CAP: usize = 60;
const MAX_REASSEMBLED: usize = 68 * 1024 * 1024;

#[cfg(windows)]
mod win_job {
    use std::mem::{size_of, zeroed};
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    pub(super) struct Job {
        handle: usize,
    }

    impl Job {
        pub(super) fn create() -> Option<Self> {
            // SAFETY: null attributes/name create an unnamed job owned by this process.
            unsafe {
                let raw = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if raw.is_null() {
                    return None;
                }
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let configured = SetInformationJobObject(
                    raw,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if configured == 0 {
                    CloseHandle(raw);
                    return None;
                }
                Some(Self { handle: raw as usize })
            }
        }

        fn raw(&self) -> HANDLE {
            self.handle as HANDLE
        }

        pub(super) fn attach(&self, child: &Child) -> bool {
            // SAFETY: both handles are valid for the duration of the call.
            unsafe { AssignProcessToJobObject(self.raw(), child.as_raw_handle() as HANDLE) != 0 }
        }

        pub(super) fn terminate(&self) {
            // SAFETY: this guard owns the job handle.
            unsafe {
                TerminateJobObject(self.raw(), 1);
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // Closing the last job handle kills any process still assigned to it.
            unsafe {
                CloseHandle(self.raw());
            }
        }
    }

    static AUX_JOB: OnceLock<Option<Job>> = OnceLock::new();

    pub(super) fn attach_aux(child: &Child) {
        if let Some(job) = AUX_JOB.get_or_init(Job::create).as_ref() {
            job.attach(child);
        }
    }

    pub(super) fn terminate_aux() {
        if let Some(Some(job)) = AUX_JOB.get() {
            job.terminate();
        }
    }

    pub(super) fn terminate_pid(pid: u32) {
        // SAFETY: handles are checked and closed before returning.
        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if !handle.is_null() {
                TerminateProcess(handle, 1);
                CloseHandle(handle);
            }
        }
    }
}

static LIVE_SESSIONS: LazyLock<Mutex<Vec<Weak<OmpSession>>>> = LazyLock::new(|| Mutex::new(Vec::new()));
static TRACKED_PIDS: LazyLock<Mutex<Vec<u32>>> = LazyLock::new(|| Mutex::new(Vec::new()));
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);

/// A helper `omp` child (or other subprocess) tracked for cleanup when Nyx exits.
pub struct TrackedChild {
    pid: u32,
}

impl TrackedChild {
    pub fn terminate(&self) {
        terminate_pid(self.pid);
    }
}

impl Drop for TrackedChild {
    fn drop(&mut self) {
        let mut pids = TRACKED_PIDS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(idx) = pids.iter().position(|p| *p == self.pid) {
            pids.remove(idx);
        }
    }
}

/// Put a child in its own process group on Unix and hide its console on Windows.
pub fn prepare_child(cmd: &mut Command) {
    hide_console(cmd);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
}

/// Attach a helper child to the process-lifetime guard used for child cleanup.
pub fn track_child(child: &Child) -> Result<TrackedChild, String> {
    #[cfg(windows)]
    win_job::attach_aux(child);
    let pid = child.id();
    let mut pids = TRACKED_PIDS.lock().map_err(|_| "child registry poisoned".to_string())?;
    if SHUTTING_DOWN.load(Ordering::SeqCst) {
        return Err("Nyx is shutting down".into());
    }
    pids.push(pid);
    Ok(TrackedChild { pid })
}

#[cfg(windows)]
fn terminate_pid(pid: u32) {
    win_job::terminate_pid(pid);
}

#[cfg(unix)]
fn terminate_pid(pid: u32) {
    let pid = pid as i32;
    // SAFETY: kill(2) only signals the tracked child's process group and pid.
    unsafe {
        libc::kill(-pid, libc::SIGKILL);
        libc::kill(pid, libc::SIGKILL);
    }
}

#[cfg(not(any(unix, windows)))]
fn terminate_pid(_pid: u32) {}

#[cfg(unix)]
extern "C" fn shutdown_at_exit() {
    shutdown_all();
}

/// Also clean up on platform `exit()` paths that bypass Rust `Drop` (notably macOS
/// `NSApplication terminate:`). Windows is covered by the job-object kill-on-close guard.
pub fn install_exit_cleanup() {
    #[cfg(unix)]
    unsafe {
        libc::atexit(shutdown_at_exit);
    }
}

/// Kill every worker and helper process spawned by this Nyx process and prevent new
/// children from starting while the application exits.
pub fn shutdown_all() {
    SHUTTING_DOWN.store(true, Ordering::SeqCst);
    let sessions: Vec<Arc<OmpSession>> = {
        let mut live = LIVE_SESSIONS.lock().unwrap_or_else(|e| e.into_inner());
        live.drain(..).filter_map(|w| w.upgrade()).collect()
    };
    for session in sessions {
        session.kill();
    }
    let pids: Vec<u32> = {
        let mut pids = TRACKED_PIDS.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *pids)
    };
    for pid in pids {
        terminate_pid(pid);
    }
    #[cfg(windows)]
    win_job::terminate_aux();
}

#[cfg(test)]
fn reset_process_registry_for_tests() {
    SHUTTING_DOWN.store(false, Ordering::SeqCst);
    LIVE_SESSIONS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    TRACKED_PIDS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

fn register_session(session: &Arc<OmpSession>) -> Result<(), String> {
    let mut live = LIVE_SESSIONS.lock().unwrap_or_else(|e| e.into_inner());
    live.retain(|w| w.strong_count() > 0);
    if SHUTTING_DOWN.load(Ordering::SeqCst) {
        return Err("Nyx is shutting down".into());
    }
    live.push(Arc::downgrade(session));
    Ok(())
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn hide_console(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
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
    run_command_in(program, args, None, timeout, stdin_data)
}

pub fn run_command_in(
    program: &str,
    args: &[String],
    cwd: Option<&Path>,
    timeout: Duration,
    stdin_data: Option<&str>,
) -> Result<RunOutput, String> {
    if SHUTTING_DOWN.load(Ordering::SeqCst) {
        return Err(format!("{program}: Nyx is shutting down"));
    }
    let mut cmd = Command::new(program);
    cmd.args(args).stdin(if stdin_data.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(cwd) = cwd {
        cmd.current_dir(cwd);
    }
    prepare_child(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| format!("spawn {program}: {e}"))?;
    let pid = child.id();
    let tracked = match track_child(&child) {
        Ok(guard) => guard,
        Err(e) => {
            terminate_pid(pid);
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{program}: {e}"));
        }
    };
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
                    terminate_pid(pid);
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
            Err(e) => {
                terminate_pid(pid);
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("wait {program}: {e}"));
            }
        }
    };
    // The child has been reaped; unregister before joining pipes so its pid can never
    // be reused and mistaken for a live tracked process during shutdown.
    drop(tracked);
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

/// Query the provider/login catalog from a short-lived `rpc-ui` process.
///
/// This does not depend on an active conversation worker, so the Models page can list
/// providers even while Nyx is running with lazy (not yet started) workers.
pub fn fetch_login_providers(omp: &str, cwd: &Path) -> Result<Vec<Value>, String> {
    let session = OmpSession::spawn(
        omp,
        SpawnOptions {
            cwd: cwd.to_path_buf(),
            resume: None,
            model: None,
            thinking: None,
            approval_mode: None,
            prewalk: false,
            advisor: false,
            no_session: true,
        },
    )?;
    let result = (|| -> Result<Vec<Value>, String> {
        session.wait_ready(Duration::from_secs(15))?;
        let since = session.latest_seq();
        let id = "nyx-login-providers";
        session.send(&json!({"type": "get_login_providers", "id": id}))?;
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut since = since;
        loop {
            let poll = session.poll(since);
            if let Some(next) = poll.get("next").and_then(Value::as_u64) {
                since = next;
            }
            if let Some(frames) = poll.get("frames").and_then(Value::as_array) {
                for frame in frames {
                    if frame.get("type").and_then(Value::as_str) != Some("response")
                        || frame.get("id").and_then(Value::as_str) != Some(id)
                    {
                        continue;
                    }
                    if !frame.get("success").and_then(Value::as_bool).unwrap_or(true) {
                        let err = frame
                            .get("error")
                            .and_then(Value::as_str)
                            .unwrap_or("omp failed to list login providers");
                        return Err(err.to_string());
                    }
                    return frame
                        .get("data")
                        .and_then(|d| d.get("providers"))
                        .and_then(Value::as_array)
                        .cloned()
                        .ok_or_else(|| "omp returned an invalid login provider list".to_string());
                }
            }
            if poll.get("closed").and_then(Value::as_bool).unwrap_or(false) {
                return Err(format!(
                    "omp exited before listing login providers{}",
                    tail_suffix(&session.stderr_tail())
                ));
            }
            if Instant::now() >= deadline {
                return Err("omp did not return login providers in time".into());
            }
            thread::sleep(Duration::from_millis(25));
        }
    })();
    session.kill();
    result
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

pub type SessionWaker = std::sync::Arc<dyn Fn() + Send + Sync>;

pub struct OmpSession {
    pub id: String,
    pub cwd: PathBuf,
    pid: u32,
    #[cfg(windows)]
    job: Option<win_job::Job>,
    child: Mutex<Child>,
    stdin: Mutex<ChildStdin>,
    events: Mutex<VecDeque<(u64, Value)>>,
    seq: AtomicU64,
    ready: AtomicBool,
    closed: AtomicBool,
    reaped: AtomicBool,
    stderr: Mutex<VecDeque<String>>,
    /// Wakes the UI when a new worker frame arrives, so idle polling is not needed.
    waker: Mutex<Option<SessionWaker>>,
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
        if SHUTTING_DOWN.load(Ordering::SeqCst) {
            return Err("Nyx is shutting down".into());
        }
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
        cmd.args(&args);
        Self::spawn_command(cmd, cwd, omp)
    }

    fn spawn_command(mut cmd: Command, cwd: PathBuf, label: &str) -> Result<Arc<Self>, String> {
        if SHUTTING_DOWN.load(Ordering::SeqCst) {
            return Err("Nyx is shutting down".into());
        }
        #[cfg(windows)]
        let job = win_job::Job::create();
        prepare_child(&mut cmd);
        cmd.current_dir(&cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| format!("could not start `{label}`: {e}"))?;
        #[cfg(windows)]
        let job = job.filter(|job| job.attach(&child));
        let pid = child.id();
        let stdin = child.stdin.take().ok_or_else(|| "no stdin pipe".to_string())?;
        let stdout = child.stdout.take().ok_or_else(|| "no stdout pipe".to_string())?;
        let stderr = child.stderr.take().ok_or_else(|| "no stderr pipe".to_string())?;
        let id = format!("s{:x}{:x}", now_ms(), std::process::id());
        let session = Arc::new(OmpSession {
            id: id.clone(),
            cwd,
            pid,
            #[cfg(windows)]
            job,
            child: Mutex::new(child),
            stdin: Mutex::new(stdin),
            events: Mutex::new(VecDeque::new()),
            seq: AtomicU64::new(0),
            ready: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            reaped: AtomicBool::new(false),
            stderr: Mutex::new(VecDeque::new()),
            waker: Mutex::new(None),
        });
        if let Err(e) = register_session(&session) {
            session.kill();
            return Err(e);
        }
        let s_err = Arc::downgrade(&session);
        if let Err(e) = thread::Builder::new()
            .name(format!("nyx-stderr-{id}"))
            .spawn(move || {
                let mut reader = BufReader::new(stderr);
                let mut line = String::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            let Some(session) = s_err.upgrade() else { break };
                            let mut q = session.stderr.lock().unwrap_or_else(|e| e.into_inner());
                            q.push_back(line.trim_end_matches(['\n', '\r']).to_string());
                            while q.len() > STDERR_CAP {
                                q.pop_front();
                            }
                        }
                    }
                }
            })
        {
            session.kill();
            return Err(format!("stderr thread: {e}"));
        }
        let s_out = Arc::downgrade(&session);
        if let Err(e) = thread::Builder::new()
            .name(format!("nyx-rpc-{id}"))
            .spawn(move || Self::read_loop_weak(s_out, stdout))
        {
            session.kill();
            return Err(format!("rpc thread: {e}"));
        }
        Ok(session)
    }

    #[cfg(test)]
    pub fn pid(&self) -> u32 {
        self.pid
    }

    #[cfg(test)]
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    pub fn set_waker(&self, waker: SessionWaker) {
        *self.waker.lock().unwrap() = Some(waker);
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

    fn read_loop_weak(session: Weak<Self>, stdout: std::process::ChildStdout) {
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
                    let Some(session) = session.upgrade() else { return };
                    let frame: Value = match serde_json::from_str(trimmed) {
                        Ok(v) => v,
                        Err(e) => {
                            session.push(json!({"type":"nyx_parse_error","error": format!("invalid JSON from omp: {e}")}));
                            continue;
                        }
                    };
                    if frame.get("type").and_then(Value::as_str) == Some("rpc_chunk") {
                        if let Some(logical) = reassemble_chunk(&mut chunks, &frame) {
                            match logical {
                                Ok(v) => session.emit(v),
                                Err(e) => session.push(json!({"type":"rpc_frame_error","error": e})),
                            }
                        }
                        continue;
                    }
                    session.emit(frame);
                }
                Err(_) => break,
            }
        }
        let Some(session) = session.upgrade() else { return };
        session.closed.store(true, Ordering::SeqCst);
        let stderr = session.stderr.lock().unwrap_or_else(|e| e.into_inner());
        let tail: Vec<String> = stderr.iter().rev().take(8).rev().cloned().collect();
        drop(stderr);
        session.push(json!({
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
        {
            let mut q = self.events.lock().unwrap();
            q.push_back((seq, frame));
            while q.len() > EVENT_CAP {
                q.pop_front();
            }
        }
        let waker = self.waker.lock().unwrap().clone();
        if let Some(waker) = waker {
            waker();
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

    pub fn latest_seq(&self) -> u64 {
        self.seq.load(Ordering::SeqCst)
    }

    pub fn stderr_tail(&self) -> String {
        let q = self.stderr.lock().unwrap();
        q.iter().rev().take(8).rev().cloned().collect::<Vec<_>>().join("\n")
    }

    pub fn kill(&self) {
        let mut child = self.child.lock().unwrap_or_else(|e| e.into_inner());
        if !self.reaped.load(Ordering::SeqCst) {
            #[cfg(windows)]
            {
                if let Some(job) = &self.job {
                    job.terminate();
                } else {
                    terminate_pid(self.pid);
                }
            }
            #[cfg(unix)]
            {
                let pid = self.pid as i32;
                // SAFETY: the child has not been reaped yet, so its pid cannot be reused.
                unsafe {
                    libc::kill(-pid, libc::SIGKILL);
                }
            }
            let _ = child.kill();
            let _ = child.wait();
            self.reaped.store(true, Ordering::SeqCst);
        }
        self.closed.store(true, Ordering::SeqCst);
    }
}

impl Drop for OmpSession {
    fn drop(&mut self) {
        self.kill();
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

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    struct RegistryReset;
    impl Drop for RegistryReset {
        fn drop(&mut self) {
            reset_process_registry_for_tests();
        }
    }

    #[test]
    fn fixture_child() {
        if std::env::var_os("NYX_OMP_TEST_CHILD").is_none() {
            return;
        }
        loop {
            thread::sleep(Duration::from_secs(60));
        }
    }

    fn fixture_command() -> Command {
        let exe = std::env::current_exe().unwrap();
        let mut cmd = Command::new(exe);
        cmd.args(["--exact", "omp::tests::fixture_child", "--nocapture"])
            .env("NYX_OMP_TEST_CHILD", "1");
        cmd
    }

    fn spawn_fixture_session() -> Arc<OmpSession> {
        let cmd = fixture_command();
        OmpSession::spawn_command(cmd, std::env::temp_dir(), "test fixture").unwrap()
    }

    #[cfg(windows)]
    fn process_alive(pid: u32) -> bool {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return false;
            }
            let mut code = 0u32;
            let ok = GetExitCodeProcess(handle, &mut code);
            CloseHandle(handle);
            ok != 0 && code == 259
        }
    }

    #[cfg(unix)]
    fn process_alive(pid: u32) -> bool {
        // SAFETY: signal 0 only probes whether the fixture pid still exists.
        unsafe { libc::kill(pid as i32, 0) == 0 }
    }

    #[cfg(not(any(unix, windows)))]
    fn process_alive(_pid: u32) -> bool {
        false
    }

    fn wait_dead(pid: u32) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            if !process_alive(pid) {
                return true;
            }
            thread::sleep(Duration::from_millis(25));
        }
        !process_alive(pid)
    }

    #[test]
    fn drop_and_shutdown_kill_spawned_children() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _reset = RegistryReset;

        // Dropping the last handle must kill the worker even though its reader threads
        // are still blocked on the child's pipes.
        let session = spawn_fixture_session();
        let pid = session.pid();
        assert!(process_alive(pid), "fixture child did not start");
        drop(session);
        assert!(wait_dead(pid), "dropping OmpSession left pid {pid} alive");

        // Shutdown must kill workers whose Arc is still held by a startup thread/app field.
        let session = spawn_fixture_session();
        let pid = session.pid();
        assert!(process_alive(pid), "fixture child did not start");
        shutdown_all();
        assert!(wait_dead(pid), "shutdown_all left worker pid {pid} alive");
        assert!(session.is_closed());
        drop(session);
        reset_process_registry_for_tests();

        // Helpers such as `omp setup speech` and `omp update` go through track_child.
        let mut cmd = fixture_command();
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        prepare_child(&mut cmd);
        let mut child = cmd.spawn().unwrap();
        let pid = child.id();
        let tracked = track_child(&child).unwrap();
        assert!(process_alive(pid), "fixture child did not start");
        shutdown_all();
        assert!(wait_dead(pid), "shutdown_all left helper pid {pid} alive");
        let _ = child.wait();
        drop(tracked);
    }
}
