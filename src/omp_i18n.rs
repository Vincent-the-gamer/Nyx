//! Localized descriptions for omp's config keys.
//!
//! `omp config list --json` only ships English descriptions. The bundled TSV carries
//! Simplified and Traditional Chinese translations keyed by config key; keys without a
//! translation fall back to the English text omp reported.
use crate::i18n::{tr, Lang};
use std::collections::HashMap;
use std::sync::LazyLock;

struct Entry {
    zh_cn: &'static str,
    zh_tw: &'static str,
}

// key<TAB>zh-CN<TAB>zh-TW
const RAW: &str = include_str!("../assets/i18n/omp-descriptions.tsv");

static TABLE: LazyLock<HashMap<&'static str, Entry>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    for line in RAW.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = line.split('\t');
        let Some(key) = cols.next() else { continue };
        let zh_cn = cols.next().unwrap_or("");
        let zh_tw = cols.next().unwrap_or("");
        if key.is_empty() || zh_cn.is_empty() {
            continue;
        }
        map.insert(
            key,
            Entry {
                zh_cn,
                zh_tw: if zh_tw.is_empty() { zh_cn } else { zh_tw },
            },
        );
    }
    map
});

/// Localized description for a single omp config key. `raw` is omp's English text.
pub fn desc(lang: Lang, key: &str, raw: &str) -> String {
    match lang {
        Lang::En => raw.to_string(),
        _ => match TABLE.get(key) {
            Some(e) => match lang {
                Lang::ZhCn => e.zh_cn.to_string(),
                Lang::ZhTw => e.zh_tw.to_string(),
                Lang::En => raw.to_string(),
            },
            None => raw.to_string(),
        },
    }
}

/// Localized heading for a config group (the first dotted segment of a key).
pub fn group(lang: Lang, group: &str) -> String {
    let mapped = match group {
        "general" => Some(tr(lang, "General", "通用", "一般")),
        "act" => Some(tr(lang, "Act", "执行", "執行")),
        "advisor" => Some(tr(lang, "Advisor", "顾问", "顧問")),
        "archive" => Some(tr(lang, "Archive", "归档", "封存")),
        "ask" => Some(tr(lang, "Ask", "询问", "詢問")),
        "astEdit" => Some(tr(lang, "AST edit", "AST 编辑", "AST 編輯")),
        "astGrep" => Some(tr(lang, "AST grep", "AST 搜索", "AST 搜尋")),
        "async" => Some(tr(lang, "Async", "异步", "非同步")),
        "auth" => Some(tr(lang, "Auth", "认证", "驗證")),
        "autoResume" => Some(tr(lang, "Auto resume", "自动恢复", "自動恢復")),
        "bash" => Some(tr(lang, "Bash", "Bash", "Bash")),
        "bashInterceptor" => Some(tr(lang, "Bash interceptor", "Bash 拦截", "Bash 攔截")),
        "binja" => Some(tr(lang, "Binary Ninja", "Binary Ninja", "Binary Ninja")),
        "branchSummary" => Some(tr(lang, "Branch summary", "分支摘要", "分支摘要")),
        "browser" => Some(tr(lang, "Browser", "浏览器", "瀏覽器")),
        "btw" => Some(tr(lang, "Side questions", "侧边提问", "側邊提問")),
        "checkpoint" => Some(tr(lang, "Checkpoints", "检查点", "檢查點")),
        "collab" => Some(tr(lang, "Collab", "协作", "協作")),
        "commands" => Some(tr(lang, "Commands", "命令", "命令")),
        "commit" => Some(tr(lang, "Commit", "提交", "提交")),
        "compaction" => Some(tr(lang, "Compaction", "上下文压缩", "上下文壓縮")),
        "completion" => Some(tr(lang, "Completion", "补全", "補全")),
        "composer" => Some(tr(lang, "Composer", "输入框", "輸入框")),
        "computer" => Some(tr(lang, "Computer use", "桌面控制", "桌面控制")),
        "context" => Some(tr(lang, "Context", "上下文", "上下文")),
        "contextFiles" => Some(tr(lang, "Context files", "上下文文件", "上下文檔案")),
        "debug" => Some(tr(lang, "Debug", "调试", "偵錯")),
        "dev" => Some(tr(lang, "Developer", "开发者", "開發者")),
        "display" => Some(tr(lang, "Display", "显示", "顯示")),
        "edit" => Some(tr(lang, "Edit", "编辑", "編輯")),
        "error" => Some(tr(lang, "Errors", "错误", "錯誤")),
        "eval" => Some(tr(lang, "Eval", "求值", "求值")),
        "exa" => Some(tr(lang, "Exa search", "Exa 搜索", "Exa 搜尋")),
        "extensions" => Some(tr(lang, "Extensions", "扩展", "擴充")),
        "fetch" => Some(tr(lang, "Fetch", "网页抓取", "網頁擷取")),
        "find" => Some(tr(lang, "Find", "查找", "尋找")),
        "followUpMode" => Some(tr(lang, "Follow-up mode", "后续模式", "後續模式")),
        "gc" => Some(tr(lang, "Garbage collection", "垃圾回收", "垃圾回收")),
        "generate_image" => Some(tr(lang, "Image generation", "图像生成", "圖像生成")),
        "ghidra" => Some(tr(lang, "Ghidra", "Ghidra", "Ghidra")),
        "git" => Some(tr(lang, "Git", "Git", "Git")),
        "github" => Some(tr(lang, "GitHub", "GitHub", "GitHub")),
        "gitlab" => Some(tr(lang, "GitLab", "GitLab", "GitLab")),
        "glob" => Some(tr(lang, "Glob", "文件匹配", "檔案比對")),
        "goal" => Some(tr(lang, "Goal", "目标", "目標")),
        "grep" => Some(tr(lang, "Grep", "文本搜索", "文字搜尋")),
        "hindsight" => Some(tr(lang, "Hindsight", "回顾记忆", "回顧記憶")),
        "ida" => Some(tr(lang, "IDA", "IDA", "IDA")),
        "images" => Some(tr(lang, "Images", "图片", "圖片")),
        "lsp" => Some(tr(lang, "LSP", "语言服务", "語言服務")),
        "mcp" => Some(tr(lang, "MCP", "MCP", "MCP")),
        "memories" => Some(tr(lang, "Memories", "记忆", "記憶")),
        "modelRoles" => Some(tr(lang, "Model roles", "模型角色", "模型角色")),
        "models" => Some(tr(lang, "Models", "模型", "模型")),
        "providers" => Some(tr(lang, "Providers", "提供商", "供應商")),
        "read" => Some(tr(lang, "Read", "读取", "讀取")),
        "retry" => Some(tr(lang, "Retry", "重试", "重試")),
        "searxng" => Some(tr(lang, "SearXNG", "SearXNG", "SearXNG")),
        "skills" => Some(tr(lang, "Skills", "技能", "技能")),
        "spotlight" => Some(tr(lang, "Spotlight", "聚焦搜索", "聚焦搜尋")),
        "statusLine" => Some(tr(lang, "Status line", "状态栏", "狀態列")),
        "task" => Some(tr(lang, "Task agents", "任务智能体", "任務智慧體")),
        "tools" => Some(tr(lang, "Tools", "工具", "工具")),
        "ttsr" => Some(tr(lang, "Stream rules", "流式规则", "串流規則")),
        "tts" => Some(tr(lang, "Text to speech", "语音合成", "語音合成")),
        "tui" => Some(tr(lang, "Terminal UI", "终端界面", "終端介面")),
        "ui" => Some(tr(lang, "Interface", "界面", "介面")),
        "usage" => Some(tr(lang, "Usage", "用量", "用量")),
        "web" => Some(tr(lang, "Web", "网络", "網路")),
        _ => None,
    };
    match mapped {
        Some(s) => s.to_string(),
        None => group.to_string(),
    }
}
