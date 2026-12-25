//! Tiny inline translator. English is the default; Simplified and Traditional Chinese are first-class.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    ZhCn,
    ZhTw,
}

impl Lang {
    pub fn from_code(code: &str) -> Self {
        match code {
            "zh-CN" | "zh-Hans" => Lang::ZhCn,
            "zh-TW" | "zh-Hant" => Lang::ZhTw,
            _ => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::ZhCn => "简体中文",
            Lang::ZhTw => "繁體中文",
        }
    }
}

/// Platform shortcut modifier label for shortcut hints.
pub fn mod_symbol() -> &'static str {
    if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" }
}

pub fn tr(lang: Lang, en: &'static str, zh_cn: &'static str, zh_tw: &'static str) -> &'static str {
    match lang {
        Lang::En => en,
        Lang::ZhCn => zh_cn,
        Lang::ZhTw => zh_tw,
    }
}

pub fn thinking_label(lang: Lang, level: &str) -> &'static str {
    match level {
        "inherit" => tr(lang, "Inherit", "继承", "繼承"),
        "off" => tr(lang, "Off", "关闭", "關閉"),
        "auto" => tr(lang, "Auto", "自动", "自動"),
        "minimal" => tr(lang, "Minimal", "最低", "最低"),
        "low" => tr(lang, "Low", "低", "低"),
        "medium" => tr(lang, "Medium", "中", "中"),
        "high" => tr(lang, "High", "高", "高"),
        "xhigh" => tr(lang, "XHigh", "超高", "超高"),
        "max" => tr(lang, "Max", "最高", "最高"),
        "persistent" => tr(lang, "Persistent", "持久", "持久"),
        _ => "Inherit",
    }
}

pub fn approval_label(lang: Lang, id: &str) -> &'static str {
    match id {
        "always-ask" => tr(lang, "Always ask", "每次询问", "每次詢問"),
        "always-ask-cached" => tr(lang, "Ask once", "询问一次", "詢問一次"),
        "write" | "auto-edit" => tr(lang, "Auto-approve edits", "自动批准编辑", "自動核准編輯"),
        "yolo" => tr(lang, "YOLO", "YOLO", "YOLO"),
        _ => "Always ask",
    }
}

pub fn approval_desc(lang: Lang, id: &str) -> &'static str {
    match id {
        "always-ask" => tr(
            lang,
            "Approve every tool call before it runs.",
            "每个工具调用执行前都需要确认。",
            "每個工具呼叫執行前都需要確認。",
        ),
        "always-ask-cached" => tr(
            lang,
            "Remember approvals for this session.",
            "在当前会话内记住批准结果。",
            "在目前工作階段內記住核准結果。",
        ),
        "write" | "auto-edit" => tr(
            lang,
            "Let omp write files, still ask for shell commands.",
            "允许 omp 写入文件，执行命令前仍会询问。",
            "允許 omp 寫入檔案，執行命令前仍會詢問。",
        ),
        "yolo" => tr(
            lang,
            "Run every tool without asking.",
            "所有工具直接运行，不再询问。",
            "所有工具直接執行，不再詢問。",
        ),
        _ => "",
    }
}
