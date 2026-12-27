//! Lightweight, dependency-free syntax highlighting for the built-in editors.
//!
//! Produces an egui [`LayoutJob`] for YAML, Markdown, JSON and shell commands. Colors come
//! from the active [`Palette`] so highlighting follows every accent / background choice.
use crate::theme::{Palette, FONT_DISPLAY};
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontFamily, FontId};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SyntaxLang {
    Yaml,
    Markdown,
    Json,
    Shell,
    Plain,
}

pub fn from_filename(name: &str) -> SyntaxLang {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".yml") || lower.ends_with(".yaml") {
        SyntaxLang::Yaml
    } else if lower.ends_with(".md") || lower.ends_with(".markdown") {
        SyntaxLang::Markdown
    } else if lower.ends_with(".json") {
        SyntaxLang::Json
    } else if lower.ends_with(".sh") || lower.ends_with(".bash") || lower.ends_with(".zsh") {
        SyntaxLang::Shell
    } else {
        SyntaxLang::Plain
    }
}

fn fmt(font: FontId, color: Color32, line_height: f32) -> TextFormat {
    TextFormat {
        font_id: font,
        color,
        line_height: Some(line_height),
        ..Default::default()
    }
}

fn push(job: &mut LayoutJob, text: &str, format: TextFormat) {
    if text.is_empty() {
        return;
    }
    job.append(text, 0.0, format.clone());
}

pub fn highlight(
    text: &str,
    lang: SyntaxLang,
    font: FontId,
    line_height: f32,
    pal: &Palette,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    match lang {
        SyntaxLang::Yaml => yaml(text, &mut job, &font, line_height, pal),
        SyntaxLang::Markdown => markdown(text, &mut job, &font, line_height, pal),
        SyntaxLang::Json => json(text, &mut job, &font, line_height, pal),
        SyntaxLang::Shell => shell(text, &mut job, &font, line_height, pal),
        SyntaxLang::Plain => {
            push(&mut job, text, fmt(font, pal.text2, line_height));
        }
    }
    job
}

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

fn shell(text: &str, job: &mut LayoutJob, font: &FontId, lh: f32, pal: &Palette) {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let base = fmt(font.clone(), pal.text2, lh);
    let cmd = fmt(font.clone(), pal.accent2, lh);
    let string = fmt(font.clone(), pal.green, lh);
    let var = fmt(font.clone(), pal.accent3, lh);
    let op = fmt(font.clone(), pal.amber, lh);
    let flag = fmt(font.clone(), pal.blue, lh);
    let comment = fmt(font.clone(), pal.dim, lh);

    let is_op = |b: u8| matches!(b, b';' | b'|' | b'&' | b'>' | b'<' | b'(' | b')');
    let mut i = 0usize;
    let mut prev_delim = b'\n';
    let mut token_start = true;
    let mut expect_command = true;
    while i < len {
        let b = bytes[i];
        if b == b'\n' {
            push(job, "\n", base.clone());
            i += 1;
            prev_delim = b'\n';
            token_start = true;
            expect_command = true;
            continue;
        }
        if b.is_ascii_whitespace() {
            let start = i;
            while i < len && bytes[i].is_ascii_whitespace() && bytes[i] != b'\n' {
                i += 1;
            }
            push(job, &text[start..i], base.clone());
            prev_delim = b' ';
            token_start = true;
            continue;
        }
        if b == b'#' && matches!(prev_delim, b'\n' | b' ' | b'\t' | b';' | b'&' | b'|' | b'(') {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            push(job, &text[start..i], comment.clone());
            prev_delim = b'\n';
            token_start = true;
            expect_command = true;
            continue;
        }
        if b == b'\'' || b == b'"' {
            let quote = b;
            let start = i;
            i += 1;
            while i < len {
                if quote == b'"' && bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push(job, &text[start..i], string.clone());
            prev_delim = quote;
            token_start = false;
            expect_command = false;
            continue;
        }
        if b == b'$' {
            let start = i;
            i += 1;
            if i < len && bytes[i] == b'{' {
                while i < len && bytes[i] != b'}' {
                    i += 1;
                }
                if i < len {
                    i += 1;
                }
            } else {
                while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
            }
            push(job, &text[start..i], var.clone());
            prev_delim = b'$';
            token_start = false;
            expect_command = false;
            continue;
        }
        if is_op(b) {
            let start = i;
            while i < len && (is_op(bytes[i]) || (bytes[i] == b'\\' && i + 1 < len)) {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                } else if matches!(bytes[i], b'|' | b'&' | b'>' | b'<') {
                    i += 1;
                } else {
                    break;
                }
            }
            if i == start {
                i += 1;
            }
            let last = bytes[i - 1];
            push(job, &text[start..i], op.clone());
            prev_delim = last;
            token_start = true;
            expect_command = matches!(last, b';' | b'|' | b'&' | b'(');
            continue;
        }
        if b == b'-' && token_start {
            let start = i;
            while i < len && !bytes[i].is_ascii_whitespace() && !is_op(bytes[i]) && bytes[i] != b'\'' && bytes[i] != b'"' {
                i += 1;
            }
            push(job, &text[start..i], flag.clone());
            prev_delim = b'x';
            token_start = false;
            expect_command = false;
            continue;
        }
        let start = i;
        while i < len && !bytes[i].is_ascii_whitespace() && !is_op(bytes[i]) && bytes[i] != b'\'' && bytes[i] != b'"' && bytes[i] != b'$' {
            i += 1;
        }
        if i == start {
            i += 1;
        }
        let word = &text[start..i];
        let is_keyword = matches!(
            word,
            "for" | "in" | "do" | "done" | "if" | "then" | "else" | "elif" | "fi" | "while"
                | "case" | "esac" | "function" | "export" | "local"
        );
        let f = if is_keyword || expect_command { cmd.clone() } else { base.clone() };
        push(job, word, f);
        prev_delim = b'x';
        token_start = false;
        expect_command = false;
    }
}

// ---------------------------------------------------------------------------
// YAML
// ---------------------------------------------------------------------------

fn yaml(text: &str, job: &mut LayoutJob, font: &FontId, lh: f32, pal: &Palette) {
    for raw in text.split_inclusive('\n') {
        let (line, nl) = match raw.strip_suffix('\n') {
            Some(l) => (l, true),
            None => (raw, false),
        };
        yaml_line(line, job, font, lh, pal);
        if nl {
            push(job, "\n", fmt(font.clone(), pal.text2, lh));
        }
    }
}

fn comment_split(line: &str) -> (&str, &str) {
    let bytes = line.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == q {
                    if q == b'"' && i > 0 && bytes[i - 1] == b'\\' {
                        // escaped quote
                    } else {
                        quote = None;
                    }
                }
            }
            None => {
                if b == b'"' || b == b'\'' {
                    quote = Some(b);
                } else if b == b'#' && (i == 0 || bytes[i - 1].is_ascii_whitespace()) {
                    return (&line[..i], &line[i..]);
                }
            }
        }
        i += 1;
    }
    (line, "")
}

fn yaml_line(line: &str, job: &mut LayoutJob, font: &FontId, lh: f32, pal: &Palette) {
    let (code, comment) = comment_split(line);
    let base = fmt(font.clone(), pal.text2, lh);
    let key_fmt = fmt(font.clone(), pal.accent2, lh);
    let str_fmt = fmt(font.clone(), pal.green, lh);
    let num_fmt = fmt(font.clone(), pal.blue, lh);
    let lit_fmt = fmt(font.clone(), pal.amber, lh);
    let punct_fmt = fmt(font.clone(), pal.accent3, lh);
    let dim_fmt = fmt(font.clone(), pal.dim, lh);

    let indent_len = code.len() - code.trim_start_matches(' ').len();
    if indent_len == 0 {
        let t = code.trim_end();
        if t == "---" || t == "..." {
            push(job, code, dim_fmt.clone());
            push(job, comment, dim_fmt);
            return;
        }
    }
    push(job, &code[..indent_len], base.clone());
    let mut rest = &code[indent_len..];

    // Sequence marker(s).
    while let Some(after) = rest.strip_prefix('-') {
        let next_ok = after.is_empty() || after.starts_with(' ') || after.starts_with('\t');
        if !next_ok {
            break;
        }
        push(job, "-", punct_fmt.clone());
        let ws = after.len() - after.trim_start_matches(' ').len();
        push(job, &after[..ws], base.clone());
        rest = &after[ws..];
    }

    if rest.is_empty() {
        push(job, comment, dim_fmt);
        return;
    }

    // Mapping key?
    if let Some(colon) = mapping_colon(rest) {
        let key = &rest[..colon];
        let after = &rest[colon + 1..];
        if !key.trim().is_empty() {
            push(job, key, key_fmt);
        } else {
            push(job, key, base.clone());
        }
        push(job, ":", punct_fmt.clone());
        let ws = after.len() - after.trim_start_matches(' ').len();
        push(job, &after[..ws], base.clone());
        yaml_value(&after[ws..], job, font, lh, pal, &base, &str_fmt, &num_fmt, &lit_fmt, &punct_fmt);
    } else {
        yaml_value(rest, job, font, lh, pal, &base, &str_fmt, &num_fmt, &lit_fmt, &punct_fmt);
    }
    push(job, comment, dim_fmt);
}

fn mapping_colon(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == q && !(q == b'"' && i > 0 && bytes[i - 1] == b'\\') {
                    quote = None;
                }
            }
            None => {
                if b == b'"' || b == b'\'' {
                    quote = Some(b);
                } else if b == b':' {
                    let next = bytes.get(i + 1).copied();
                    if next.is_none() || next == Some(b' ') || next == Some(b'\t') {
                        return Some(i);
                    }
                }
            }
        }
        i += 1;
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn yaml_value(
    value: &str,
    job: &mut LayoutJob,
    _font: &FontId,
    _lh: f32,
    _pal: &Palette,
    base: &TextFormat,
    str_fmt: &TextFormat,
    num_fmt: &TextFormat,
    lit_fmt: &TextFormat,
    punct_fmt: &TextFormat,
) {
    let bytes = value.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' || b == b'\'' {
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b
                    && !(b == b'"' && i > start + 1 && bytes[i - 1] == b'\\')
                {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push(job, &value[start..i], str_fmt.clone());
        } else if b == b' ' || b == b'\t' {
            let start = i;
            while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }
            push(job, &value[start..i], base.clone());
        } else {
            let start = i;
            while i < bytes.len() && bytes[i] != b' ' && bytes[i] != b'\t' {
                i += 1;
            }
            let token = &value[start..i];
            let lower = token.to_ascii_lowercase();
            let format = if matches!(lower.as_str(), "true" | "false" | "null" | "~" | "yes" | "no" | "on" | "off") {
                lit_fmt.clone()
            } else if lower.parse::<f64>().is_ok() {
                num_fmt.clone()
            } else if token.starts_with('&') || token.starts_with('*') || token.starts_with('!') || matches!(lower.as_str(), "|" | ">" | "|-" | "|+" | ">-" | ">+") {
                punct_fmt.clone()
            } else {
                base.clone()
            };
            push(job, token, format);
        }
    }
}

// ---------------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------------

fn markdown(text: &str, job: &mut LayoutJob, font: &FontId, lh: f32, pal: &Palette) {
    let base = fmt(font.clone(), pal.text2, lh);
    let mono = fmt(FontId::new(font.size * 0.94, FontFamily::Monospace), pal.green, lh);
    let fence_fmt = fmt(FontId::new(font.size * 0.94, FontFamily::Monospace), pal.dim, lh);
    let code_fmt = fmt(FontId::new(font.size * 0.94, FontFamily::Monospace), pal.text2, lh);
    let heading_fmt = fmt(FontId::new(font.size * 1.05, FontFamily::Name(FONT_DISPLAY.into())), pal.accent2, lh);
    let quote_fmt = fmt(font.clone(), pal.muted, lh);
    let marker_fmt = fmt(font.clone(), pal.accent, lh);
    let link_fmt = fmt(font.clone(), pal.accent3, lh);
    let rule_fmt = fmt(font.clone(), pal.dim, lh);

    let mut in_fence = false;
    for raw in text.split_inclusive('\n') {
        let (line, nl) = match raw.strip_suffix('\n') {
            Some(l) => (l, true),
            None => (raw, false),
        };
        let trimmed = line.trim_start();
        let fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if fence {
            push(job, line, fence_fmt.clone());
            in_fence = !in_fence;
        } else if in_fence {
            push(job, line, code_fmt.clone());
        } else if is_heading(trimmed) {
            push(job, line, heading_fmt.clone());
        } else if trimmed.starts_with('>') {
            push(job, line, quote_fmt.clone());
        } else if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            push(job, line, rule_fmt.clone());
        } else {
            let indent = line.len() - trimmed.len();
            push(job, &line[..indent], base.clone());
            let mut rest = trimmed;
            // list / task markers
            if let Some(after) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")).or_else(|| rest.strip_prefix("+ ")) {
                push(job, &rest[..2], marker_fmt.clone());
                rest = after;
            } else if let Some((marker_len, after)) = ordered_marker(rest) {
                push(job, &rest[..marker_len], marker_fmt.clone());
                rest = after;
            }
            push_inline_md(job, rest, &base, &mono, &link_fmt);
        }
        if nl {
            push(job, "\n", base.clone());
        }
    }
}

fn is_heading(trimmed: &str) -> bool {
    let hashes = trimmed.bytes().take_while(|b| *b == b'#').count();
    hashes > 0 && hashes <= 6 && trimmed.as_bytes().get(hashes).map(|b| *b == b' ').unwrap_or(false)
}

fn ordered_marker(s: &str) -> Option<(usize, &str)> {
    let digits = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let after = s.get(digits..)?;
    if let Some(rest) = after.strip_prefix(". ").or_else(|| after.strip_prefix(") ")) {
        Some((digits + 2, rest))
    } else {
        None
    }
}

fn push_inline_md(
    job: &mut LayoutJob,
    text: &str,
    base: &TextFormat,
    mono: &TextFormat,
    link: &TextFormat,
) {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut plain_start = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'`' => {
                if let Some(end_rel) = text[i + 1..].find('`') {
                    let end = i + 1 + end_rel + 1;
                    push(job, &text[plain_start..i], base.clone());
                    push(job, &text[i..end], mono.clone());
                    i = end;
                    plain_start = i;
                    continue;
                }
            }
            b'[' => {
                if let Some(close) = text[i + 1..].find(']') {
                    let close_pos = i + 1 + close;
                    if bytes.get(close_pos + 1) == Some(&b'(') {
                        if let Some(paren) = text[close_pos + 2..].find(')') {
                            let end = close_pos + 2 + paren + 1;
                            push(job, &text[plain_start..close_pos + 1], base.clone());
                            push(job, &text[close_pos + 1..end], link.clone());
                            i = end;
                            plain_start = i;
                            continue;
                        }
                    }
                }
            }
            b'*' | b'_'
                if bytes.get(i + 1) == Some(&bytes[i]) => {
                    if let Some(end_rel) = text[i + 2..].find(&text[i..i + 2]) {
                        let end = i + 2 + end_rel + 2;
                        push(job, &text[plain_start..i], base.clone());
                        // Bold span: keep the body readable with the accent-adjacent text color.
                        let mut bold = base.clone();
                        bold.color = Color32::from_rgb(240, 236, 252);
                        push(job, &text[i..end], bold);
                        i = end;
                        plain_start = i;
                        continue;
                    }
                }
            _ => {}
        }
        i += 1;
    }
    push(job, &text[plain_start..], base.clone());
}

// ---------------------------------------------------------------------------
// JSON
// ---------------------------------------------------------------------------

fn json(text: &str, job: &mut LayoutJob, font: &FontId, lh: f32, pal: &Palette) {
    let base = fmt(font.clone(), pal.text2, lh);
    let key = fmt(font.clone(), pal.accent2, lh);
    let string = fmt(font.clone(), pal.green, lh);
    let number = fmt(font.clone(), pal.blue, lh);
    let literal = fmt(font.clone(), pal.amber, lh);
    let punct = fmt(font.clone(), pal.accent3, lh);
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        match b {
            b' ' | b'\t' | b'\r' | b'\n' => {
                let start = i;
                while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\r' | b'\n') {
                    i += 1;
                }
                push(job, &text[start..i], base.clone());
            }
            b'"' => {
                let start = i;
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == b'"' {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                let end = i.min(text.len());
                let mut j = end;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if bytes.get(j) == Some(&b':') {
                    push(job, &text[start..end], key.clone());
                } else {
                    push(job, &text[start..end], string.clone());
                }
            }
            b'-' | b'0'..=b'9' => {
                let start = i;
                i += 1;
                while i < bytes.len()
                    && matches!(bytes[i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
                {
                    i += 1;
                }
                push(job, &text[start..i], number.clone());
            }
            b'{' | b'}' | b'[' | b']' | b',' | b':' => {
                push(job, &text[i..i + 1], punct.clone());
                i += 1;
            }
            b't' | b'f' | b'n' => {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let word = &text[start..i];
                let format = if matches!(word, "true" | "false" | "null") {
                    literal.clone()
                } else {
                    base.clone()
                };
                push(job, word, format);
            }
            _ => {
                let start = i;
                i += 1;
                while i < bytes.len()
                    && !matches!(
                        bytes[i],
                        b' ' | b'\t' | b'\r' | b'\n' | b'"' | b'{' | b'}' | b'[' | b']' | b',' | b':'
                    )
                {
                    i += 1;
                }
                push(job, &text[start..i], base.clone());
            }
        }
    }
}
