//! omp's `.ompcast` screen-recording format (`omp play` / `omp clip` / live.omp.sh).
//!
//! The format is JSON-lines: one header object, then `[at_ms, frame]` events. Frames carry a
//! terminal viewport as ANSI-styled rows. Nyx captures pixels in `.nyxcast`; this module converts
//! those screenshots into a real `.ompcast` (truecolor half-block cells, patch frames for changed
//! rows) so Nyx recordings can be uploaded with omp's own `omp clip` command.
//!
//! The reader below is also the data source for Nyx's native `.ompcast` player. It parses the
//! standard frame types (`reset`, `resize`, `history`, `viewport`, `patch`) and ANSI SGR styles.

use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

pub const FORMAT_VERSION: u64 = 1;
pub const TARGET_COLS: u32 = 120;
pub const MAX_COLS: u32 = 160;
pub const MAX_ROWS: u32 = 64;
pub const TITLE_MAX: usize = 120;
pub const DESCRIPTION_MAX: usize = 5000;

/// A compact RGB color used by the ANSI parser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Clone, Debug)]
pub enum OmpFrame {
    Reset,
    Resize { cols: u32, rows: u32 },
    History { rows: Vec<String> },
    Viewport { rows: Vec<String> },
    Patch { rows: u32, ops: Vec<(u32, String)> },
    /// `hello` / `paused` frames are not valid in clip recordings; playback tolerates them.
    Noop,
}

#[derive(Clone, Debug)]
pub struct OmpCast {
    pub title: String,
    pub cols: u32,
    pub rows: u32,
    pub created_at: String,
    pub events: Vec<(u64, OmpFrame)>,
}

impl OmpCast {
    pub fn duration_ms(&self) -> u64 {
        self.events.last().map(|(at, _)| *at).unwrap_or(0)
    }

    pub fn open(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        let header_line = loop {
            match lines.next() {
                Some(l) if !l.trim().is_empty() => break l,
                Some(_) => continue,
                None => return Err("not an omp recording (empty file)".into()),
            }
        };
        let header: Value =
            serde_json::from_str(header_line).map_err(|e| format!("bad ompcast header: {e}"))?;
        if header.get("ompcast").and_then(Value::as_u64) != Some(FORMAT_VERSION) {
            return Err("not an omp recording (missing ompcast header)".into());
        }
        let cols = header
            .get("cols")
            .and_then(Value::as_u64)
            .ok_or_else(|| "ompcast header has no cols".to_string())?;
        let rows = header
            .get("rows")
            .and_then(Value::as_u64)
            .ok_or_else(|| "ompcast header has no rows".to_string())?;
        if cols > 2000 || rows > 1000 {
            return Err("ompcast dimensions are out of range".into());
        }
        let title = header
            .get("title")
            .and_then(Value::as_str)
            .ok_or_else(|| "ompcast header has no title".to_string())?
            .to_string();
        let created_at = header
            .get("createdAt")
            .and_then(Value::as_str)
            .ok_or_else(|| "ompcast header has no createdAt".to_string())?
            .to_string();
        let mut events = Vec::new();
        for (idx, line) in lines.enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let item: Value = serde_json::from_str(line)
                .map_err(|e| format!("malformed recording event on line {}: {e}", idx + 2))?;
            let arr = item
                .as_array()
                .ok_or_else(|| format!("malformed recording event on line {}", idx + 2))?;
            if arr.len() != 2 {
                return Err(format!("malformed recording event on line {}", idx + 2));
            }
            let at = arr[0]
                .as_u64()
                .or_else(|| {
                    arr[0]
                        .as_f64()
                        .filter(|v| v.is_finite() && *v >= 0.0)
                        .map(|v| v.round() as u64)
                })
                .ok_or_else(|| format!("invalid recording time on line {}", idx + 2))?;
            let frame = parse_frame(&arr[1])
                .map_err(|e| format!("malformed recording event on line {}: {e}", idx + 2))?;
            events.push((at, frame));
        }
        Ok(Self {
            title,
            cols: cols as u32,
            rows: rows as u32,
            created_at,
            events,
        })
    }
}

fn parse_frame(v: &Value) -> Result<OmpFrame, String> {
    let obj = v.as_object().ok_or_else(|| "frame is not an object".to_string())?;
    let t = obj.get("t").and_then(Value::as_str).unwrap_or("");
    let u32_field = |key: &str| -> Result<u32, String> {
        let n = obj
            .get(key)
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("frame `{t}` is missing `{key}`"))?;
        u32::try_from(n).map_err(|_| format!("frame `{t}` has an invalid `{key}`"))
    };
    let rows_field = || -> Result<Vec<String>, String> {
        let arr = obj
            .get("rows")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("frame `{t}` is missing rows"))?;
        let mut out = Vec::with_capacity(arr.len());
        for row in arr {
            out.push(
                row.as_str()
                    .ok_or_else(|| format!("frame `{t}` has a non-string row"))?
                    .to_string(),
            );
        }
        Ok(out)
    };
    match t {
        "reset" => Ok(OmpFrame::Reset),
        "resize" => Ok(OmpFrame::Resize {
            cols: u32_field("cols")?,
            rows: u32_field("rows")?,
        }),
        "history" => Ok(OmpFrame::History { rows: rows_field()? }),
        "viewport" => Ok(OmpFrame::Viewport { rows: rows_field()? }),
        "patch" => {
            let rows = u32_field("rows")?;
            let arr = obj
                .get("ops")
                .and_then(Value::as_array)
                .ok_or_else(|| "frame `patch` is missing ops".to_string())?;
            let mut ops = Vec::with_capacity(arr.len());
            for op in arr {
                let pair = op
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| "patch op is not [row, text]".to_string())?;
                let row = pair[0]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(|| "patch op has an invalid row".to_string())?;
                let text = pair[1]
                    .as_str()
                    .ok_or_else(|| "patch op has a non-string row".to_string())?
                    .to_string();
                ops.push((row, text));
            }
            Ok(OmpFrame::Patch { rows, ops })
        }
        "hello" | "paused" => Ok(OmpFrame::Noop),
        other => Err(format!("unknown frame type `{other}`")),
    }
}

/// Simulated terminal viewport, enough to play `.ompcast` files natively.
#[derive(Clone, Debug)]
pub struct TerminalState {
    pub cols: u32,
    pub rows: u32,
    pub viewport: Vec<String>,
}

impl TerminalState {
    pub fn new(cols: u32, rows: u32) -> Self {
        Self {
            cols,
            rows,
            viewport: Vec::new(),
        }
    }

    fn fit(&mut self, rows: u32) {
        self.viewport.resize(rows as usize, String::new());
    }

    pub fn apply(&mut self, frame: &OmpFrame) {
        match frame {
            OmpFrame::Reset => self.viewport.clear(),
            OmpFrame::Resize { cols, rows } => {
                self.cols = *cols;
                self.rows = *rows;
                self.fit(*rows);
            }
            OmpFrame::History { rows } => {
                let _ = rows.len();
            }
            OmpFrame::Noop => {}
            OmpFrame::Viewport { rows } => {
                self.viewport = rows.clone();
                self.fit(self.rows);
            }
            OmpFrame::Patch { rows, ops } => {
                self.rows = *rows;
                self.fit(*rows);
                for (idx, text) in ops {
                    if let Some(slot) = self.viewport.get_mut(*idx as usize) {
                        *slot = text.clone();
                    }
                }
            }
        }
    }

    pub fn rows_clamped(&self, max_rows: usize) -> Vec<String> {
        let mut out = self.viewport.clone();
        out.resize(self.rows as usize, String::new());
        if out.len() > max_rows {
            out.drain(0..out.len() - max_rows);
        }
        out
    }
}

/// Convert screenshot frames into a valid `.ompcast` file.
///
/// Frames are resized to a compact terminal grid and rendered with truecolor half-block cells.
/// Flat runs collapse to background-colored spaces, and subsequent frames become `patch` events
/// so mostly-static UI captures stay small enough to upload.
pub struct Encoder {
    path: std::path::PathBuf,
    writer: Option<BufWriter<File>>,
    title: String,
    cols: u32,
    rows: u32,
    prev_rows: Vec<String>,
    started: bool,
}

impl Encoder {
    pub fn create(path: &Path, title: &str) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        Ok(Self {
            path: path.to_path_buf(),
            writer: None,
            title: title.chars().take(TITLE_MAX).collect(),
            cols: 0,
            rows: 0,
            prev_rows: Vec::new(),
            started: false,
        })
    }

    fn start(&mut self, width: u32, height: u32) -> Result<(), String> {
        let aspect = (width.max(1) as f32) / (height.max(1) as f32);
        let mut cols = TARGET_COLS;
        let mut rows = ((cols as f32 / aspect) / 2.0).round().max(1.0) as u32;
        if rows > MAX_ROWS {
            rows = MAX_ROWS;
            cols = ((rows as f32 * 2.0 * aspect).round() as u32).clamp(24, MAX_COLS);
        } else if rows < 6 {
            rows = 6;
            cols = ((rows as f32 * 2.0 * aspect).round() as u32).clamp(24, MAX_COLS);
        }
        self.cols = cols.max(1);
        self.rows = rows.max(1);
        let file = File::create(&self.path)
            .map_err(|e| format!("create {}: {e}", self.path.display()))?;
        let mut writer = BufWriter::new(file);
        let header = json!({
            "ompcast": FORMAT_VERSION,
            "cols": self.cols,
            "rows": self.rows,
            "title": self.title,
            "createdAt": chrono::Utc::now().to_rfc3339(),
        });
        writeln!(writer, "{header}").map_err(|e| format!("write ompcast header: {e}"))?;
        self.writer = Some(writer);
        Ok(())
    }

    pub fn push_image(&mut self, at_ms: u64, img: &image::DynamicImage) -> Result<(), String> {
        if !self.started {
            self.start(img.width(), img.height())?;
            self.started = true;
        }
        let rgb = img.to_rgb8();
        let target = image::imageops::resize(
            &rgb,
            self.cols,
            self.rows * 2,
            image::imageops::FilterType::Triangle,
        );
        let rows = encode_rows(&target);
        let frame = if self.prev_rows.is_empty() {
            json!({"t": "viewport", "rows": rows})
        } else {
            let mut ops: Vec<Value> = Vec::new();
            for (i, row) in rows.iter().enumerate() {
                if self.prev_rows.get(i) != Some(row) {
                    ops.push(json!([i, row]));
                }
            }
            if ops.is_empty() {
                return Ok(());
            }
            if ops.len() > rows.len() / 2 {
                json!({"t": "viewport", "rows": rows})
            } else {
                json!({"t": "patch", "rows": rows.len(), "ops": ops})
            }
        };
        self.prev_rows = rows;
        let line = serde_json::to_string(&json!([at_ms, frame]))
            .map_err(|e| format!("encode ompcast event: {e}"))?;
        if let Some(writer) = self.writer.as_mut() {
            writeln!(writer, "{line}").map_err(|e| format!("write ompcast event: {e}"))?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), String> {
        if !self.started {
            return Err("recording captured no frames".into());
        }
        if let Some(mut writer) = self.writer.take() {
            writer.flush().map_err(|e| format!("flush ompcast: {e}"))?;
        }
        Ok(())
    }
}

fn encode_rows(img: &image::RgbImage) -> Vec<String> {
    let (cols, px_h) = img.dimensions();
    let rows = px_h / 2;
    let mut out = Vec::with_capacity(rows as usize);
    for r in 0..rows {
        let y_top = r * 2;
        let y_bot = y_top + 1;
        let mut s = String::new();
        let mut fg: Option<[u8; 3]> = None;
        let mut bg: Option<[u8; 3]> = None;
        let mut c = 0;
        while c < cols {
            let top = img.get_pixel(c, y_top).0;
            let bot = img.get_pixel(c, y_bot).0;
            let mut run = 1u32;
            while c + run < cols {
                let t2 = img.get_pixel(c + run, y_top).0;
                let b2 = img.get_pixel(c + run, y_bot).0;
                if t2 != top || b2 != bot {
                    break;
                }
                run += 1;
            }
            if top == bot {
                if bg != Some(top) {
                    s.push_str(&format!("\x1b[48;2;{};{};{}m", top[0], top[1], top[2]));
                    bg = Some(top);
                }
                for _ in 0..run {
                    s.push(' ');
                }
            } else {
                match (fg, bg) {
                    (Some(f), Some(b)) if f == top && b == bot => {}
                    (Some(_), Some(_)) if fg == Some(top) => {
                        s.push_str(&format!("\x1b[48;2;{};{};{}m", bot[0], bot[1], bot[2]));
                    }
                    (Some(_), Some(_)) if bg == Some(bot) => {
                        s.push_str(&format!("\x1b[38;2;{};{};{}m", top[0], top[1], top[2]));
                    }
                    _ => {
                        s.push_str(&format!(
                            "\x1b[38;2;{};{};{};48;2;{};{};{}m",
                            top[0], top[1], top[2], bot[0], bot[1], bot[2]
                        ));
                    }
                }
                fg = Some(top);
                bg = Some(bot);
                for _ in 0..run {
                    s.push('\u{2580}');
                }
            }
            c += run;
        }
        s.push_str("\x1b[0m");
        out.push(s);
    }
    out
}

// ---------------------------------------------------------------------------
// ANSI SGR parsing for the native player
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnsiStyle {
    pub fg: Option<Rgb>,
    pub bg: Option<Rgb>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub dim: bool,
    pub reverse: bool,
}

#[derive(Clone, Debug)]
pub struct AnsiSpan {
    pub text: String,
    pub style: AnsiStyle,
}

const ANSI_16: [Rgb; 16] = [
    Rgb::new(0, 0, 0),
    Rgb::new(205, 49, 49),
    Rgb::new(13, 188, 121),
    Rgb::new(229, 229, 16),
    Rgb::new(36, 114, 200),
    Rgb::new(188, 63, 188),
    Rgb::new(17, 168, 205),
    Rgb::new(229, 229, 229),
    Rgb::new(102, 102, 102),
    Rgb::new(241, 76, 76),
    Rgb::new(35, 209, 139),
    Rgb::new(245, 245, 67),
    Rgb::new(59, 142, 234),
    Rgb::new(214, 112, 214),
    Rgb::new(41, 184, 219),
    Rgb::new(255, 255, 255),
];

fn xterm_256(n: u8) -> Rgb {
    if n < 16 {
        return ANSI_16[n as usize];
    }
    if n < 232 {
        let idx = n - 16;
        let steps = [0u8, 95, 135, 175, 215, 255];
        let r = steps[(idx / 36) as usize];
        let g = steps[((idx / 6) % 6) as usize];
        let b = steps[(idx % 6) as usize];
        return Rgb::new(r, g, b);
    }
    let v = 8 + (n - 232) * 10;
    Rgb::new(v, v, v)
}

fn apply_sgr(style: &mut AnsiStyle, params_text: &str) {
    let params: Vec<i32> = if params_text.trim().is_empty() {
        vec![0]
    } else {
        params_text
            .split(';')
            .map(|p| p.trim().parse::<i32>().unwrap_or(0))
            .collect()
    };
    let mut i = 0;
    while i < params.len() {
        let p = params[i];
        match p {
            0 => *style = AnsiStyle::default(),
            1 => style.bold = true,
            2 => style.dim = true,
            3 => style.italic = true,
            4 => style.underline = true,
            7 => style.reverse = true,
            22 => {
                style.bold = false;
                style.dim = false;
            }
            23 => style.italic = false,
            24 => style.underline = false,
            27 => style.reverse = false,
            30..=37 => style.fg = Some(ANSI_16[(p - 30) as usize]),
            39 => style.fg = None,
            40..=47 => style.bg = Some(ANSI_16[(p - 40) as usize]),
            49 => style.bg = None,
            90..=97 => style.fg = Some(ANSI_16[(p - 90 + 8) as usize]),
            100..=107 => style.bg = Some(ANSI_16[(p - 100 + 8) as usize]),
            38 | 48 => {
                let is_fg = p == 38;
                if i + 1 < params.len() && params[i + 1] == 5 && i + 2 < params.len() {
                    let color = xterm_256(params[i + 2].clamp(0, 255) as u8);
                    if is_fg {
                        style.fg = Some(color);
                    } else {
                        style.bg = Some(color);
                    }
                    i += 2;
                } else if i + 1 < params.len() && params[i + 1] == 2 && i + 4 < params.len() {
                    let color = Rgb::new(
                        params[i + 2].clamp(0, 255) as u8,
                        params[i + 3].clamp(0, 255) as u8,
                        params[i + 4].clamp(0, 255) as u8,
                    );
                    if is_fg {
                        style.fg = Some(color);
                    } else {
                        style.bg = Some(color);
                    }
                    i += 4;
                }
            }
            _ => {}
        }
        i += 1;
    }
}

pub fn parse_ansi_line(line: &str) -> Vec<AnsiSpan> {
    let bytes = line.as_bytes();
    let mut spans: Vec<AnsiSpan> = Vec::new();
    let mut style = AnsiStyle::default();
    let mut text_start = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] != 0x1b {
            i += 1;
            continue;
        }
        flush_span(line, text_start, i, &style, &mut spans);
        let start = i;
        i += 1;
        if i >= bytes.len() {
            break;
        }
        match bytes[i] {
            b'[' => {
                i += 1;
                let param_start = i;
                while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                    i += 1;
                }
                if i < bytes.len() {
                    if bytes[i] == b'm' {
                        let params = &line[param_start..i];
                        apply_sgr(&mut style, params);
                    }
                    i += 1;
                }
            }
            b']' => {
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == 0x07 {
                        i += 1;
                        break;
                    }
                    if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                        i += 2;
                        break;
                    }
                    i += 1;
                }
            }
            b'(' | b')' | b'#' => {
                i = (i + 2).min(bytes.len());
            }
            _ => {
                i += 1;
            }
        }
        text_start = i;
        // If an escape was malformed, avoid slicing through a non-ASCII boundary.
        if text_start > bytes.len() || !line.is_char_boundary(text_start) {
            text_start = start.min(bytes.len());
        }
    }
    flush_span(line, text_start, bytes.len(), &style, &mut spans);
    spans
}

fn flush_span(
    line: &str,
    start: usize,
    end: usize,
    style: &AnsiStyle,
    spans: &mut Vec<AnsiSpan>,
) {
    if end <= start {
        return;
    }
    let text = &line[start..end];
    if text.is_empty() {
        return;
    }
    if let Some(last) = spans.last_mut() {
        if last.style == *style {
            last.text.push_str(text);
            return;
        }
    }
    spans.push(AnsiSpan {
        text: text.to_string(),
        style: style.clone(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoder_emits_valid_viewport_and_patch() {
        let dir = std::env::temp_dir().join(format!("nyx-ompcast-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("sample.ompcast");
        let mut enc = Encoder::create(&path, "Test").unwrap();
        let img1 = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(16, 10, |x, y| {
            image::Rgb([(x * 15) as u8, (y * 24) as u8, 20])
        }));
        let img2 = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(16, 10, |x, _y| {
            image::Rgb([(x * 15) as u8, 255, 20])
        }));
        enc.push_image(0, &img1).unwrap();
        enc.push_image(125, &img1).unwrap();
        enc.push_image(250, &img2).unwrap();
        enc.finish().unwrap();

        let cast = OmpCast::open(&path).unwrap();
        assert_eq!(cast.title, "Test");
        assert_eq!((cast.cols, cast.rows), (120, 38));
        assert_eq!(cast.events.len(), 2);
        assert!(matches!(cast.events[0].1, OmpFrame::Viewport { .. }));
        assert!(matches!(cast.events[1].1, OmpFrame::Viewport { .. } | OmpFrame::Patch { .. }));
        let mut state = TerminalState::new(cast.cols, cast.rows);
        for (_, frame) in &cast.events {
            state.apply(frame);
        }
        assert_eq!(state.viewport.len(), cast.rows as usize);
        assert!(state.viewport.iter().any(|r| r.contains('\u{2580}') || r.contains(' ')));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_ansi_colors_and_rejects_bad_headers() {
        let spans = parse_ansi_line("a\x1b[38;2;10;20;30;48;2;1;2;3mB\x1b[0mC");
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[1].text, "B");
        assert_eq!(spans[1].style.fg, Some(Rgb::new(10, 20, 30)));
        assert_eq!(spans[1].style.bg, Some(Rgb::new(1, 2, 3)));
        assert_eq!(spans[2].style, AnsiStyle::default());
        assert!(OmpCast::parse("{\"ompcast\":1,\"cols\":80,\"rows\":24}").is_err());
        assert!(OmpCast::parse("not json").is_err());
    }
}
