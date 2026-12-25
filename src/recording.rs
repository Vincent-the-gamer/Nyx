//! Native screen recording for Nyx.
//!
//! Frames come from egui's own viewport screenshot callback, so recording works with the wgpu
//! renderer and does not depend on OS capture APIs. Each capture is JPEG-compressed and appended to
//! a single `.nyxcast` file:
//!
//! ```text
//! {"nyxcast":1,"width":1280,"height":800,"createdAt":"...","title":"Nyx"}
//! <u32 at_ms LE><u32 jpeg_len LE><jpeg bytes>...
//! ```
//!
//! The player reads only frame offsets when a file is opened and decodes one JPEG at a time while
//! playing, so playback stays cheap for long captures.

use crate::i18n::{tr, Lang};
use crate::theme::{self, alpha, Palette};
use crate::widgets::{self, button, button_icon, icon_button, paint_icon, ButtonKind, Icon};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Margin, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, TextureOptions, Vec2,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

const MAX_WIDTH: u32 = 1280;
const CAPTURE_INTERVAL: Duration = Duration::from_millis(125); // 8 fps
const JPEG_QUALITY: u8 = 82;
const FORMAT_VERSION: u64 = 1;

fn recordings_dir() -> PathBuf {
    crate::config::nyx_dir().join("recordings")
}

fn human_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn fmt_clock(ms: f64) -> String {
    let total = (ms / 1000.0).max(0.0).round() as u64;
    format!("{:02}:{:02}", total / 60, total % 60)
}

fn fmt_file_time(t: SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(t)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

struct RawFrame {
    at_ms: u64,
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

type FrameSender = Arc<Mutex<Option<Sender<RawFrame>>>>;

struct RecorderWriter {
    tx: FrameSender,
    handle: Option<JoinHandle<Result<PathBuf, String>>>,
}

impl RecorderWriter {
    fn finish(mut self) -> Result<PathBuf, String> {
        // Pending screenshot callbacks hold only this slot, never the sender itself. Clearing the
        // slot lets the writer thread observe EOF immediately even if a capture is still in flight.
        self.tx.lock().unwrap().take();
        match self.handle.take() {
            Some(handle) => handle
                .join()
                .map_err(|_| "recording writer thread panicked".to_string())?,
            None => Err("recording writer was not running".into()),
        }
    }
}

fn encode_jpeg(frame: RawFrame) -> Result<(u32, u32, Vec<u8>), String> {
    let mut img = image::RgbaImage::from_raw(
        frame.width as u32,
        frame.height as u32,
        frame.rgba,
    )
    .ok_or_else(|| "invalid screenshot buffer".to_string())?;
    if img.width() > MAX_WIDTH {
        let h = ((img.height() as f32) * (MAX_WIDTH as f32 / img.width() as f32)).round().max(1.0) as u32;
        img = image::imageops::resize(&img, MAX_WIDTH, h, image::imageops::FilterType::Triangle);
    }
    // JPEG has no alpha channel; convert the premultiplied-free UI capture to RGB8 first.
    let rgb = image::DynamicImage::ImageRgba8(img).into_rgb8();
    let w = rgb.width();
    let h = rgb.height();
    let mut jpeg = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY);
    enc.encode(rgb.as_raw(), w, h, image::ExtendedColorType::Rgb8)
        .map_err(|e| format!("encode frame: {e}"))?;
    Ok((w, h, jpeg))
}

fn writer_thread(
    rx: mpsc::Receiver<RawFrame>,
    path: PathBuf,
    title: String,
) -> Result<PathBuf, String> {
    use std::io::Write;
    let mut file: Option<fs::File> = None;
    for frame in rx {
        let at_ms = frame.at_ms;
        let (w, h, jpeg) = encode_jpeg(frame)?;
        if file.is_none() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            let mut f = fs::File::create(&path).map_err(|e| format!("create {}: {e}", path.display()))?;
            let header = serde_json::json!({
                "nyxcast": FORMAT_VERSION,
                "width": w,
                "height": h,
                "createdAt": chrono::Utc::now().to_rfc3339(),
                "title": title,
            });
            writeln!(f, "{header}").map_err(|e| format!("write header: {e}"))?;
            file = Some(f);
        }
        let f = file.as_mut().unwrap();
        f.write_all(&(at_ms.min(u32::MAX as u64) as u32).to_le_bytes())
            .map_err(|e| format!("write frame time: {e}"))?;
        f.write_all(&(jpeg.len().min(u32::MAX as usize) as u32).to_le_bytes())
            .map_err(|e| format!("write frame size: {e}"))?;
        f.write_all(&jpeg).map_err(|e| format!("write frame: {e}"))?;
    }
    let Some(mut file) = file else {
        return Err("recording captured no frames".into());
    };
    file.flush().map_err(|e| format!("flush recording: {e}"))?;
    Ok(path)
}

struct FrameMeta {
    at_ms: u64,
    offset: usize,
    len: usize,
}

struct Player {
    title: String,
    width: u32,
    height: u32,
    bytes: Vec<u8>,
    frames: Vec<FrameMeta>,
    duration_ms: u64,
    index: usize,
    position_ms: f64,
    playing: bool,
    speed: f32,
    last_tick: Instant,
    texture: Option<egui::TextureHandle>,
    decode_seq: u64,
    error: Option<String>,
}

impl Player {
    fn open(path: &Path) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| format!("read recording: {e}"))?;
        let nl = bytes
            .iter()
            .position(|&b| b == b'\n')
            .ok_or_else(|| "not a Nyx recording (missing header)".to_string())?;
        let header: serde_json::Value =
            serde_json::from_slice(&bytes[..nl]).map_err(|e| format!("bad recording header: {e}"))?;
        if header.get("nyxcast").and_then(|v| v.as_u64()) != Some(FORMAT_VERSION) {
            return Err("unsupported recording version".into());
        }
        let width = header.get("width").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let height = header.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        if width == 0 || height == 0 {
            return Err("recording has no frame dimensions".into());
        }
        let title = header
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Nyx recording")
            .to_string();
        let mut frames = Vec::new();
        let mut pos = nl + 1;
        while pos + 8 <= bytes.len() {
            let at_ms = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as u64;
            let len = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
            pos += 8;
            if len == 0 || pos + len > bytes.len() {
                break;
            }
            frames.push(FrameMeta { at_ms, offset: pos, len });
            pos += len;
        }
        if frames.is_empty() {
            return Err("recording has no frames".into());
        }
        let duration_ms = frames.last().map(|f| f.at_ms).unwrap_or(0);
        Ok(Self {
            title,
            width,
            height,
            bytes,
            frames,
            duration_ms,
            index: 0,
            position_ms: 0.0,
            playing: false,
            speed: 1.0,
            last_tick: Instant::now(),
            texture: None,
            decode_seq: 0,
            error: None,
        })
    }

    fn decode_index(&mut self, ctx: &egui::Context, index: usize) {
        let Some(meta) = self.frames.get(index) else { return };
        let data = &self.bytes[meta.offset..meta.offset + meta.len];
        match image::load_from_memory_with_format(data, image::ImageFormat::Jpeg) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
                self.decode_seq = self.decode_seq.wrapping_add(1);
                self.texture = Some(ctx.load_texture(
                    format!("nyx-recording-frame-{}", self.decode_seq),
                    color,
                    TextureOptions::LINEAR,
                ));
                self.width = w;
                self.height = h;
                self.index = index;
                self.error = None;
            }
            Err(e) => {
                self.error = Some(format!("decode recording frame: {e}"));
            }
        }
    }

    fn seek_ms(&mut self, ctx: &egui::Context, ms: f64) {
        self.position_ms = ms.clamp(0.0, self.duration_ms as f64);
        self.last_tick = Instant::now();
        let target = self
            .frames
            .partition_point(|f| f.at_ms as f64 <= self.position_ms)
            .saturating_sub(1);
        if target != self.index || self.texture.is_none() {
            self.decode_index(ctx, target);
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        if !self.playing {
            return;
        }
        let now = Instant::now();
        let dt = now.saturating_duration_since(self.last_tick).as_secs_f64() * 1000.0 * self.speed as f64;
        self.last_tick = now;
        self.position_ms += dt.max(0.0);
        if self.position_ms >= self.duration_ms as f64 {
            self.position_ms = self.duration_ms as f64;
            self.playing = false;
        }
        let target = self
            .frames
            .partition_point(|f| f.at_ms as f64 <= self.position_ms)
            .saturating_sub(1);
        if target != self.index {
            self.decode_index(ctx, target);
        }
    }
}

struct RecordingEntry {
    path: PathBuf,
    title: String,
    size: u64,
    modified: SystemTime,
}

fn read_recording_title(path: &Path) -> String {
    use std::io::{BufRead, BufReader};
    let fallback = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Recording".into());
    let Ok(file) = fs::File::open(path) else { return fallback };
    let mut line = String::new();
    if BufReader::new(file).read_line(&mut line).is_err() {
        return fallback;
    }
    serde_json::from_str::<serde_json::Value>(line.trim())
        .ok()
        .and_then(|v| v.get("title").and_then(|t| t.as_str()).map(str::to_string))
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(fallback)
}

fn scan_recordings() -> Vec<RecordingEntry> {
    let mut out = Vec::new();
    let Ok(read) = fs::read_dir(recordings_dir()) else { return out };
    for entry in read.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("nyxcast") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        out.push(RecordingEntry {
            title: read_recording_title(&path),
            size: meta.len(),
            modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            path,
        });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out
}

pub enum RecordingEvent {
    None,
    Stop,
    OpenRecording(PathBuf),
    ClosePlayer,
    CloseLibrary,
}

pub struct RecordingController {
    active: bool,
    started: Option<Instant>,
    next_capture: Instant,
    writer: Option<RecorderWriter>,
    path: Option<PathBuf>,
    error: Option<String>,
    player: Option<Player>,
    library_open: bool,
    library_entries: Vec<RecordingEntry>,
    library_error: Option<String>,
}

impl Default for RecordingController {
    fn default() -> Self {
        Self {
            active: false,
            started: None,
            next_capture: Instant::now(),
            writer: None,
            path: None,
            error: None,
            player: None,
            library_open: false,
            library_entries: Vec::new(),
            library_error: None,
        }
    }
}

impl RecordingController {
    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn start(&mut self, title: String) {
        if self.active {
            return;
        }
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
        let path = recordings_dir().join(format!("{stamp}.nyxcast"));
        let (tx, rx) = mpsc::channel::<RawFrame>();
        let thread_path = path.clone();
        let handle = std::thread::spawn(move || writer_thread(rx, thread_path, title));
        self.writer = Some(RecorderWriter {
            tx: Arc::new(Mutex::new(Some(tx))),
            handle: Some(handle),
        });
        self.active = true;
        self.started = Some(Instant::now());
        self.next_capture = Instant::now();
        self.path = Some(path);
        self.error = None;
        self.library_open = false;
    }

    pub fn stop(&mut self) -> Result<PathBuf, String> {
        self.active = false;
        let Some(writer) = self.writer.take() else {
            return Err("not recording".into());
        };
        match writer.finish() {
            Ok(path) => {
                self.path = Some(path.clone());
                Ok(path)
            }
            Err(e) => {
                self.error = Some(e.clone());
                Err(e)
            }
        }
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        if self.active && Instant::now() >= self.next_capture {
            if let Some(writer) = &self.writer {
                let tx_slot = writer.tx.clone();
                let now = Instant::now();
                self.next_capture = now + CAPTURE_INTERVAL;
                let start = self.started.unwrap_or(now);
                let repaint_ctx = ctx.clone();
                ctx.request_screenshot(move |image| {
                    let [w, h] = image.resolution();
                    let raw = RawFrame {
                        at_ms: start.elapsed().as_millis() as u64,
                        width: w,
                        height: h,
                        rgba: image.as_raw().to_vec(),
                    };
                    if let Some(tx) = tx_slot.lock().unwrap().as_ref() {
                        let _ = tx.send(raw);
                    }
                    repaint_ctx.request_repaint();
                });
            }
        }
        if let Some(player) = self.player.as_mut() {
            player.tick(ctx);
            if player.playing {
                ctx.request_repaint_after(Duration::from_millis(33));
            }
        }
    }

    pub fn open_player(&mut self, ctx: &egui::Context, path: &Path) -> Result<(), String> {
        let mut player = Player::open(path)?;
        player.decode_index(ctx, 0);
        self.player = Some(player);
        self.library_open = false;
        Ok(())
    }

    pub fn open_library(&mut self) {
        self.library_entries = scan_recordings();
        self.library_error = if self.library_entries.is_empty() {
            Some("No recordings yet. Start one from the Session menu or type /record.".into())
        } else {
            None
        };
        self.library_open = true;
    }

    pub fn close_player(&mut self) {
        self.player = None;
    }

    pub fn close_library(&mut self) {
        self.library_open = false;
    }

    pub fn render(&mut self, ctx: &egui::Context, pal: &Palette, lang: Lang) -> RecordingEvent {
        let mut event = RecordingEvent::None;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.player.is_some() {
                event = RecordingEvent::ClosePlayer;
            } else if self.library_open {
                event = RecordingEvent::CloseLibrary;
            }
        }

        if self.library_open && self.player.is_none() {
            let screen = ctx.content_rect();
            let modal_w = (screen.width() - 100.0).clamp(380.0, 760.0);
            let modal_h = (screen.height() - 180.0).clamp(260.0, 620.0);
            egui::Area::new(egui::Id::unique("nyx-recording-library-dim"))
                .order(egui::Order::Middle)
                .fixed_pos(screen.min)
                .show(ctx, |ui| {
                    let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                    ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(150));
                    if resp.clicked() {
                        event = RecordingEvent::CloseLibrary;
                    }
                });
            egui::Area::new(egui::Id::unique("nyx-recording-library"))
                .order(egui::Order::Foreground)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    theme::popup_frame(pal).show(ui, |ui| {
                        ui.set_width(modal_w - 28.0);
                        ui.horizontal(|ui| {
                            paint_icon(ui.painter(), Rect::from_min_size(ui.cursor().min, Vec2::splat(18.0)), Icon::Broadcast, pal.accent2);
                            ui.add_space(22.0);
                            ui.add(egui::Label::new(RichText::new(tr(lang, "Recordings", "录制", "錄製")).font(pal.display(18.0)).color(pal.text)));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, Icon::X, false, true, tr(lang, "Close", "关闭", "關閉")).clicked() {
                                    event = RecordingEvent::CloseLibrary;
                                }
                            });
                        });
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(RichText::new(recordings_dir().to_string_lossy().to_string()).font(pal.mono(10.4)).color(pal.dim)).truncate());
                        ui.add_space(8.0);
                        if let Some(err) = self.library_error.clone() {
                            ui.add(egui::Label::new(RichText::new(err).size(12.0).color(pal.muted)));
                        }
                        ScrollArea::vertical().id_salt("nyx-recording-library-scroll").max_height(modal_h - 90.0).auto_shrink([false, false]).show(ui, |ui| {
                            let count = self.library_entries.len();
                            for i in 0..count {
                                let entry = &self.library_entries[i];
                                let row = egui::Frame::new()
                                    .fill(Color32::from_rgb(17, 16, 27))
                                    .stroke(Stroke::new(1.0, pal.line))
                                    .corner_radius(CornerRadius::same(11))
                                    .inner_margin(Margin::symmetric(12, 9));
                                let mut open = false;
                                row.show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.add(egui::Label::new(RichText::new(&entry.title).size(13.0).color(pal.text)).truncate());
                                            ui.add(egui::Label::new(RichText::new(format!("{} · {}", human_size(entry.size), fmt_file_time(entry.modified))).font(pal.mono(10.0)).color(pal.dim)));
                                        });
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if button(ui, tr(lang, "Play", "播放", "播放"), ButtonKind::Primary, true).clicked() {
                                                open = true;
                                            }
                                        });
                                    });
                                });
                                if open {
                                    event = RecordingEvent::OpenRecording(entry.path.clone());
                                }
                                ui.add_space(6.0);
                            }
                        });
                    });
                });
        }

        if let Some(player) = self.player.as_mut() {
            let screen = ctx.content_rect();
            let modal_w = (screen.width() - 120.0).clamp(420.0, 1060.0);
            let max_img_h = (screen.height() - 300.0).clamp(180.0, 620.0);
            let mut close = false;
            let mut seek: Option<f64> = None;
            let mut toggle_play = false;
            let mut restart = false;
            let mut speed: Option<f32> = None;
            egui::Area::new(egui::Id::unique("nyx-recording-player-dim"))
                .order(egui::Order::Middle)
                .fixed_pos(screen.min)
                .show(ctx, |ui| {
                    let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                    ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(160));
                    if resp.clicked() {
                        close = true;
                    }
                });
            egui::Area::new(egui::Id::unique("nyx-recording-player"))
                .order(egui::Order::Foreground)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    theme::popup_frame(pal).show(ui, |ui| {
                        ui.set_width(modal_w - 28.0);
                        ui.horizontal(|ui| {
                            paint_icon(ui.painter(), Rect::from_min_size(ui.cursor().min, Vec2::splat(18.0)), Icon::Broadcast, pal.red);
                            ui.add_space(22.0);
                            ui.add(egui::Label::new(RichText::new(&player.title).font(pal.display(17.0)).color(pal.text)).truncate());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, Icon::X, false, true, tr(lang, "Close", "关闭", "關閉")).clicked() {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        let avail_w = ui.available_width();
                        let aspect = if player.height > 0 { player.width as f32 / player.height as f32 } else { 16.0 / 9.0 };
                        let img_size = if avail_w / max_img_h > aspect {
                            Vec2::new(max_img_h * aspect, max_img_h)
                        } else {
                            Vec2::new(avail_w, (avail_w / aspect).min(max_img_h))
                        };
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, img_size.y.max(120.0)), Sense::hover());
                        let img_rect = Rect::from_center_size(rect.center(), img_size);
                        ui.painter().rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(6, 6, 10));
                        if let Some(tex) = &player.texture {
                            ui.painter().image(tex.id(), img_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                        } else {
                            ui.painter().circle_filled(rect.center(), 5.0, pal.red);
                        }
                        if let Some(err) = &player.error {
                            ui.add_space(4.0);
                            ui.add(egui::Label::new(RichText::new(err).size(11.4).color(pal.red)));
                        }
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let play_label = if player.playing {
                                tr(lang, "Pause", "暂停", "暫停")
                            } else {
                                tr(lang, "Play", "播放", "播放")
                            };
                            if button_icon(ui, Some(if player.playing { Icon::Stop } else { Icon::ArrowRight }), play_label, ButtonKind::Primary, true).clicked() {
                                toggle_play = true;
                            }
                            if icon_button(ui, Icon::Refresh, false, true, tr(lang, "Restart", "重新开始", "重新開始")).clicked() {
                                restart = true;
                            }
                            ui.add_space(4.0);
                            ui.add(egui::Label::new(RichText::new(format!("{} / {}", fmt_clock(player.position_ms), fmt_clock(player.duration_ms as f64))).font(pal.mono(10.8)).color(pal.muted)));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                for s in [2.0f32, 1.0, 0.5] {
                                    let label = if s == 1.0 { "1×".to_string() } else { format!("{s}×") };
                                    let active = (player.speed - s).abs() < 0.01;
                                    if widgets::button(ui, &label, if active { ButtonKind::Primary } else { ButtonKind::Ghost }, true).clicked() {
                                        speed = Some(s);
                                    }
                                }
                            });
                        });
                        let duration = player.duration_ms.max(1) as f64;
                        let mut pos = player.position_ms;
                        ui.spacing_mut().slider_width = (ui.available_width() - 12.0).max(120.0);
                        if ui.add(egui::Slider::new(&mut pos, 0.0..=duration).show_value(false)).changed() {
                            seek = Some(pos);
                        }
                    });
                });
            if close {
                event = RecordingEvent::ClosePlayer;
            } else if let Some(s) = speed {
                player.speed = s;
            } else if restart {
                player.playing = true;
                player.seek_ms(ctx, 0.0);
                ctx.request_repaint();
            } else if let Some(ms) = seek {
                player.seek_ms(ctx, ms);
            } else if toggle_play {
                player.playing = !player.playing;
                if player.position_ms >= player.duration_ms as f64 {
                    player.seek_ms(ctx, 0.0);
                    player.playing = true;
                }
                player.last_tick = Instant::now();
                ctx.request_repaint();
            }
        }

        if self.active {
            let elapsed = self.started.map(|s| s.elapsed().as_millis() as f64).unwrap_or(0.0);
            egui::Area::new(egui::Id::unique("nyx-recording-pill"))
                .order(egui::Order::Tooltip)
                .anchor(Align2::CENTER_TOP, Vec2::new(0.0, crate::window_chrome::TITLEBAR_H + 10.0))
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(30, 10, 16, 240))
                        .stroke(Stroke::new(1.0, alpha(pal.red, 150)))
                        .corner_radius(CornerRadius::same(19))
                        .inner_margin(Margin::symmetric(12, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.painter().circle_filled(ui.cursor().min + Vec2::new(5.0, 10.0), 4.0, pal.red);
                                ui.add_space(14.0);
                                ui.add(egui::Label::new(RichText::new(format!("REC {}", fmt_clock(elapsed))).font(pal.mono(10.8)).color(pal.text)));
                                if widgets::button(ui, tr(lang, "Stop", "停止", "停止"), ButtonKind::Danger, true).clicked() {
                                    event = RecordingEvent::Stop;
                                }
                            });
                        });
                });
        }

        event
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_reads_nyxcast_frames() {
        let dir = std::env::temp_dir().join(format!("nyx-rec-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("sample.nyxcast");
        let (tx, rx) = mpsc::channel();
        let thread_path = path.clone();
        let handle = std::thread::spawn(move || writer_thread(rx, thread_path, "Test".into()));
        for (i, at) in [0u64, 125u64].into_iter().enumerate() {
            let mut rgba = vec![0u8; 4 * 3 * 4];
            rgba[i] = 255;
            tx.send(RawFrame { at_ms: at, width: 4, height: 3, rgba }).unwrap();
        }
        drop(tx);
        let out = handle.join().unwrap().unwrap();
        assert_eq!(out, path);
        let player = Player::open(&out).unwrap();
        assert_eq!(player.title, "Test");
        assert_eq!((player.width, player.height), (4, 3));
        assert_eq!(player.frames.len(), 2);
        assert_eq!(player.duration_ms, 125);
        let _ = fs::remove_dir_all(&dir);
    }
}

