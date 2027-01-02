//! omp RPC frame reducer and transcript model. Pure data + state transitions, no UI dependencies.
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolStatus {
    Pending,
    Running,
    Done,
    Error,
}

#[derive(Clone, Debug)]
pub struct ModelRef {
    pub provider: String,
    pub id: String,
    pub name: String,
    pub context_window: Option<u64>,
}

impl ModelRef {
    pub fn label(&self) -> String {
        if self.name.trim().is_empty() {
            format!("{}/{}", self.provider, self.id)
        } else {
            self.name.clone()
        }
    }

    pub fn selector(&self) -> String {
        format!("{}/{}", self.provider, self.id)
    }
}

pub fn parse_model(v: &Value) -> Option<ModelRef> {
    match v {
        Value::String(s) if !s.trim().is_empty() => {
            let (provider, id) = s
                .split_once('/')
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .unwrap_or_else(|| (String::new(), s.to_string()));
            Some(ModelRef { provider, id: id.clone(), name: id, context_window: None })
        }
        Value::Object(_) => {
            let provider = v.get("provider").and_then(Value::as_str).unwrap_or("").to_string();
            let id = v
                .get("id")
                .or_else(|| v.get("modelId"))
                .or_else(|| v.get("model"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if provider.is_empty() && id.is_empty() {
                return None;
            }
            let name = v.get("name").and_then(Value::as_str).unwrap_or(&id).to_string();
            let context_window = v
                .get("contextWindow")
                .or_else(|| v.get("contextWindowTokens"))
                .and_then(Value::as_u64)
                .filter(|w| *w > 0);
            Some(ModelRef { provider, id, name, context_window })
        }
        _ => None,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Usage {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    /// omp 19.8.16+: the provider omitted the cache-read count; zero is not a miss.
    pub cache_read_missing: bool,
    pub cost: f64,
    pub total: u64,
}

impl Usage {
    pub fn from_value(v: &Value) -> Option<Self> {
        let obj = v.as_object()?;
        let num = |key: &str| obj.get(key).and_then(Value::as_u64).unwrap_or(0);
        let cost = match obj.get("cost") {
            Some(Value::Object(c)) => c.get("total").and_then(Value::as_f64).unwrap_or(0.0),
            Some(c) => c.as_f64().unwrap_or(0.0),
            None => 0.0,
        };
        Some(Self {
            input: num("input"),
            output: num("output"),
            cache_read: num("cacheRead"),
            cache_write: num("cacheWrite"),
            cache_read_missing: obj.get("cacheReadMissing").and_then(Value::as_bool).unwrap_or(false),
            cost,
            total: num("totalTokens"),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalOutcome {
    Approved,
    Denied,
    Stopped,
    Cancelled,
}

/// The user's decision for a tool approval prompt, attached to the tool task that it gates.
#[derive(Clone, Debug)]
pub struct ToolApproval {
    pub tool_name: String,
    pub title: String,
    pub reason: Option<String>,
    pub command: Option<String>,
    pub other: String,
    pub options: Vec<String>,
    pub selected: Vec<String>,
    pub result: String,
    pub outcome: ApprovalOutcome,
}

#[derive(Clone, Debug)]
pub struct InteractionOption {
    pub label: String,
    pub selected: bool,
}

#[derive(Clone, Debug)]
pub struct InteractionSection {
    pub question: String,
    pub options: Vec<InteractionOption>,
    pub answer: String,
}

/// Structured record of a non-approval prompt/choice shown in the transcript.
#[derive(Clone, Debug)]
pub struct InteractionRecord {
    pub title: String,
    pub status: String,
    pub body: String,
    pub sections: Vec<InteractionSection>,
    pub cancelled: bool,
    pub stopped: bool,
}

#[derive(Clone, Debug)]
pub struct ToolBlock {
    pub id: String,
    pub name: String,
    pub args_text: String,
    pub args_raw: String,
    pub status: ToolStatus,
    pub result_text: Option<String>,
    pub live_output: Option<String>,
    pub is_error: bool,
    pub open: bool,
    pub started_at: u64,
    pub ended_at: Option<u64>,
    /// User explicitly toggled the card, so `expand_tools` must not override it.
    pub toggled: bool,
    /// Tool approval prompt and decision, shown as part of this task's logs.
    pub approval: Option<Box<ToolApproval>>,
}

impl ToolBlock {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            args_text: String::new(),
            args_raw: String::new(),
            status: ToolStatus::Pending,
            result_text: None,
            live_output: None,
            is_error: false,
            open: false,
            started_at: 0,
            ended_at: None,
            toggled: false,
            approval: None,
        }
    }

    pub fn output(&self) -> String {
        if let Some(live) = &self.live_output {
            if !live.trim().is_empty() {
                return live.clone();
            }
        }
        self.result_text.clone().unwrap_or_default()
    }
}

#[derive(Clone, Debug)]
pub enum Block {
    Text(String),
    Thinking { text: String, open: bool, redacted: bool },
    Tool(ToolBlock),
    Image { data: String, mime: String },
}

#[derive(Clone, Debug)]
pub struct Message {
    pub id: String,
    pub role: Role,
    pub blocks: Vec<Block>,
    pub streaming: bool,
    pub ts: u64,
    pub usage: Option<Usage>,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub duration: Option<f64>,
    pub ttft: Option<f64>,
    pub error: Option<String>,
    pub pending: bool,
    pub system_kind: String,
    pub local_tools: bool,
    pub interaction: Option<Box<InteractionRecord>>,
}

impl Message {
    pub fn user(id: String, text: String, images: Vec<(String, String)>, ts: u64) -> Self {
        let mut blocks = Vec::new();
        if !text.is_empty() {
            blocks.push(Block::Text(text));
        }
        for (data, mime) in images {
            blocks.push(Block::Image { data, mime });
        }
        Self {
            id,
            role: Role::User,
            blocks,
            streaming: false,
            ts,
            usage: None,
            model: None,
            provider: None,
            duration: None,
            ttft: None,
            error: None,
            pending: false,
            system_kind: String::new(),
            local_tools: false,
            interaction: None,
        }
    }

    pub fn assistant(id: String, ts: u64) -> Self {
        Self {
            id,
            role: Role::Assistant,
            blocks: Vec::new(),
            streaming: true,
            ts,
            usage: None,
            model: None,
            provider: None,
            duration: None,
            ttft: None,
            error: None,
            pending: false,
            system_kind: String::new(),
            local_tools: false,
            interaction: None,
        }
    }

    pub fn system(text: String, kind: &str, ts: u64) -> Self {
        Self {
            id: format!("sys-{ts}"),
            role: Role::System,
            blocks: vec![Block::Text(text)],
            streaming: false,
            ts,
            usage: None,
            model: None,
            provider: None,
            duration: None,
            ttft: None,
            error: None,
            pending: false,
            system_kind: kind.to_string(),
            local_tools: false,
            interaction: None,
        }
    }

    pub fn interaction(record: InteractionRecord, fallback_text: String, ts: u64) -> Self {
        let mut msg = Self::system(fallback_text, "interaction", ts);
        msg.interaction = Some(Box::new(record));
        msg
    }

    pub fn text(&self) -> String {
        self.blocks
            .iter()
            .filter_map(|b| match b {
                Block::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Clone, Debug, Default)]
pub struct Notice {
    pub text: String,
    pub level: String,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn pretty_json(v: &Value, max_chars: usize) -> String {
    let s = serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string());
    if s.chars().count() > max_chars {
        let mut short: String = s.chars().take(max_chars).collect();
        short.push_str("\n…");
        short
    } else {
        s
    }
}

pub fn content_text(c: &Value) -> String {
    if let Some(s) = c.as_str() {
        return s.to_string();
    }
    if let Some(o) = c.as_object() {
        if let Some(t) = o.get("text").and_then(Value::as_str) {
            return t.to_string();
        }
        if let Some(t) = o.get("content").and_then(Value::as_str) {
            return t.to_string();
        }
    }
    String::new()
}

pub fn text_from_content(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr
            .iter()
            .filter(|c| c.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|c| c.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Null => String::new(),
        other => other.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
    }
}

pub fn user_text(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr
            .iter()
            .filter(|c| c.get("type").and_then(Value::as_str) == Some("text"))
            .map(|c| c.get("text").and_then(Value::as_str).unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

pub fn user_images(content: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(arr) = content.as_array() else { return out };
    for c in arr {
        if c.get("type").and_then(Value::as_str) != Some("image") {
            continue;
        }
        let data = c
            .get("data")
            .and_then(Value::as_str)
            .or_else(|| c.get("source").and_then(|s| s.get("data")).and_then(Value::as_str));
        let mime = c
            .get("mimeType")
            .and_then(Value::as_str)
            .or_else(|| c.get("source").and_then(|s| s.get("media_type")).and_then(Value::as_str))
            .unwrap_or("image/png");
        if let Some(data) = data {
            out.push((data.to_string(), mime.to_string()));
        }
    }
    out
}

pub fn result_to_text(result: &Value) -> String {
    match result {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr
            .iter()
            .map(content_text)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Object(o) => {
            if let Some(arr) = o.get("content").and_then(Value::as_array) {
                let txt = arr
                    .iter()
                    .map(content_text)
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n");
                if !txt.is_empty() {
                    return txt;
                }
            }
            if let Some(t) = o.get("text").and_then(Value::as_str) {
                return t.to_string();
            }
            if let Some(t) = o.get("output").and_then(Value::as_str) {
                return t.to_string();
            }
            pretty_json(result, 18000)
        }
        other => other.to_string(),
    }
}

pub fn normalize_tool_call(c: &Value, history: bool, old: Option<&ToolBlock>) -> ToolBlock {
    let id = c
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| old.map(|o| o.id.clone()))
        .unwrap_or_else(|| format!("tool-{}", now_ms()));
    let name = c
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| old.map(|o| o.name.clone()))
        .unwrap_or_else(|| "tool".into());
    let args = c
        .get("arguments")
        .or_else(|| c.get("args"))
        .cloned();
    let args_text = match args {
        Some(v) => pretty_json(&v, 12000),
        None => old.map(|o| o.args_text.clone()).unwrap_or_default(),
    };
    let mut block = ToolBlock::new(id, name);
    block.args_text = args_text;
    block.args_raw = old.map(|o| o.args_raw.clone()).unwrap_or_default();
    if let Some(o) = old {
        block.status = o.status;
        block.result_text = o.result_text.clone();
        block.is_error = o.is_error;
        block.open = o.open;
        block.started_at = o.started_at;
        block.ended_at = o.ended_at;
    } else {
        block.status = if history { ToolStatus::Done } else { ToolStatus::Pending };
    }
    block
}

pub fn normalize_blocks(content: &Value, history: bool, old_blocks: &[Block]) -> Vec<Block> {
    let list: Vec<Value> = match content {
        Value::Array(arr) => arr.clone(),
        Value::String(s) => vec![json!({"type": "text", "text": s})],
        _ => Vec::new(),
    };
    let find_old = |id: &str| -> Option<&ToolBlock> {
        old_blocks.iter().find_map(|b| match b {
            Block::Tool(t) if t.id == id => Some(t),
            _ => None,
        })
    };
    let mut out = Vec::new();
    for c in list {
        if let Some(s) = c.as_str() {
            out.push(Block::Text(s.to_string()));
            continue;
        }
        let kind = c.get("type").and_then(Value::as_str).unwrap_or("");
        match kind {
            "text" => out.push(Block::Text(c.get("text").and_then(Value::as_str).unwrap_or("").to_string())),
            "thinking" => out.push(Block::Thinking {
                text: c
                    .get("thinking")
                    .and_then(Value::as_str)
                    .or_else(|| c.get("text").and_then(Value::as_str))
                    .unwrap_or("")
                    .to_string(),
                open: false,
                redacted: false,
            }),
            "redactedThinking" => out.push(Block::Thinking {
                text: "[redacted reasoning]".into(),
                open: false,
                redacted: true,
            }),
            "toolCall" | "tool_call" => {
                let id_hint = c.get("id").and_then(Value::as_str).unwrap_or("");
                let old = find_old(id_hint);
                out.push(Block::Tool(normalize_tool_call(&c, history, old)));
            }
            "image" => {
                let data = c
                    .get("data")
                    .and_then(Value::as_str)
                    .or_else(|| c.get("source").and_then(|s| s.get("data")).and_then(Value::as_str))
                    .unwrap_or("");
                let mime = c
                    .get("mimeType")
                    .and_then(Value::as_str)
                    .or_else(|| c.get("source").and_then(|s| s.get("media_type")).and_then(Value::as_str))
                    .unwrap_or("image/png");
                if !data.is_empty() {
                    out.push(Block::Image { data: data.to_string(), mime: mime.to_string() });
                }
            }
            _ => {
                if c.get("redacted").and_then(Value::as_bool) == Some(true) {
                    out.push(Block::Thinking {
                        text: "[redacted reasoning]".into(),
                        open: false,
                        redacted: true,
                    });
                }
            }
        }
    }
    out
}

fn apply_assistant_meta(msg: &mut Message, raw: &Value) {
    if let Some(m) = raw.get("model").and_then(Value::as_str) {
        msg.model = Some(m.to_string());
    }
    if let Some(p) = raw.get("provider").and_then(Value::as_str) {
        msg.provider = Some(p.to_string());
    }
    if let Some(u) = raw.get("usage").and_then(Usage::from_value) {
        msg.usage = Some(u);
    }
    if let Some(t) = raw.get("timestamp").and_then(Value::as_u64) {
        msg.ts = t;
    }
    if let Some(d) = raw.get("duration").and_then(Value::as_f64) {
        msg.duration = Some(d);
    }
    if let Some(t) = raw.get("ttft").and_then(Value::as_f64) {
        msg.ttft = Some(t);
    }
    if let Some(e) = raw.get("errorMessage").and_then(Value::as_str) {
        msg.error = Some(e.to_string());
    } else if let Some(e) = raw.get("error").and_then(Value::as_str) {
        msg.error = Some(e.to_string());
    } else if raw.get("stopReason").and_then(Value::as_str) == Some("error") {
        msg.error = Some("The model stream ended with an error.".into());
    }
}

fn normalize_assistant(raw: &Value, id: String, history: bool) -> Message {
    let mut msg = Message::assistant(id, now_ms());
    msg.streaming = false;
    apply_assistant_meta(&mut msg, raw);
    msg.blocks = normalize_blocks(raw.get("content").unwrap_or(&Value::Null), history, &[]);
    msg
}

pub fn attach_tool_result_list(list: &mut [Message], message: &Value) {
    let Some(id) = message.get("toolCallId").and_then(Value::as_str) else { return };
    let content = text_from_content(message.get("content").unwrap_or(&Value::Null));
    let is_error = message.get("isError").and_then(Value::as_bool).unwrap_or(false);
    for m in list.iter_mut().rev() {
        if m.role != Role::Assistant {
            continue;
        }
        for b in &mut m.blocks {
            if let Block::Tool(t) = b {
                if t.id == id {
                    t.result_text = Some(content);
                    t.is_error = is_error;
                    t.status = if is_error { ToolStatus::Error } else { ToolStatus::Done };
                    t.live_output = None;
                    return;
                }
            }
        }
    }
}

pub fn build_history(raw_messages: &[Value]) -> Vec<Message> {
    let mut out: Vec<Message> = Vec::new();
    for (idx, raw) in raw_messages.iter().enumerate() {
        let role = raw.get("role").and_then(Value::as_str).unwrap_or("");
        let ts = raw.get("timestamp").and_then(Value::as_u64).unwrap_or_else(now_ms);
        match role {
            "user" => {
                let content = raw.get("content").unwrap_or(&Value::Null);
                let text = user_text(content);
                let images = user_images(content);
                out.push(Message::user(format!("h{idx}-{ts}"), text, images, ts));
            }
            "assistant" => {
                out.push(normalize_assistant(raw, format!("h{idx}-{ts}"), true));
            }
            "toolResult" => {
                attach_tool_result_list(&mut out, raw);
            }
            "bashExecution" => {
                let cmd = raw.get("command").and_then(Value::as_str).unwrap_or("");
                let output = raw.get("output").and_then(Value::as_str).unwrap_or("");
                let text = if output.is_empty() {
                    format!("$ {cmd}")
                } else {
                    format!("$ {cmd}\n{output}")
                };
                out.push(Message::system(text, "command", ts));
            }
            "system" | "developer" => {
                let text = text_from_content(raw.get("content").unwrap_or(&Value::Null));
                if !text.is_empty() {
                    out.push(Message::system(text, "info", ts));
                }
            }
            "pythonExecution" => {
                let code = raw.get("code").and_then(Value::as_str).unwrap_or("");
                let output = raw.get("output").and_then(Value::as_str).unwrap_or("");
                let text = if output.is_empty() {
                    format!("$ python\n{code}")
                } else {
                    format!("$ python\n{code}\n{output}")
                };
                out.push(Message::system(text, "command", ts));
            }
            "custom" | "customMessage" | "hookMessage" => {
                if raw.get("display").and_then(Value::as_bool) != Some(false) {
                    let text = text_from_content(raw.get("content").unwrap_or(&Value::Null));
                    if !text.is_empty() {
                        out.push(Message::system(text, "info", ts));
                    }
                }
            }
            "compactionSummary" => {
                let summary = raw
                    .get("summary")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("Context compacted.");
                out.push(Message::system(format!("Context compacted: {summary}"), "info", ts));
            }
            "branchSummary" => {
                let summary = raw.get("summary").and_then(Value::as_str).unwrap_or("");
                if !summary.trim().is_empty() {
                    out.push(Message::system(format!("Branch summary: {summary}"), "info", ts));
                }
            }
            "fileMention" => {
                if let Some(files) = raw.get("files").and_then(Value::as_array) {
                    let paths: Vec<&str> = files
                        .iter()
                        .filter_map(|f| f.get("path").and_then(Value::as_str))
                        .collect();
                    if !paths.is_empty() {
                        out.push(Message::system(format!("Files: {}", paths.join(", ")), "info", ts));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// `get_state` returns `GoalModeState { enabled, mode, goal }` while events carry the inner
/// `Goal`. Normalize both to the inner object so the session UI reads one shape.
pub fn normalize_goal(value: &Value) -> Option<Value> {
    if value.is_null() {
        return None;
    }
    if let Some(inner) = value.get("goal").filter(|g| g.is_object()) {
        return Some(inner.clone());
    }
    Some(value.clone())
}

pub fn goal_objective(goal: &Value) -> String {
    match goal {
        Value::String(s) => s.clone(),
        Value::Object(o) => {
            if let Some(inner) = o.get("goal") {
                let nested = goal_objective(inner);
                if !nested.is_empty() {
                    return nested;
                }
            }
            ["objective", "description", "goal", "text", "title"]
                .iter()
                .find_map(|k| o.get(*k).and_then(Value::as_str))
                .unwrap_or("")
                .to_string()
        }
        _ => String::new(),
    }
}

fn queue_texts(v: Option<&Value>) -> Vec<String> {
    let Some(arr) = v.and_then(Value::as_array) else { return Vec::new() };
    arr.iter()
        .map(|item| match item {
            Value::String(s) => s.clone(),
            Value::Object(o) => o
                .get("message")
                .or_else(|| o.get("text"))
                .or_else(|| o.get("content"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            _ => item.to_string(),
        })
        .filter(|s| !s.is_empty())
        .collect()
}

pub struct ChatState {
    pub messages: Vec<Message>,
    pub streaming: bool,
    pub initialized: bool,
    pub ready: bool,
    pub closed: bool,
    pub commands: Vec<Value>,
    /// Texts omp treats as "continue the last turn" when submitted alone; clients send `resume`.
    pub continue_shortcuts: Vec<String>,
    pub model: Option<ModelRef>,
    pub thinking_level: String,
    pub configured_thinking: String,
    pub thinking_levels: Vec<String>,
    pub fast_enabled: bool,
    pub fast_active: bool,
    pub fast_supported: Option<bool>,
    pub slow_mode_enabled: bool,
    pub slow_mode_supported: bool,
    pub slow_mode_scope: String,
    pub auto_compaction: bool,
    pub auto_retry: bool,
    pub cache_warming: String,
    pub steering_mode: String,
    pub follow_up_mode: String,
    pub interrupt_mode: String,
    pub dictation_available: bool,
    pub computer_active: bool,
    pub extended_context: bool,
    pub bash_running: bool,
    pub bash_command: String,
    pub bash_started_at: Option<std::time::Instant>,
    /// omp reported background work (jobs, child agents, async deliveries) that can wake
    /// the session after the visible turn yielded.
    pub has_pending_async_work: bool,
    pub pending_async_started_at: Option<std::time::Instant>,
    pub plan_mode: bool,
    pub goal: Option<Value>,
    pub queued_steering: Vec<String>,
    pub queued_follow: Vec<String>,
    /// Leading steering entries omp has already taken; they must not be removed or promoted.
    pub live_steered: usize,
    pub todo_phases: Vec<Value>,
    /// Live context-window occupancy, last seen from `get_state` / `get_session_stats`.
    pub context_tokens: u64,
    pub context_window: u64,
    pub context_percent: Option<f32>,
    /// Latest `get_session_stats` payload (tokens, cost, tool calls, …).
    pub session_stats: Option<Value>,
    pub session_name: Option<String>,
    pub session_file: Option<String>,
    pub is_compacting: bool,
    pub notices: Vec<Notice>,
    pub refresh_state: bool,
    pub ui_requests: Vec<Value>,
    /// Approvals resolved before their matching tool block was created.
    pub pending_tool_approvals: Vec<ToolApproval>,
    pub state_loaded: bool,
    pub commands_loaded: bool,
    pub history_loaded: bool,
    pub ui_status: String,
    pub editor_text: Option<String>,
    pub turn_started_at: Option<std::time::Instant>,
    pub stream_started_at: Option<u64>,
    pub push_counter: u64,
    pub btw_done: Vec<String>,
}

impl Default for ChatState {
    fn default() -> Self {
        Self {
            messages: Vec::new(),
            streaming: false,
            initialized: false,
            ready: false,
            closed: false,
            commands: Vec::new(),
            continue_shortcuts: vec![".".into(), "c".into()],
            model: None,
            thinking_level: "inherit".into(),
            configured_thinking: "inherit".into(),
            thinking_levels: Vec::new(),
            fast_enabled: false,
            fast_active: false,
            fast_supported: None,
            slow_mode_enabled: false,
            slow_mode_supported: false,
            slow_mode_scope: String::new(),
            auto_compaction: true,
            auto_retry: true,
            cache_warming: "off".into(),
            steering_mode: "all".into(),
            follow_up_mode: "all".into(),
            interrupt_mode: "immediate".into(),
            dictation_available: false,
            computer_active: false,
            extended_context: false,
            bash_running: false,
            bash_command: String::new(),
            bash_started_at: None,
            has_pending_async_work: false,
            pending_async_started_at: None,
            plan_mode: false,
            goal: None,
            queued_steering: Vec::new(),
            queued_follow: Vec::new(),
            live_steered: 0,
            todo_phases: Vec::new(),
            context_tokens: 0,
            context_window: 0,
            context_percent: None,
            session_stats: None,
            session_name: None,
            session_file: None,
            is_compacting: false,
            notices: Vec::new(),
            refresh_state: false,
            ui_requests: Vec::new(),
            pending_tool_approvals: Vec::new(),
            state_loaded: false,
            commands_loaded: false,
            history_loaded: false,
            ui_status: String::new(),
            editor_text: None,
            turn_started_at: None,
            stream_started_at: None,
            push_counter: 0,
            btw_done: Vec::new(),
        }
    }
}

impl ChatState {
    pub fn reset(&mut self) {
        *self = ChatState::default();
    }

    fn apply_context_usage(&mut self, usage: &Value) {
        if !usage.is_object() {
            return;
        }
        if let Some(tokens) = usage.get("tokens").and_then(Value::as_u64) {
            self.context_tokens = tokens;
        }
        if let Some(window) = usage.get("contextWindow").and_then(Value::as_u64).filter(|w| *w > 0) {
            self.context_window = window;
        }
        self.context_percent = usage.get("percent").and_then(Value::as_f64).map(|p| p as f32);
    }

    pub fn apply_session_stats(&mut self, data: &Value) {
        self.session_stats = Some(data.clone());
        if let Some(usage) = data.get("contextUsage") {
            self.apply_context_usage(usage);
        }
    }

    /// Current context occupancy as a 0..1+ fraction, falling back to tokens/window and the
    /// selected model's advertised window.
    pub fn context_ratio(&self) -> Option<f32> {
        if let Some(p) = self.context_percent {
            return Some((p / 100.0).clamp(0.0, 1.5));
        }
        let window = self
            .context_window
            .max(self.model.as_ref().and_then(|m| m.context_window).unwrap_or(0));
        if window > 0 {
            Some(self.context_tokens as f32 / window as f32)
        } else {
            None
        }
    }

    pub fn resolved_context_window(&self) -> u64 {
        self.context_window
            .max(self.model.as_ref().and_then(|m| m.context_window).unwrap_or(0))
    }

    /// (prompt tokens in, completion tokens out) across the session from `get_session_stats`.
    pub fn session_tokens(&self) -> Option<(u64, u64)> {
        let t = self.session_stats.as_ref()?.get("tokens")?;
        let input = t.get("input").and_then(Value::as_u64).unwrap_or(0);
        let cache_read = t.get("cacheRead").and_then(Value::as_u64).unwrap_or(0);
        let cache_write = t.get("cacheWrite").and_then(Value::as_u64).unwrap_or(0);
        let output = t.get("output").and_then(Value::as_u64).unwrap_or(0);
        Some((input + cache_read + cache_write, output))
    }

    pub fn session_cost(&self) -> Option<f64> {
        self.session_stats.as_ref()?.get("cost").and_then(Value::as_f64)
    }

    /// Session-wide prompt-cache hit rate using omp's cache_hit formula.
    pub fn session_cache_rate(&self) -> Option<f32> {
        let t = self.session_stats.as_ref()?.get("tokens")?;
        if t.get("cacheReadMissing").and_then(Value::as_bool).unwrap_or(false) {
            return None;
        }
        let input = t.get("input").and_then(Value::as_u64).unwrap_or(0);
        let cache_read = t.get("cacheRead").and_then(Value::as_u64).unwrap_or(0);
        let cache_write = t.get("cacheWrite").and_then(Value::as_u64).unwrap_or(0);
        let denom = input + cache_read + cache_write;
        (denom > 0).then(|| (cache_read as f32 / denom as f32) * 100.0)
    }

    pub fn session_tool_calls(&self) -> Option<u64> {
        self.session_stats.as_ref()?.get("toolCalls").and_then(Value::as_u64)
    }

    /// Prompt-cache hit rate of the most recent assistant reply, using omp's cache_hit
    /// definition: cacheRead / (cacheRead + cacheWrite + uncached input).
    pub fn last_reply_cache_rate(&self) -> Option<f32> {
        for msg in self.messages.iter().rev() {
            if msg.role != Role::Assistant {
                continue;
            }
            let Some(u) = &msg.usage else { continue };
            if u.cache_read_missing {
                return None;
            }
            let denom = u.cache_read + u.cache_write + u.input;
            if denom > 0 {
                return Some((u.cache_read as f32 / denom as f32) * 100.0);
            }
        }
        None
    }

    pub fn apply_state(&mut self, data: &Value) {
        if let Some(m) = data.get("model").and_then(parse_model) {
            if let Some(window) = m.context_window {
                self.context_window = window;
            }
            self.model = Some(m);
        }
        if let Some(usage) = data.get("contextUsage") {
            self.apply_context_usage(usage);
        }
        if let Some(v) = data.get("thinkingLevel").and_then(Value::as_str) {
            self.thinking_level = v.to_string();
        }
        if let Some(v) = data.get("configuredThinkingLevel").and_then(Value::as_str) {
            self.configured_thinking = v.to_string();
        }
        if let Some(arr) = data.get("thinkingLevels").and_then(Value::as_array) {
            self.thinking_levels = arr
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect();
        }
        if let Some(arr) = data.get("continueShortcuts").and_then(Value::as_array) {
            let shortcuts: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
            if !shortcuts.is_empty() {
                self.continue_shortcuts = shortcuts;
            }
        }
        if let Some(v) = data.get("fastModeEnabled").and_then(Value::as_bool) {
            self.fast_enabled = v;
        }
        if let Some(v) = data.get("fastModeActive").and_then(Value::as_bool) {
            self.fast_active = v;
        }
        if let Some(v) = data.get("fastModeSupported").and_then(Value::as_bool) {
            self.fast_supported = Some(v);
        }
        if let Some(v) = data.get("planModeEnabled").and_then(Value::as_bool) {
            self.plan_mode = v;
        }
        if let Some(v) = data.get("slowModeEnabled").and_then(Value::as_bool) {
            self.slow_mode_enabled = v;
        }
        if let Some(v) = data.get("slowModeSupported").and_then(Value::as_bool) {
            self.slow_mode_supported = v;
        }
        if let Some(v) = data.get("slowModeScope").and_then(Value::as_str) {
            self.slow_mode_scope = v.to_string();
        }
        if let Some(v) = data.get("autoCompactionEnabled").and_then(Value::as_bool) {
            self.auto_compaction = v;
        }
        if let Some(v) = data.get("autoRetryEnabled").and_then(Value::as_bool) {
            self.auto_retry = v;
        }
        if let Some(v) = data.get("cacheWarmingMode").and_then(Value::as_str) {
            self.cache_warming = v.to_string();
        }
        if let Some(v) = data.get("steeringMode").and_then(Value::as_str) {
            self.steering_mode = v.to_string();
        }
        if let Some(v) = data.get("followUpMode").and_then(Value::as_str) {
            self.follow_up_mode = v.to_string();
        }
        if let Some(v) = data.get("interruptMode").and_then(Value::as_str) {
            self.interrupt_mode = v.to_string();
        }
        if let Some(v) = data.get("dictationAvailable").and_then(Value::as_bool) {
            self.dictation_available = v;
        }
        if let Some(v) = data.get("computerActive").and_then(Value::as_bool) {
            self.computer_active = v;
        }
        if let Some(v) = data.get("extendedContextEnabled").and_then(Value::as_bool) {
            self.extended_context = v;
        }
        if let Some(goal) = data.get("goal") {
            self.goal = normalize_goal(goal);
        }
        if let Some(q) = data.get("queuedMessages") {
            self.queued_steering = queue_texts(q.get("steering"));
            self.queued_follow = queue_texts(q.get("followUp"));
            self.live_steered = q.get("liveSteered").and_then(Value::as_u64).unwrap_or(0) as usize;
        }
        if let Some(v) = data.get("isCompacting").and_then(Value::as_bool) {
            self.is_compacting = v;
        }
        if let Some(arr) = data.get("todoPhases").and_then(Value::as_array) {
            self.todo_phases = arr.clone();
        }
        if let Some(name) = data
            .get("sessionName")
            .or_else(|| data.get("sessionTitle"))
            .or_else(|| data.get("title"))
            .and_then(Value::as_str)
        {
            if !name.trim().is_empty() {
                self.session_name = Some(name.trim().to_string());
            }
        }
        if let Some(f) = data.get("sessionFile").and_then(Value::as_str) {
            self.session_file = Some(f.to_string());
        }
        if let Some(s) = data.get("isStreaming").and_then(Value::as_bool) {
            self.streaming = s;
        }
        if let Some(pending) = data.get("hasPendingAsyncWork").and_then(Value::as_bool) {
            self.set_pending_async_work(pending);
        }
        if data.get("isSettled").and_then(Value::as_bool) == Some(true) {
            self.set_pending_async_work(false);
        }
        self.state_loaded = true;
    }

    pub fn maybe_initialized(&mut self) {
        self.initialized = self.state_loaded && self.commands_loaded && self.history_loaded;
    }

    fn begin_stream(&mut self) {
        self.streaming = true;
        if self.turn_started_at.is_none() {
            self.turn_started_at = Some(std::time::Instant::now());
        }
        if self.stream_started_at.is_none() {
            self.stream_started_at = Some(now_ms());
        }
    }

    fn end_stream(&mut self) {
        self.streaming = false;
        self.turn_started_at = None;
        self.stream_started_at = None;
    }

    pub fn begin_bash(&mut self, command: &str) {
        self.bash_running = true;
        self.bash_command = command.to_string();
        self.bash_started_at = Some(std::time::Instant::now());
    }

    pub fn finish_bash(&mut self) {
        self.bash_running = false;
        self.bash_command.clear();
        self.bash_started_at = None;
    }

    fn set_pending_async_work(&mut self, active: bool) {
        self.has_pending_async_work = active;
        if active {
            if self.pending_async_started_at.is_none() {
                self.pending_async_started_at = Some(std::time::Instant::now());
            }
        } else {
            self.pending_async_started_at = None;
        }
    }

    /// Latest tool block still executing; drives the composer activity strip.
    pub fn running_tool(&self) -> Option<&ToolBlock> {
        self.messages
            .iter()
            .rev()
            .flat_map(|m| m.blocks.iter().rev())
            .find_map(|b| match b {
                Block::Tool(t) if t.status == ToolStatus::Running => Some(t),
                _ => None,
            })
    }

    /// Latest tool call emitted by the model but not yet started.
    pub fn pending_tool(&self) -> Option<&ToolBlock> {
        self.messages
            .iter()
            .rev()
            .flat_map(|m| m.blocks.iter().rev())
            .find_map(|b| match b {
                Block::Tool(t) if t.status == ToolStatus::Pending => Some(t),
                _ => None,
            })
    }

    pub fn system(&mut self, text: &str, kind: &str) {
        let clean = text.trim();
        if clean.is_empty() {
            return;
        }
        if let Some(last) = self.messages.last() {
            if last.role == Role::System && last.text().trim() == clean {
                return;
            }
        }
        self.push_counter += 1;
        let ts = now_ms() + self.push_counter;
        self.messages.push(Message::system(clean.to_string(), kind, ts));
    }

    pub fn interaction(&mut self, record: InteractionRecord, fallback_text: &str) {
        let clean = fallback_text.trim();
        if clean.is_empty() && record.sections.is_empty() && record.body.trim().is_empty() {
            return;
        }
        self.push_counter += 1;
        let ts = now_ms() + self.push_counter;
        self.messages.push(Message::interaction(record, clean.to_string(), ts));
    }

    pub fn notice(&mut self, text: &str, level: &str, ttl_ms: u64) {
        let clean = text.trim();
        if clean.is_empty() {
            return;
        }
        let _ = ttl_ms;
        self.notices.push(Notice { text: clean.to_string(), level: level.to_string() });
    }

    pub fn find_message(&self, id: &str) -> Option<usize> {
        self.messages.iter().position(|m| m.id == id)
    }

    pub fn ensure_assistant(&mut self, id: &str) -> usize {
        if let Some(idx) = self.find_message(id) {
            if self.messages[idx].role == Role::Assistant {
                self.messages[idx].streaming = true;
                return idx;
            }
        }
        self.messages.push(Message::assistant(id.to_string(), now_ms()));
        self.messages.len() - 1
    }

    fn ensure_text_block(&mut self, msg_idx: usize, idx: usize) -> &mut String {
        let msg = &mut self.messages[msg_idx];
        while msg.blocks.len() <= idx {
            msg.blocks.push(Block::Text(String::new()));
        }
        if !matches!(msg.blocks[idx], Block::Text(_)) {
            msg.blocks[idx] = Block::Text(String::new());
        }
        match &mut msg.blocks[idx] {
            Block::Text(t) => t,
            _ => unreachable!(),
        }
    }

    pub fn find_tool_block_mut(&mut self, id: &str) -> Option<(usize, usize)> {
        if id.is_empty() {
            return None;
        }
        for (mi, m) in self.messages.iter().enumerate().rev() {
            if m.role != Role::Assistant {
                continue;
            }
            for (bi, b) in m.blocks.iter().enumerate() {
                if let Block::Tool(t) = b {
                    if t.id == id {
                        return Some((mi, bi));
                    }
                }
            }
        }
        None
    }

    fn tool_block_for(&mut self, id: &str, name: &str, args: Option<&Value>) -> (usize, usize) {
        if let Some(pos) = self.find_tool_block_mut(id) {
            if let Some(args) = args {
                if let Block::Tool(t) = &mut self.messages[pos.0].blocks[pos.1] {
                    if t.args_text.is_empty() {
                        t.args_text = pretty_json(args, 12000);
                    }
                }
            }
            let block_name = match &self.messages[pos.0].blocks[pos.1] {
                Block::Tool(t) => t.name.clone(),
                _ => String::new(),
            };
            self.attach_pending_approval_at(pos.0, pos.1, &block_name);
            return pos;
        }
        let msg_id = format!("local-tools-{}", if id.is_empty() { "x" } else { id });
        let msg_idx = self.ensure_assistant(&msg_id);
        self.messages[msg_idx].local_tools = true;
        self.messages[msg_idx].streaming = self.streaming;
        let mut block = ToolBlock::new(
            if id.is_empty() { format!("tool-{}", self.messages[msg_idx].blocks.len()) } else { id.to_string() },
            if name.is_empty() { "tool".into() } else { name.to_string() },
        );
        if let Some(args) = args {
            block.args_text = pretty_json(args, 12000);
        }
        if let Some(approval) = self.take_pending_approval(&block.name) {
            block.approval = Some(Box::new(approval));
        }
        self.messages[msg_idx].blocks.push(Block::Tool(block));
        (msg_idx, self.messages[msg_idx].blocks.len() - 1)
    }

    /// Attach an approval decision to the tool task it belongs to. If streaming has not created
    /// the tool block yet, keep it queued for `tool_block_for` / `tool_execution_start`.
    pub fn attach_approval(&mut self, approval: ToolApproval) {
        let name = approval.tool_name.clone();
        let mut fallback = None;
        for mi in (0..self.messages.len()).rev() {
            if self.messages[mi].role != Role::Assistant {
                continue;
            }
            for bi in (0..self.messages[mi].blocks.len()).rev() {
                let Block::Tool(t) = &self.messages[mi].blocks[bi] else { continue };
                if t.approval.is_some() {
                    continue;
                }
                let name_matches = name.is_empty() || t.name.eq_ignore_ascii_case(&name);
                if name_matches && matches!(t.status, ToolStatus::Pending | ToolStatus::Running) {
                    if let Block::Tool(t) = &mut self.messages[mi].blocks[bi] {
                        t.approval = Some(Box::new(approval));
                    }
                    return;
                }
                if name_matches && fallback.is_none() {
                    fallback = Some((mi, bi));
                }
            }
        }
        if let Some((mi, bi)) = fallback {
            if let Block::Tool(t) = &mut self.messages[mi].blocks[bi] {
                t.approval = Some(Box::new(approval));
            }
            return;
        }
        self.pending_tool_approvals.push(approval);
    }

    fn take_pending_approval(&mut self, name: &str) -> Option<ToolApproval> {
        let pos = self.pending_tool_approvals.iter().position(|a| {
            a.tool_name.is_empty() || name.is_empty() || a.tool_name.eq_ignore_ascii_case(name)
        })?;
        Some(self.pending_tool_approvals.remove(pos))
    }

    fn attach_pending_approval_at(&mut self, mi: usize, bi: usize, name: &str) {
        let already = matches!(
            self.messages.get(mi).and_then(|m| m.blocks.get(bi)),
            Some(Block::Tool(t)) if t.approval.is_some()
        );
        if already {
            return;
        }
        let Some(approval) = self.take_pending_approval(name) else { return };
        if let Some(Block::Tool(t)) = self.messages.get_mut(mi).and_then(|m| m.blocks.get_mut(bi)) {
            t.approval = Some(Box::new(approval));
        }
    }

    fn on_message_start(&mut self, frame: &Value) {
        let message = frame.get("message").cloned().unwrap_or(Value::Null);
        let role = message.get("role").and_then(Value::as_str).unwrap_or("");
        let id = frame
            .get("messageId")
            .and_then(Value::as_str)
            .or_else(|| message.get("id").and_then(Value::as_str))
            .map(str::to_string)
            .unwrap_or_else(|| format!("msg-{}", now_ms()));
        match role {
            "user" => {
                self.adopt_local_user(&id, &message)
            }
            "assistant" => {
                let idx = self.ensure_assistant(&id);
                let ts = message.get("timestamp").and_then(Value::as_u64).unwrap_or_else(now_ms);
                let model = message.get("model").and_then(Value::as_str).map(str::to_string);
                let provider = message.get("provider").and_then(Value::as_str).map(str::to_string);
                let msg = &mut self.messages[idx];
                msg.ts = ts;
                if let Some(m) = model {
                    msg.model = Some(m);
                }
                if let Some(p) = provider {
                    msg.provider = Some(p);
                }
                self.begin_stream();
            }
            "toolResult" => attach_tool_result_list(&mut self.messages, &message),
            _ => {}
        }
    }

    fn adopt_local_user(&mut self, id: &str, message: &Value) {
        if self.find_message(id).is_some() {
            return;
        }
        if let Some(idx) = self.messages.iter().position(|m| m.role == Role::User && m.pending) {
            self.messages[idx].id = id.to_string();
            self.messages[idx].pending = false;
            if let Some(ts) = message.get("timestamp").and_then(Value::as_u64) {
                self.messages[idx].ts = ts;
            }
            return;
        }
        let content = message.get("content").unwrap_or(&Value::Null);
        let text = user_text(content);
        let images = user_images(content);
        let ts = message.get("timestamp").and_then(Value::as_u64).unwrap_or_else(now_ms);
        self.messages.push(Message::user(id.to_string(), text, images, ts));
    }

    fn on_message_update(&mut self, frame: &Value) {
        let message = frame.get("message").cloned().unwrap_or(Value::Null);
        let id = frame
            .get("messageId")
            .and_then(Value::as_str)
            .or_else(|| message.get("id").and_then(Value::as_str))
            .map(str::to_string)
            .unwrap_or_else(|| "msg-stream".into());
        let idx = self.ensure_assistant(&id);
        let ev = frame.get("assistantMessageEvent").cloned().unwrap_or(Value::Null);
        let kind = ev.get("type").and_then(Value::as_str).unwrap_or("");
        let content_idx = ev.get("contentIndex").and_then(Value::as_u64).unwrap_or(0) as usize;
        let partial = ev.get("partial").cloned().unwrap_or_else(|| message.clone());
        let partial_block = partial
            .get("content")
            .and_then(Value::as_array)
            .and_then(|a| a.get(content_idx))
            .cloned()
            .unwrap_or(Value::Null);
        if let Some(m) = partial.get("model").and_then(Value::as_str) {
            if self.messages[idx].model.is_none() {
                self.messages[idx].model = Some(m.to_string());
            }
        }
        if let Some(p) = partial.get("provider").and_then(Value::as_str) {
            if self.messages[idx].provider.is_none() {
                self.messages[idx].provider = Some(p.to_string());
            }
        }
        self.messages[idx].streaming = true;
        self.begin_stream();

        match kind {
            "text_start" => {
                let _ = self.ensure_text_block(idx, content_idx);
            }
            "text_delta" => {
                let delta = ev.get("delta").and_then(Value::as_str).unwrap_or("").to_string();
                let target = self.ensure_text_block(idx, content_idx);
                target.push_str(&delta);
            }
            "text_end" => {
                let text = partial_block.get("text").and_then(Value::as_str).map(str::to_string);
                let target = self.ensure_text_block(idx, content_idx);
                if let Some(t) = text {
                    *target = t;
                }
            }
            "thinking_start" => {
                self.ensure_thinking_slot(idx, content_idx);
            }
            "thinking_delta" => {
                let delta = ev.get("delta").and_then(Value::as_str).unwrap_or("").to_string();
                let msg = &mut self.messages[idx];
                while msg.blocks.len() <= content_idx {
                    msg.blocks.push(Block::Text(String::new()));
                }
                if !matches!(msg.blocks[content_idx], Block::Thinking { .. }) {
                    msg.blocks[content_idx] = Block::Thinking { text: String::new(), open: false, redacted: false };
                }
                if let Block::Thinking { text, .. } = &mut msg.blocks[content_idx] {
                    text.push_str(&delta);
                }
            }
            "thinking_end" => {
                let val = partial_block
                    .get("thinking")
                    .and_then(Value::as_str)
                    .or_else(|| partial_block.get("text").and_then(Value::as_str))
                    .map(str::to_string);
                self.ensure_thinking_slot(idx, content_idx);
                if let Some(v) = val {
                    if let Block::Thinking { text, .. } = &mut self.messages[idx].blocks[content_idx] {
                        *text = v;
                    }
                }
            }
            "toolcall_start" => {
                let pos = self.ensure_tool_slot(idx, content_idx);
                let pid = partial_block.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                let pname = partial_block.get("name").and_then(Value::as_str).unwrap_or("").to_string();
                let pargs = partial_block.get("arguments").cloned();
                if let Block::Tool(t) = &mut self.messages[pos.0].blocks[pos.1] {
                    if !pid.is_empty() {
                        t.id = pid;
                    }
                    if !pname.is_empty() {
                        t.name = pname;
                    }
                    if let Some(a) = pargs {
                        t.args_text = pretty_json(&a, 12000);
                    }
                }
            }
            "toolcall_delta" => {
                let pos = self.ensure_tool_slot(idx, content_idx);
                let delta = ev.get("delta").and_then(Value::as_str).unwrap_or("").to_string();
                if let Block::Tool(t) = &mut self.messages[pos.0].blocks[pos.1] {
                    t.args_raw.push_str(&delta);
                    if !t.args_raw.is_empty() {
                        t.args_text = t.args_raw.clone();
                    }
                }
            }
            "toolcall_end" => {
                let pos = self.ensure_tool_slot(idx, content_idx);
                let pid = partial_block.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                let pname = partial_block.get("name").and_then(Value::as_str).unwrap_or("").to_string();
                let pargs = partial_block.get("arguments").cloned();
                if let Block::Tool(t) = &mut self.messages[pos.0].blocks[pos.1] {
                    if !pid.is_empty() {
                        t.id = pid;
                    }
                    if !pname.is_empty() {
                        t.name = pname;
                    }
                    if let Some(a) = pargs {
                        t.args_text = pretty_json(&a, 12000);
                    }
                }
            }
            _ => {}
        }
    }

    fn ensure_thinking_slot(&mut self, msg_idx: usize, idx: usize) {
        let msg = &mut self.messages[msg_idx];
        while msg.blocks.len() <= idx {
            msg.blocks.push(Block::Text(String::new()));
        }
        if !matches!(msg.blocks[idx], Block::Thinking { .. }) {
            msg.blocks[idx] = Block::Thinking { text: String::new(), open: false, redacted: false };
        }
    }

    fn ensure_tool_slot(&mut self, msg_idx: usize, idx: usize) -> (usize, usize) {
        {
            let msg = &mut self.messages[msg_idx];
            while msg.blocks.len() <= idx {
                msg.blocks.push(Block::Text(String::new()));
            }
            if !matches!(msg.blocks[idx], Block::Tool(_)) {
                msg.blocks[idx] = Block::Tool(ToolBlock::new(format!("tool-{idx}"), "tool".into()));
            }
        }
        (msg_idx, idx)
    }

    fn on_message_end(&mut self, frame: &Value) {
        let message = frame.get("message").cloned().unwrap_or(Value::Null);
        let role = message.get("role").and_then(Value::as_str).unwrap_or("");
        let id = frame
            .get("messageId")
            .and_then(Value::as_str)
            .or_else(|| message.get("id").and_then(Value::as_str))
            .map(str::to_string)
            .unwrap_or_else(|| format!("msg-{}", now_ms()));
        match role {
            "user" => self.adopt_local_user(&id, &message),
            "toolResult" => attach_tool_result_list(&mut self.messages, &message),
            "assistant" => {
                let idx = self.ensure_assistant(&id);
                let old = self.messages[idx].blocks.clone();
                let blocks = normalize_blocks(
                    message.get("content").unwrap_or(&Value::Null),
                    false,
                    &old,
                );
                let msg = &mut self.messages[idx];
                msg.blocks = blocks;
                msg.streaming = false;
                apply_assistant_meta(msg, &message);
            }
            _ => {}
        }
    }

    pub fn handle_frame(&mut self, frame: &Value) {
        let Some(kind) = frame.get("type").and_then(Value::as_str) else { return };
        match kind {
            "ready" => {
                self.ready = true;
            }
            "available_commands_update" => {
                if let Some(arr) = frame.get("commands").and_then(Value::as_array) {
                    self.commands = arr.clone();
                    self.commands_loaded = true;
                }
            }
            "notice" => {
                let msg = frame
                    .get("message")
                    .and_then(Value::as_str)
                    .or_else(|| frame.get("text").and_then(Value::as_str))
                    .unwrap_or("");
                let level = frame.get("level").and_then(Value::as_str).unwrap_or("info");
                self.notice(msg, if level == "warning" { "warning" } else if level == "error" { "error" } else { "info" }, 4200);
            }
            "config_update" | "config_warnings_changed" | "session_info_update" => {
                if let Some(n) = frame
                    .get("sessionName")
                    .or_else(|| frame.get("title"))
                    .and_then(Value::as_str)
                {
                    if !n.trim().is_empty() {
                        self.session_name = Some(n.to_string());
                    }
                }
                self.refresh_state = true;
            }
            "model_changed" => {
                if let Some(m) = frame.get("model").and_then(parse_model) {
                    self.model = Some(m);
                }
                self.refresh_state = true;
            }
            "thinking_level_changed" => {
                if let Some(v) = frame.get("thinkingLevel").and_then(Value::as_str) {
                    self.thinking_level = v.to_string();
                }
                if let Some(v) = frame
                    .get("configured")
                    .or_else(|| frame.get("configuredThinkingLevel"))
                    .and_then(Value::as_str)
                {
                    self.configured_thinking = v.to_string();
                }
                self.refresh_state = true;
            }
            "queue_update" => {
                self.queued_steering = queue_texts(frame.get("steering"));
                self.queued_follow = queue_texts(frame.get("followUp"));
                self.live_steered = frame.get("liveSteered").and_then(Value::as_u64).unwrap_or(0) as usize;
            }
            "goal_updated" => {
                if let Some(goal) = frame.get("goal") {
                    self.goal = normalize_goal(goal);
                } else if let Some(goal) = frame.get("state") {
                    self.goal = normalize_goal(goal);
                }
                self.refresh_state = true;
            }
            "todo_updated" => {
                if let Some(arr) = frame.get("phases").and_then(Value::as_array) {
                    self.todo_phases = arr.clone();
                }
            }
            "agent_start" => {
                self.streaming = true;
                self.turn_started_at = Some(std::time::Instant::now());
                self.stream_started_at = Some(now_ms());
            }
            "agent_end" => {
                let yielded = frame.get("yielded").and_then(Value::as_bool) == Some(true);
                let awaiting_async = frame.get("awaitingAsyncWork").and_then(Value::as_bool) == Some(true);
                let is_terminal = frame.get("isTerminal").and_then(Value::as_bool);
                let still_running = if yielded { false } else { is_terminal == Some(false) };
                if awaiting_async {
                    self.set_pending_async_work(true);
                } else if is_terminal == Some(true) || yielded {
                    self.set_pending_async_work(false);
                }
                if still_running {
                    self.streaming = true;
                } else {
                    self.end_stream();
                }
                if let Some(arr) = frame.get("messages").and_then(Value::as_array) {
                    for m in arr {
                        if m.get("role").and_then(Value::as_str) == Some("toolResult") {
                            attach_tool_result_list(&mut self.messages, m);
                        }
                    }
                }
                if !self.streaming {
                    for msg in &mut self.messages {
                        msg.streaming = false;
                    }
                }
                self.refresh_state = true;
            }
            "turn_start" => {
                if !self.streaming {
                    self.begin_stream();
                }
            }
            "turn_end" => {}
            "prompt_result" => {
                let status = frame.get("status").and_then(Value::as_str).unwrap_or("");
                if !status.is_empty() && status != "completed" && status != "cancelled" {
                    let err = frame
                        .get("error")
                        .and_then(|e| {
                            e.as_str()
                                .or_else(|| e.get("message").and_then(Value::as_str))
                        })
                        .or_else(|| frame.get("message").and_then(Value::as_str))
                        .unwrap_or("The prompt failed.");
                    self.notice(err, "error", 6000);
                    self.system(err, "error");
                }
                match frame.get("sessionSettled").and_then(Value::as_bool) {
                    Some(false) => self.set_pending_async_work(true),
                    Some(true) => {
                        self.end_stream();
                        self.set_pending_async_work(false);
                    }
                    None => self.end_stream(),
                }
                self.refresh_state = true;
            }
            "session_settled" => {
                self.end_stream();
                self.set_pending_async_work(false);
                self.refresh_state = true;
                for msg in &mut self.messages {
                    msg.streaming = false;
                }
            }
            "message_start" => self.on_message_start(frame),
            "message_update" => self.on_message_update(frame),
            "message_end" => self.on_message_end(frame),
            "tool_execution_start" => {
                let id = frame.get("toolCallId").and_then(Value::as_str).unwrap_or("").to_string();
                let name = frame.get("toolName").and_then(Value::as_str).unwrap_or("tool").to_string();
                let args = frame.get("args").cloned();
                if !name.is_empty() {
                    let pos = self.tool_block_for(&id, &name, args.as_ref());
                    if let Block::Tool(t) = &mut self.messages[pos.0].blocks[pos.1] {
                        t.name = name.clone();
                        if let Some(a) = &args {
                            t.args_text = pretty_json(a, 12000);
                        }
                        t.status = ToolStatus::Running;
                        t.started_at = now_ms();
                    }
                    self.attach_pending_approval_at(pos.0, pos.1, &name);
                }
                if !self.streaming {
                    self.begin_stream();
                }
            }
            "tool_execution_update" => {
                let id = frame.get("toolCallId").and_then(Value::as_str).unwrap_or("").to_string();
                if let Some((mi, bi)) = self.find_tool_block_mut(&id) {
                    let text = frame.get("partialResult").map(result_to_text).unwrap_or_default();
                    if let Block::Tool(t) = &mut self.messages[mi].blocks[bi] {
                        t.live_output = Some(text);
                        t.status = ToolStatus::Running;
                    }
                }
            }
            "tool_stream_update" => {
                let id = frame.get("toolCallId").and_then(Value::as_str).unwrap_or("").to_string();
                if !id.is_empty() {
                    let name = frame.get("toolName").and_then(Value::as_str).unwrap_or("tool");
                    let (mi, bi) = self.tool_block_for(&id, name, None);
                    let text = frame
                        .get("update")
                        .or_else(|| frame.get("partialResult"))
                        .map(result_to_text)
                        .unwrap_or_default();
                    if !text.is_empty() {
                        if let Block::Tool(t) = &mut self.messages[mi].blocks[bi] {
                            t.live_output = Some(text);
                            t.status = ToolStatus::Running;
                        }
                    }
                }
            }
            "tool_execution_end" => {
                let id = frame.get("toolCallId").and_then(Value::as_str).unwrap_or("").to_string();
                let name = frame.get("toolName").and_then(Value::as_str).unwrap_or("tool").to_string();
                let is_err = frame.get("isError").and_then(Value::as_bool).unwrap_or(false);
                let result = frame.get("result").cloned().unwrap_or(Value::Null);
                let pos = self.tool_block_for(&id, &name, None);
                if let Block::Tool(t) = &mut self.messages[pos.0].blocks[pos.1] {
                    t.status = if is_err { ToolStatus::Error } else { ToolStatus::Done };
                    t.is_error = is_err;
                    t.result_text = Some(result_to_text(&result));
                    t.live_output = None;
                    t.ended_at = Some(now_ms());
                }
            }
            "btw_record" => {
                let record = frame.get("record").cloned().unwrap_or(Value::Null);
                let status = record.get("status").and_then(Value::as_str).unwrap_or("");
                if status == "complete" || status == "error" {
                    let latest = record
                        .get("followUps")
                        .and_then(Value::as_array)
                        .and_then(|a| a.last())
                        .cloned()
                        .unwrap_or_else(|| record.clone());
                    let id = record.get("id").and_then(Value::as_str).unwrap_or("");
                    let question = latest
                        .get("question")
                        .or_else(|| record.get("question"))
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim();
                    let answer = latest
                        .get("answer")
                        .or_else(|| record.get("answer"))
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim();
                    let stamp = latest
                        .get("updatedAt")
                        .or_else(|| record.get("updatedAt"))
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let key = format!("{id}:{status}:{stamp}:{}", answer.len());
                    if self.btw_done.iter().any(|k| k == &key) {
                        return;
                    }
                    self.btw_done.push(key);
                    if status == "complete" && !answer.is_empty() {
                        self.system(&format!("Side question · {question}\n\n{answer}"), "command");
                    } else if status == "error" {
                        let err = latest
                            .get("error")
                            .or_else(|| record.get("error"))
                            .and_then(Value::as_str)
                            .unwrap_or("Side question failed.");
                        self.system(&format!("Side question failed: {err}"), "error");
                    }
                }
            }
            "command_output" => {
                let text = frame
                    .get("text")
                    .and_then(Value::as_str)
                    .or_else(|| frame.get("output").and_then(Value::as_str))
                    .or_else(|| frame.get("message").and_then(Value::as_str))
                    .or_else(|| frame.get("content").and_then(Value::as_str))
                    .unwrap_or("")
                    .trim();
                if !text.is_empty() {
                    self.system(text, "command");
                }
            }
            "auto_compaction_start" | "manual_compaction_start" => {
                self.is_compacting = true;
                self.system("Compacting context…", "info");
            }
            "auto_compaction_end" | "manual_compaction_end" => {
                self.is_compacting = false;
                if let Some(err) = frame.get("errorMessage").and_then(Value::as_str) {
                    self.system(err, "error");
                } else if frame.get("skipped").and_then(Value::as_bool) == Some(true) {
                    let reason = frame
                        .get("errorMessage")
                        .or_else(|| frame.get("reason"))
                        .and_then(Value::as_str)
                        .unwrap_or("Compaction skipped.");
                    self.system(reason, "info");
                } else {
                    self.system("Context compacted.", "info");
                }
                self.refresh_state = true;
            }
            "auto_retry_start" => {
                let attempt = frame.get("attempt").and_then(Value::as_u64).unwrap_or(0);
                let text = if attempt > 0 {
                    format!("Retrying the request… ({attempt})")
                } else {
                    "Retrying the request…".to_string()
                };
                self.system(&text, "info");
            }
            "auto_retry_end" => {
                if frame.get("success").and_then(Value::as_bool) == Some(false) {
                    let err = frame
                        .get("finalError")
                        .and_then(Value::as_str)
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or("Retry failed.");
                    self.notice(&format!("Retry failed: {err}"), "error", 6000);
                    self.system(&format!("Retry failed: {err}"), "error");
                }
                self.refresh_state = true;
            }
            "retry_fallback_applied" => {
                let to = frame.get("to").and_then(Value::as_str).unwrap_or("");
                if to.is_empty() {
                    self.system("Fallback model applied.", "info");
                } else {
                    self.system(&format!("Fallback model applied: {to}"), "info");
                }
            }
            "retry_fallback_succeeded" => {
                let model = frame.get("model").and_then(Value::as_str).unwrap_or("");
                if model.is_empty() {
                    self.system("Fallback model succeeded.", "info");
                } else {
                    self.system(&format!("Fallback model succeeded: {model}"), "info");
                }
                self.refresh_state = true;
            }
            "todo_auto_clear" => {
                self.todo_phases.clear();
            }
            "ttsr_triggered" => {
                let rules: Vec<String> = frame
                    .get("rules")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .filter_map(|r| {
                                r.get("name")
                                    .or_else(|| r.get("path"))
                                    .and_then(Value::as_str)
                                    .map(str::to_string)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if !rules.is_empty() {
                    self.system(&format!("TTSR · {}", rules.join(", ")), "info");
                }
            }
            "extension_error" => {
                let msg = frame.get("error").and_then(Value::as_str).unwrap_or("Extension error");
                self.notice(msg, "error", 6000);
            }
            "rpc_frame_error" => {
                let msg = frame.get("error").and_then(Value::as_str).unwrap_or("frame error");
                self.notice(&format!("omp transport: {msg}"), "error", 6000);
            }
            "nyx_parse_error" => {
                let msg = frame.get("error").and_then(Value::as_str).unwrap_or("omp sent invalid JSON");
                self.notice(msg, "error", 6000);
            }
            "nyx_session_closed" => {
                let was_closed = self.closed;
                self.closed = true;
                self.ready = false;
                self.end_stream();
                let detail = frame.get("stderr").and_then(Value::as_str).unwrap_or("").trim();
                if !detail.is_empty() {
                    self.system(&format!("Connection to omp was lost.\n\n{detail}"), "error");
                } else if !was_closed {
                    self.system("Connection to omp was lost.", "error");
                }
                self.notice("Connection to omp was lost.", "error", 5000);
            }
            "extension_ui_request" => {
                self.ui_requests.push(frame.clone());
            }
            "message_update_delta" | "bash_execution_update" => {}
            _ => {}
        }
    }
}

#[allow(dead_code)]
pub fn tool_icon_hint(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if n.contains("bash") || n.contains("shell") || n.contains("exec") {
        "terminal"
    } else if n.contains("read") || n.contains("search") || n.contains("grep") || n.contains("glob") {
        "search"
    } else if n.contains("edit") || n.contains("write") || n.contains("patch") {
        "edit"
    } else if n.contains("task") || n.contains("agent") {
        "sparkles"
    } else {
        "tool"
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_context_usage_and_model_window() {
        let mut chat = ChatState::default();
        chat.apply_state(&json!({
            "model": {"provider": "opencode-go", "id": "deepseek-v4.1-flash", "name": "DeepSeek V4.1 Flash 1214", "contextWindow": 1_000_000},
            "contextUsage": {"tokens": 334_000, "contextWindow": 1_000_000, "percent": 33.4}
        }));
        assert_eq!(chat.model.as_ref().unwrap().context_window, Some(1_000_000));
        assert_eq!(chat.context_tokens, 334_000);
        assert_eq!(chat.context_window, 1_000_000);
        assert!((chat.context_ratio().unwrap() - 0.334).abs() < 1e-4);
        assert_eq!(chat.resolved_context_window(), 1_000_000);
    }

    #[test]
    fn session_stats_drive_tooltip_totals() {
        let mut chat = ChatState::default();
        chat.apply_session_stats(&json!({
            "tokens": {"input": 1_000_000, "output": 475_400, "cacheRead": 2_900_000, "cacheWrite": 0, "total": 4_375_400},
            "cost": 1.30,
            "toolCalls": 648,
            "contextUsage": {"tokens": 334_000, "contextWindow": 1_000_000, "percent": 33.4}
        }));
        assert_eq!(chat.session_tokens(), Some((3_900_000, 475_400)));
        assert_eq!(chat.session_cost(), Some(1.30));
        assert_eq!(chat.session_tool_calls(), Some(648));
        assert_eq!(chat.context_percent, Some(33.4));
        let cache = chat.session_cache_rate().expect("session cache hit rate");
        assert!((cache - 74.358_97).abs() < 0.001);
    }

    #[test]
    fn cache_rate_matches_omp_cache_hit_formula() {
        let mut chat = ChatState::default();
        let mut msg = Message::assistant("a1".into(), 0);
        msg.usage = Some(Usage { input: 0, output: 120, cache_read: 1000, cache_write: 0, cache_read_missing: false, cost: 0.01, total: 1120 });
        chat.messages.push(msg);
        assert_eq!(chat.last_reply_cache_rate(), Some(100.0));
    }

    #[test]
    fn applies_continue_shortcuts_and_event_configuration_fields() {
        let mut chat = ChatState::default();
        chat.apply_state(&json!({"continueShortcuts": ["."], "configuredThinkingLevel": "auto"}));
        assert_eq!(chat.continue_shortcuts, vec!["."]);
        chat.handle_frame(&json!({
            "type": "thinking_level_changed",
            "thinkingLevel": "high",
            "configured": "auto"
        }));
        assert_eq!(chat.thinking_level, "high");
        assert_eq!(chat.configured_thinking, "auto");
    }

    #[test]
    fn prompt_error_objects_surface_their_message() {
        let mut chat = ChatState::default();
        chat.handle_frame(&json!({
            "type": "prompt_result",
            "status": "error",
            "error": {"message": "provider overloaded", "retryable": true}
        }));
        assert!(chat.notices.iter().any(|n| n.text.contains("provider overloaded")));
        assert!(chat.messages.last().map(|m| m.text().contains("provider overloaded")).unwrap_or(false));
    }

    #[test]
    fn tool_stream_updates_populate_live_output() {
        let mut chat = ChatState::default();
        chat.handle_frame(&json!({
            "type": "tool_stream_update",
            "toolCallId": "call-1",
            "toolName": "bash",
            "update": {"type": "text", "text": "partial output"}
        }));
        let live = chat
            .messages
            .iter()
            .flat_map(|m| m.blocks.iter())
            .find_map(|b| match b {
                Block::Tool(t) if t.id == "call-1" => t.live_output.as_deref(),
                _ => None,
            });
        assert_eq!(live, Some("partial output"));
    }

    #[test]
    fn normalizes_goal_mode_state_and_queues() {
        let mut chat = ChatState::default();
        chat.apply_state(&json!({
            "goal": {
                "enabled": true,
                "mode": "active",
                "goal": {"id": "g1", "objective": "ship the release", "status": "paused"}
            },
            "queuedMessages": {"steering": ["one", "two"], "followUp": [], "liveSteered": 1},
            "isCompacting": true
        }));
        let goal = chat.goal.as_ref().expect("goal state is normalized to the inner goal");
        assert_eq!(goal_objective(goal), "ship the release");
        assert_eq!(goal.get("status").and_then(Value::as_str), Some("paused"));
        assert_eq!(chat.live_steered, 1);
        assert!(chat.is_compacting);
        chat.handle_frame(&json!({"type": "goal_updated", "goal": null}));
        assert!(chat.goal.is_none());
    }

    #[test]
    fn approval_attaches_to_pending_tool_card() {
        let mut chat = ChatState::default();
        let mut msg = Message::assistant("a1".into(), 0);
        msg.blocks.push(Block::Tool(ToolBlock::new("call-1".into(), "bash".into())));
        chat.messages.push(msg);
        let approval = ToolApproval {
            tool_name: "bash".into(),
            title: "Allow tool: bash".into(),
            reason: Some("policy".into()),
            command: Some("echo hi".into()),
            other: String::new(),
            options: vec!["Allow once".into(), "Deny".into()],
            selected: vec!["Allow once".into()],
            result: "Allow once".into(),
            outcome: ApprovalOutcome::Approved,
        };
        chat.attach_approval(approval);
        let attached = match &chat.messages[0].blocks[0] {
            Block::Tool(t) => t.approval.as_ref().expect("approval attached"),
            _ => panic!("expected tool block"),
        };
        assert_eq!(attached.tool_name, "bash");
        assert_eq!(attached.outcome, ApprovalOutcome::Approved);

        // If the approval resolves before streaming creates the tool block, it queues and attaches later.
        let late = ToolApproval {
            tool_name: "read".into(),
            title: "Allow tool: read".into(),
            reason: None,
            command: None,
            other: String::new(),
            options: vec!["Approve".into(), "Deny".into()],
            selected: vec!["Approve".into()],
            result: "Approve".into(),
            outcome: ApprovalOutcome::Approved,
        };
        chat.attach_approval(late);
        assert_eq!(chat.pending_tool_approvals.len(), 1);
        let (mi, bi) = chat.tool_block_for("call-2", "read", None);
        match &chat.messages[mi].blocks[bi] {
            Block::Tool(t) => assert!(t.approval.is_some()),
            _ => panic!("expected tool block"),
        }
        assert!(chat.pending_tool_approvals.is_empty());
    }

    #[test]
    fn missing_cache_read_is_not_treated_as_zero() {
        let usage = Usage::from_value(&json!({
            "input": 100,
            "output": 20,
            "cacheRead": 0,
            "cacheWrite": 10,
            "cacheReadMissing": true,
            "cost": 0.01,
            "totalTokens": 130
        }))
        .expect("usage");
        assert!(usage.cache_read_missing);
        let mut chat = ChatState::default();
        let mut msg = Message::assistant("a1".into(), 0);
        msg.usage = Some(usage);
        chat.messages.push(msg);
        assert_eq!(chat.last_reply_cache_rate(), None);

        let known = Usage::from_value(&json!({
            "input": 100,
            "output": 20,
            "cacheRead": 0,
            "cacheWrite": 0,
            "cost": 0.01,
            "totalTokens": 120
        }))
        .expect("usage");
        assert!(!known.cache_read_missing);
        chat.messages[0].usage = Some(known);
        assert_eq!(chat.last_reply_cache_rate(), Some(0.0));
    }

    #[test]
    fn agent_end_keeps_background_work_visible_until_settled() {
        let mut chat = ChatState::default();
        chat.handle_frame(&json!({"type": "agent_start"}));
        assert!(chat.streaming);
        chat.handle_frame(&json!({
            "type": "agent_end",
            "yielded": true,
            "awaitingAsyncWork": true,
            "isTerminal": false
        }));
        assert!(!chat.streaming);
        assert!(chat.has_pending_async_work);
        assert!(chat.pending_async_started_at.is_some());
        chat.handle_frame(&json!({"type": "session_settled"}));
        assert!(!chat.has_pending_async_work);
        assert!(chat.pending_async_started_at.is_none());
    }

    #[test]
    fn state_and_prompt_result_track_background_work() {
        let mut chat = ChatState::default();
        chat.apply_state(&json!({"hasPendingAsyncWork": true, "isSettled": false}));
        assert!(chat.has_pending_async_work);
        chat.apply_state(&json!({"isSettled": true}));
        assert!(!chat.has_pending_async_work);
        chat.handle_frame(&json!({
            "type": "prompt_result",
            "status": "completed",
            "agentInvoked": true,
            "sessionSettled": false
        }));
        assert!(chat.has_pending_async_work);
        chat.handle_frame(&json!({
            "type": "prompt_result",
            "status": "completed",
            "agentInvoked": true,
            "sessionSettled": true
        }));
        assert!(!chat.has_pending_async_work);
    }

    #[test]
    fn running_tool_returns_latest_executing_block() {
        let mut chat = ChatState::default();
        let mut first = Message::assistant("a1".into(), 0);
        let mut one = ToolBlock::new("call-1".into(), "bash".into());
        one.status = ToolStatus::Running;
        first.blocks.push(Block::Tool(one));
        chat.messages.push(first);
        let mut second = Message::assistant("a2".into(), 1);
        let mut two = ToolBlock::new("call-2".into(), "read".into());
        two.status = ToolStatus::Running;
        second.blocks.push(Block::Tool(two));
        chat.messages.push(second);
        assert_eq!(chat.running_tool().map(|t| t.id.as_str()), Some("call-2"));
        chat.messages[1].blocks[0] = Block::Tool(ToolBlock::new("call-2".into(), "read".into()));
        assert_eq!(chat.running_tool().map(|t| t.id.as_str()), Some("call-1"));
        assert_eq!(chat.pending_tool().map(|t| t.id.as_str()), Some("call-2"));
    }

    #[test]
    fn history_preserves_compaction_and_custom_summaries() {
        let messages = build_history(&[
            json!({"role": "compactionSummary", "summary": "kept the key decisions", "timestamp": 10}),
            json!({"role": "branchSummary", "summary": "alternate branch", "timestamp": 11}),
            json!({"role": "custom", "customType": "note", "content": "custom display", "display": true, "timestamp": 12})
        ]);
        let text: Vec<String> = messages.iter().map(|m| m.text()).collect();
        assert!(text.iter().any(|t| t.contains("kept the key decisions")));
        assert!(text.iter().any(|t| t.contains("alternate branch")));
        assert!(text.iter().any(|t| t.contains("custom display")));
    }
}
