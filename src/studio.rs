//! RustyWallpaper studio — the window the user opens to pick a wallpaper.
//!
//! Built on the same stack as rustyfiles' own windows (gpui-kit 1.0 + gpui-component 1.0 on
//! gelenmedya's GPUI fork), so the palette, the title bar and the controls match what
//! rustyfiles draws. It never draws the wallpaper itself: it starts
//! `rustywallpaper-engine.exe` (beside it) with `--apply`, and lists the videos in
//! `%LOCALAPPDATA%\RustyWallpaper\library`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
#[allow(dead_code)]
mod fit;
mod glass;
mod hotkey;
mod media_jobs;
mod palette;
#[allow(dead_code)]
mod state;
mod tray;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Theme, ThemeMode, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use fit::Fit;
use glass::{Glass, Poll};
use palette::Palette;

const VIDEO_EXTS: &[&str] = &["mp4", "webm", "mkv", "mov", "m4v", "avi", "wmv"];
const FITS: [Fit; 4] = [Fit::Fill, Fit::Fit, Fit::Stretch, Fit::Center];

fn library_dir() -> PathBuf {
    let dir = state::dir().join("library");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn scan_library() -> Vec<PathBuf> {
    let mut videos: Vec<PathBuf> = std::fs::read_dir(library_dir())
        .map(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.is_file()
                        && p.extension()
                            .and_then(|e| e.to_str())
                            .map(|e| VIDEO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
                            .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    videos.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()));
    videos
}

fn open_folder(path: &Path) {
    let _ = Command::new("explorer.exe").arg(path).spawn();
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// How the window looks: rustyfiles' palette, the material behind it and, when its backdrop
/// is `glass`, the HyperGlass look numbers its settings carry.
#[derive(Clone, Copy)]
struct Look {
    palette: Palette,
    material: WindowBackgroundAppearance,
    glass: bool,
    hg: [u8; 5],
    hg_freeze: bool,
    surface: u8,
}

/// The studio's own settings (`%LOCALAPPDATA%\RustyWallpaper\settings.json`), handed to the
/// engine on Apply: LiteWallpaper's speed, transition, fps cap and pause rules.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Settings {
    #[serde(default = "one")]
    speed: f64,
    #[serde(default = "half_second")]
    transition_ms: u64,
    /// "fade" (engine crossfade) or "circle" (hyprpaper's circle reveal)
    #[serde(default = "fade")]
    transition: String,
    #[serde(default)]
    max_fps: Option<u32>,
    #[serde(default)]
    pause_apps: Vec<String>,
    #[serde(default = "yes")]
    pause_fullscreen: bool,
}

fn one() -> f64 {
    1.0
}
fn half_second() -> u64 {
    500
}
fn fade() -> String {
    "circle".into()
}
fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            speed: 1.0,
            transition_ms: 500,
            transition: "circle".into(),
            max_fps: None,
            pause_apps: Vec::new(),
            pause_fullscreen: true,
        }
    }
}

fn load_settings() -> Settings {
    std::fs::read_to_string(state::dir().join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save_settings(s: &Settings) {
    let dir = state::dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(t) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(dir.join("settings.json"), t);
    }
}

/// The runtime's `PlaybackSettings` document, built from the studio's settings: the runtime
/// replaces all of its settings with this document on every Apply.
fn engine_settings(s: &Settings) -> serde_json::Value {
    serde_json::json!({
        "speed": s.speed,
        "fps_cap": s.max_fps.unwrap_or(0),
        "visual": {"brightness": 0, "contrast": 0, "saturation": 0, "hue": 0, "sharpness": 0},
        "behavior": {
            "fullscreen": if s.pause_fullscreen { "pause" } else { "keep" },
            "focus": "keep",
            "covered": "keep",
            "power": "reduce",
            "hotkeys": false,
            "transition_ms": s.transition_ms,
            "transition": s.transition,
            "pause_apps": s.pause_apps,
            "adaptive_mode": "auto",
        },
        "audio": {"muted": true, "volume": 50, "auto_mute_other_audio": true, "auto_mute_fullscreen": true},
    })
}

/// The frame-0 poster the runtime requires for a video, made with the vendored LiteWallpaper
/// codec path (`make_preview`: Media Foundation frame 0 → PNG, at most 1280×720).
fn poster_path(video: &Path) -> PathBuf {
    let stem = video
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "wallpaper".into());
    state::dir().join("posters").join(format!("{stem}.png"))
}

fn poster_for(video: &Path) -> Result<String, String> {
    let dir = state::dir().join("posters");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let poster = poster_path(video);
    let fresh = |poster: &Path| -> bool {
        match (poster.metadata(), video.metadata()) {
            (Ok(p), Ok(v)) => match (p.modified(), v.modified()) {
                (Ok(pm), Ok(vm)) => pm >= vm && p.len() > 0,
                _ => p.len() > 0,
            },
            _ => false,
        }
    };
    if !fresh(&poster) {
        media_jobs::make_preview(video, &poster).map_err(|e| e.to_string())?;
    }
    Ok(poster.to_string_lossy().into_owned())
}

struct Studio {
    look: Look,
    settings: Settings,
    /// set by the tray's Quit: the window close is then allowed to go through
    quitting: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// focus for the wallpaper selector's key handling
    focus: FocusHandle,
    /// the selector overlay is up (hotkey or picker)
    selector: bool,
    /// highlighted tile in the selector
    cursor: usize,
    p: Palette,
    glass: Glass,
    glass_started: bool,
    glass_shown: bool,
    videos: Vec<PathBuf>,
    selected: Option<usize>,
    fit: Fit,
    playing: Option<engine::Now>,
    note: Option<String>,
}

impl Studio {
    fn new(look: Look, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // the status poll: state.json is written by the engine, not by this process
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(1200)).await;
            let now = cx.background_executor().spawn(async { engine::status() }).await;
            let alive = this.update(cx, |this, cx| {
                if this.playing != now {
                    this.playing = now;
                    cx.notify();
                }
            });
            if alive.is_err() {
                break;
            }
        })
        .detach();

        // Closing the window only hides it: the studio keeps running in the tray so the
        // hotkey and the wallpaper go on. The tray's Quit is the one real close.
        let quitting = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        {
            let q = quitting.clone();
            window.on_window_should_close(cx, move |window, _| {
                if q.load(std::sync::atomic::Ordering::Relaxed) {
                    return true;
                }
                let hwnd = hwnd_of(window);
                if hwnd != 0 {
                    unsafe {
                        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
                        let _ = ShowWindow(
                            windows::Win32::Foundation::HWND(hwnd as *mut std::ffi::c_void),
                            SW_HIDE,
                        );
                    }
                }
                false
            });
        }
        tray::start();

        // the selector's global hotkey (Ctrl+Alt+W) and the tray icon: a small poll on the
        // background timer
        hotkey::start();
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(50)).await;
            if hotkey::take()
                && this
                    .update_in(cx, |this, window, cx| this.open_selector(window, cx))
                    .is_err()
            {
                break;
            }
            let mut gone = false;
            for action in tray::take() {
                if this
                    .update_in(cx, |this, window, cx| {
                        this.tray_action(action, window, cx);
                    })
                    .is_err()
                {
                    gone = true;
                    break;
                }
            }
            if gone {
                break;
            }
        })
        .detach();

        let videos = scan_library();
        let selected = (!videos.is_empty()).then_some(0);
        Studio {
            look,
            settings: load_settings(),
            quitting,
            focus: cx.focus_handle(),
            selector: false,
            cursor: 0,
            p: look.palette,
            glass: Glass::default(),
            glass_started: false,
            glass_shown: false,
            videos,
            selected,
            fit: Fit::Fill,
            playing: engine::status(),
            note: None,
        }
    }

    /// Starts HyperGlass once, the first time the window draws.
    fn start_glass(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Glass::set_look(self.look.hg, self.look.hg_freeze);
        if !self.glass.start(hwnd_of(window), self.p.dark) {
            eprintln!(
                "HyperGlass did not start: {}",
                self.glass.failure().unwrap_or_default()
            );
            return;
        }
        let generation = self.glass.generation();
        cx.spawn_in(window, async move |this, cx| loop {
            let Ok(shown) = this.update(cx, |this, _| this.glass.shown()) else {
                break;
            };
            let ms = if shown { 500 } else { 50 };
            cx.background_executor()
                .timer(Duration::from_millis(ms))
                .await;
            let Ok(go_on) = this.update_in(cx, |this, window, cx| match this.glass.poll(generation) {
                Poll::Stop => false,
                Poll::Starting => true,
                Poll::Running { first } => {
                    if first {
                        this.set_glass_shown(true, window, cx);
                    }
                    true
                }
                Poll::Failed => {
                    this.set_glass_shown(false, window, cx);
                    false
                }
            }) else {
                break;
            };
            if !go_on {
                break;
            }
        })
        .detach();
    }

    /// The glass is drawn: the window goes transparent and the washes become the veil over the
    /// live screen at rustyfiles' "surface wash" strength; without glass the palette and the
    /// material go back to what the settings ask for.
    fn set_glass_shown(&mut self, shown: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.glass_shown == shown {
            return;
        }
        self.glass_shown = shown;
        if shown {
            let (w, c) = glass_washes(self.p.dark, self.look.surface);
            self.p.window_bg.a = w;
            self.p.content_bg.a = c;
            self.p.sidebar_bg.a = 0.0;
            self.p.titlebar_bg.a = 0.0;
            window.set_background_appearance(WindowBackgroundAppearance::Transparent);
        } else {
            self.p = self.look.palette;
            window.set_background_appearance(self.look.material);
        }
        sync_kit_theme(cx, &self.p);
        cx.notify();
    }

    fn tray_action(&mut self, action: tray::Action, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            tray::Action::Selector => self.open_selector(window, cx),
            tray::Action::Studio => {
                self.selector = false;
                show_window(window);
                cx.notify();
            }
            tray::Action::Stop => self.stop(cx),
            tray::Action::Quit => {
                self.quitting
                    .store(true, std::sync::atomic::Ordering::Relaxed);
                tray::shutdown();
                cx.quit();
            }
        }
    }

    /// The wallpaper selector: the picker overlay comes up over the studio, the window is
    /// brought to the front and owns the keyboard. Arrow keys/tab-less grid navigation,
    /// Enter applies the highlighted tile, Esc dismisses.
    fn open_selector(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.videos = scan_library();
        if self.videos.is_empty() {
            return;
        }
        self.cursor = self.selected.unwrap_or(0).min(self.videos.len() - 1);
        self.selector = true;
        // posters (frame-0 previews) may not exist yet: make them off the UI thread
        let missing: Vec<PathBuf> = self
            .videos
            .iter()
            .filter(|v| !poster_path(v).exists())
            .cloned()
            .collect();
        if !missing.is_empty() {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .spawn(async move {
                        for v in missing {
                            let _ = poster_for(&v);
                        }
                    })
                    .await;
                let _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
        }
        show_window(window);
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn close_selector(&mut self, cx: &mut Context<Self>) {
        self.selector = false;
        cx.notify();
    }

    /// Apply the tile at `i` and drop the selector (the switch happens behind it).
    fn choose(&mut self, i: usize, cx: &mut Context<Self>) {
        if i >= self.videos.len() {
            return;
        }
        self.selected = Some(i);
        self.selector = false;
        self.apply(cx);
    }

    fn move_cursor(&mut self, dx: i32, dy: i32, cx: &mut Context<Self>) {
        let n = self.videos.len() as i32;
        if n == 0 {
            return;
        }
        const COLS: i32 = 3;
        let cur = self.cursor as i32;
        let next = if dx != 0 {
            let row_start = (cur / COLS) * COLS;
            let row_len = (n - row_start).min(COLS);
            row_start + ((cur - row_start) + dx).rem_euclid(row_len)
        } else {
            let want = cur + dy * COLS;
            if want < 0 {
                let rows = (n + COLS - 1) / COLS;
                let last = (rows - 1) * COLS;
                last + (cur % COLS).min(n - 1 - last)
            } else if want >= n {
                cur % COLS
            } else {
                want
            }
        };
        self.cursor = next as usize;
        cx.notify();
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        let Some(i) = self.selected else {
            self.note = Some("Pick a video from the library first".into());
            cx.notify();
            return;
        };
        let video = self.videos[i].clone();
        let path = video.to_string_lossy().into_owned();
        let settings = engine_settings(&self.settings);
        let fit = self.fit.name().to_string();
        self.note = None;
        cx.notify();
        // Poster decode and the engine call block for seconds: keep them off the UI thread.
        cx.spawn(async move |this, cx| {
            let (result, now) = cx
                .background_executor()
                .spawn(async move {
                    let result = poster_for(&video)
                        .and_then(|poster| engine::play(&path, &poster, &fit, &settings))
                        .map(|_| ());
                    (result, engine::status())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.note = result.err();
                this.playing = now;
                cx.notify();
            });
        })
        .detach();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        self.note = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let now = cx
                .background_executor()
                .spawn(async {
                    let _ = engine::stop();
                    engine::status()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.playing = now;
                cx.notify();
            });
        })
        .detach();
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.videos = scan_library();
        if self.selected.map(|i| i >= self.videos.len()).unwrap_or(false) {
            self.selected = None;
        }
        if self.selected.is_none() && !self.videos.is_empty() {
            self.selected = Some(0);
        }
        cx.notify();
    }
    /// The selector view: a grid of poster previews, the highlighted tile ringed in the
    /// accent colour, keys handled on the focused root.
    fn render_selector(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let fg = p.text;
        let muted = p.text_secondary;
        let border = p.divider;
        let accent = p.accent;
        let hover = p.hover;

        let n = self.videos.len();
        let mut rows: Vec<AnyElement> = Vec::new();
        let mut i = 0;
        while i < n {
            let row: Vec<AnyElement> = (i..(i + 3).min(n))
                .map(|k| {
                    let video = self.videos[k].clone();
                    let name = video
                        .file_name()
                        .map(|x| x.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let poster = poster_path(&video);
                    let has_poster = poster.exists();
                    let picked = self.cursor == k;
                    let playing = self.selected == Some(k);
                    v_flex()
                        .id(("tile", k))
                        .w(px(228.))
                        .gap_1()
                        .child(
                            div()
                                .w(px(228.))
                                .h(px(128.))
                                .rounded(px(8.))
                                .overflow_hidden()
                                .border_2()
                                .border_color(if picked { accent } else { border })
                                .when(has_poster, |d| {
                                    d.child(
                                        img(poster.clone())
                                            .w_full()
                                            .h_full()
                                            .object_fit(ObjectFit::Cover),
                                    )
                                })
                                .when(!has_poster, |d| {
                                    d.bg(hover).child(
                                        div()
                                            .p_2()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(name.clone()),
                                    )
                                }),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .gap_1()
                                .text_xs()
                                .when(picked, |r| r.text_color(fg))
                                .when(!picked, |r| r.text_color(muted))
                                .child(div().flex_1().truncate().child(name))
                                .when(playing, |r| {
                                    r.child(div().text_color(accent).child("playing"))
                                }),
                        )
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.choose(k, cx)))
                        .into_any_element()
                })
                .collect();
            rows.push(h_flex().gap_3().children(row).into_any_element());
            i += 3;
        }

        v_flex()
            .size_full()
            .bg(p.window_bg)
            .text_color(fg)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(
                |this, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
                    "escape" => this.close_selector(cx),
                    "enter" => this.choose(this.cursor, cx),
                    "left" => this.move_cursor(-1, 0, cx),
                    "right" | "tab" => this.move_cursor(1, 0, cx),
                    "up" => this.move_cursor(0, -1, cx),
                    "down" => this.move_cursor(0, 1, cx),
                    _ => {}
                },
            ))
            .child(
                h_flex()
                    .w_full()
                    .px_4()
                    .py_3()
                    .items_center()
                    .justify_between()
                    .child(div().text_base().child("Wallpapers"))
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("{} · Enter apply · Esc close", hotkey::LABEL)),
                    ),
            )
            .child(
                v_flex()
                    .id("selector-grid")
                    .flex_1()
                    .overflow_y_scroll()
                    .px_4()
                    .pb_4()
                    .gap_3()
                    .children(rows),
            )
            .into_any_element()
    }
}

impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.look.glass && !self.glass_started {
            self.glass_started = true;
            self.start_glass(window, cx);
        }
        if self.selector {
            return self.render_selector(cx);
        }
        let p = self.p;
        let bg = p.window_bg;
        let fg = p.text;
        let muted = p.text_secondary;
        let border = p.divider;
        let active_bg = p.selection;
        let danger = p.danger;
        let hover = p.hover;

        let status_line = match &self.playing {
            Some(p) if p.active() => p.status_text(),
            _ => "Nothing playing — the static wallpaper shows".to_string(),
        };

        v_flex()
            .size_full()
            .bg(bg)
            .text_color(fg)
            .child(
                TitleBar::new().bg(p.titlebar_bg).child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .items_center()
                        .text_sm()
                        .child("RustyWallpaper")
                        .child(div().text_color(muted).child("live wallpaper")),
                ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .items_stretch()
                    // ---- library ----
                    .child(
                        v_flex()
                            .w(px(300.))
                            .h_full()
                            .border_r_1()
                            .border_color(border)
                            .child(
                                h_flex()
                                    .px_3()
                                    .py_2()
                                    .gap_2()
                                    .items_center()
                                    .justify_between()
                                    .border_b_1()
                                    .border_color(border)
                                    .child(div().text_sm().child("Library"))
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child(
                                                Button::new("open-folder")
                                                    .label("Folder")
                                                    .on_click(cx.listener(|_, _: &ClickEvent, _, _| {
                                                        open_folder(&library_dir());
                                                    })),
                                            )
                                            .child(
                                                Button::new("refresh")
                                                    .label("Refresh")
                                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                        this.refresh(cx);
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .id("library-list")
                                    .flex_1()
                                    .overflow_y_scroll()
                                    .p_1()
                                    .when(self.videos.is_empty(), |list| {
                                        list.child(
                                            div()
                                                .p_3()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(format!(
                                                    "No videos yet. Put .mp4 files in {}",
                                                    library_dir().display()
                                                )),
                                        )
                                    })
                                    .children(self.videos.iter().enumerate().map(|(i, path)| {
                                        let selected = self.selected == Some(i);
                                        let name = path
                                            .file_name()
                                            .map(|n| n.to_string_lossy().into_owned())
                                            .unwrap_or_default();
                                        div()
                                            .id(("video", i))
                                            .px_2()
                                            .py_1()
                                            .rounded(px(4.))
                                            .text_sm()
                                            .when(selected, |row| row.bg(active_bg))
                                            .when(!selected, |row| row.hover(|s| s.bg(hover)))
                                            .truncate()
                                            .child(name)
                                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                this.selected = Some(i);
                                                cx.notify();
                                            }))
                                    })),
                            ),
                    )
                    // ---- controls ----
                    .child(
                        v_flex()
                            .flex_1()
                            .bg(p.content_bg)
                            .p_4()
                            .gap_3()
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(div().text_sm().child("Fit"))
                                    .child(h_flex().gap_2().children(FITS.iter().map(|f| {
                                        let f = *f;
                                        let on = self.fit == f;
                                        Button::new(format!("fit-{}", f.name()))
                                            .label(f.name())
                                            .when(on, |b| b.primary())
                                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                this.fit = f;
                                                cx.notify();
                                            }))
                                    }))),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(div().text_sm().child("Speed"))
                                    .child(h_flex().gap_2().children(
                                        [(0.5f64, "0.5×"), (1.0, "1×"), (2.0, "2×")]
                                            .into_iter()
                                            .map(|(v, label)| {
                                                let on = (self.settings.speed - v).abs() < 0.01;
                                                Button::new(format!("speed-{label}"))
                                                    .label(label)
                                                    .when(on, |b| b.primary())
                                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                        this.settings.speed = v;
                                                        save_settings(&this.settings);
                                                        cx.notify();
                                                    }))
                                            }),
                                    )),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(div().text_sm().child("Crossfade"))
                                    .child(h_flex().gap_2().children(
                                        [(0u64, "Off"), (300, "300 ms"), (500, "500 ms"), (1000, "1 s")]
                                            .into_iter()
                                            .map(|(v, label)| {
                                                let on = self.settings.transition_ms == v;
                                                Button::new(format!("trans-{label}"))
                                                    .label(label)
                                                    .when(on, |b| b.primary())
                                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                        this.settings.transition_ms = v;
                                                        save_settings(&this.settings);
                                                        cx.notify();
                                                    }))
                                            }),
                                    )),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(div().text_sm().child("Transition"))
                                    .child(h_flex().gap_2().children(
                                        [("fade", "Fade"), ("circle", "Circle")]
                                            .into_iter()
                                            .map(|(v, label)| {
                                                let on = self.settings.transition == v;
                                                Button::new(format!("kind-{label}"))
                                                    .label(label)
                                                    .when(on, |b| b.primary())
                                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                        this.settings.transition = v.to_string();
                                                        save_settings(&this.settings);
                                                        cx.notify();
                                                    }))
                                            }),
                                    )),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(div().text_sm().child("FPS cap"))
                                    .child(h_flex().gap_2().children(
                                        [(0u32, "Native"), (30, "30"), (60, "60"), (120, "120")]
                                            .into_iter()
                                            .map(|(v, label)| {
                                                let on = self.settings.max_fps.unwrap_or(0) == v;
                                                Button::new(format!("fps-{label}"))
                                                    .label(label)
                                                    .when(on, |b| b.primary())
                                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                        this.settings.max_fps = (v > 0).then_some(v);
                                                        save_settings(&this.settings);
                                                        cx.notify();
                                                    }))
                                            }),
                                    )),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(div().text_sm().child("Pause"))
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .flex_wrap()
                                            .child({
                                                let on = self.settings.pause_fullscreen;
                                                Button::new("pause-fullscreen")
                                                    .label("Fullscreen")
                                                    .when(on, |b| b.primary())
                                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                        this.settings.pause_fullscreen =
                                                            !this.settings.pause_fullscreen;
                                                        save_settings(&this.settings);
                                                        cx.notify();
                                                    }))
                                            })
                                            .children(["code.exe", "devenv.exe", "obs64.exe"].into_iter().map(
                                                |app| {
                                                    let on = self
                                                        .settings
                                                        .pause_apps
                                                        .iter()
                                                        .any(|a| a.eq_ignore_ascii_case(app));
                                                    let label = app.trim_end_matches(".exe");
                                                    Button::new(format!("pause-{app}"))
                                                        .label(label)
                                                        .when(on, |b| b.primary())
                                                        .on_click(cx.listener(
                                                            move |this, _: &ClickEvent, _, cx| {
                                                                let apps = &mut this.settings.pause_apps;
                                                                match apps
                                                                    .iter()
                                                                    .position(|a| a.eq_ignore_ascii_case(app))
                                                                {
                                                                    Some(i) => {
                                                                        apps.remove(i);
                                                                    }
                                                                    None => apps.push(app.to_string()),
                                                                }
                                                                save_settings(&this.settings);
                                                                cx.notify();
                                                            },
                                                        ))
                                                },
                                            )),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Button::new("apply")
                                            .primary()
                                            .label("Apply")
                                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                this.apply(cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("stop")
                                            .label("Stop")
                                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                this.stop(cx);
                                            })),
                                    ),
                            )
                            .child(div().text_xs().text_color(muted).child(status_line))
                            .when_some(self.note.clone(), |pane, note| {
                                pane.child(div().text_xs().text_color(danger).child(note))
                            }),
                    ),
            )
            .into_any_element()
    }
}

/// rustyfiles' own settings.toml (`%APPDATA%\rustyfiles\settings.toml`): the `theme` and
/// `backdrop` keys decide how the studio looks.
fn rustyfiles_settings() -> String {
    std::env::var_os("APPDATA")
        .map(|a| PathBuf::from(a).join("rustyfiles").join("settings.toml"))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
}

fn settings_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"').to_string())
    })
}

fn settings_u32(text: &str, key: &str) -> Option<u32> {
    settings_value(text, key)?.trim().parse().ok()
}

fn settings_bool(text: &str, key: &str) -> Option<bool> {
    match settings_value(text, key)?.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// rustyfiles' surface wash over HyperGlass (`theme::glass_washes` there, and in HyperTask):
/// the window and content alphas for a surface value 0-100. 50 is dark 0.18 / 0.22,
/// light 0.20 / 0.35; 0 no veil; 100 the strength made for Mica.
fn glass_washes(dark: bool, surface: u8) -> (f32, f32) {
    let ((w50, c50), (w100, c100)) = if dark {
        ((0.18, 0.22), (0.40, 0.45))
    } else {
        ((0.20, 0.35), (0.30, 0.50))
    };
    let v = f32::from(surface.min(100));
    let lerp = |a: f32, b: f32, t: f32| a * (1.0 - t) + b * t;
    if v <= 50.0 {
        let t = v / 50.0;
        (lerp(0.0, w50, t), lerp(0.0, c50, t))
    } else {
        let t = (v - 50.0) / 50.0;
        (lerp(w50, w100, t), lerp(c50, c100, t))
    }
}

/// Brings the studio window back from the tray (or the taskbar) and to the front.
fn show_window(window: &Window) {
    let hwnd = hwnd_of(window);
    if hwnd != 0 {
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOW};
            let _ = ShowWindow(
                windows::Win32::Foundation::HWND(hwnd as *mut std::ffi::c_void),
                SW_SHOW,
            );
        }
    }
    window.activate_window();
}

/// The window's HWND (0 without one), for HyperGlass.
fn hwnd_of(window: &Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

/// The window material rustyfiles asks for. `glass` is rustyfiles' own HyperGlass lens (rf-glass)
/// which the studio does not draw; it falls back to Mica, the material its palette washes are
/// made for.
fn material(name: &str) -> WindowBackgroundAppearance {
    match name {
        "acrylic" => WindowBackgroundAppearance::Blurred,
        "tabbed" => WindowBackgroundAppearance::MicaAltBackdrop,
        "none" | "solid" => WindowBackgroundAppearance::Opaque,
        _ => WindowBackgroundAppearance::MicaBackdrop,
    }
}

/// Points the kit's controls (buttons, list selection, scrollbars) at the palette's colours.
fn sync_kit_theme(cx: &mut App, p: &Palette) {
    let t = Theme::global_mut(cx);
    // the gpui-kit root plugin paints ThemeColor::background behind the view: it must be the
    // palette's (washed) window colour or Mica and HyperGlass stay hidden under an opaque fill
    t.colors.background = p.window_bg;
    // the root plugin paints `tokens.background` (a snapshot of the colors), not `colors.background`
    t.tokens.background = p.window_bg.into();
    t.colors.accent = p.accent;
    t.colors.accent_foreground = p.accent_text;
    t.colors.foreground = p.text;
    t.colors.border = p.border;
    t.colors.muted = p.hover;
    t.colors.muted_foreground = p.text_secondary;
    t.colors.list_active = p.selection;
    t.colors.list_active_border = p.selection_border;
    t.colors.button_primary = p.accent;
    t.colors.button_primary_foreground = p.accent_text;
}

/// A logger for the studio: a windows-subsystem binary has no console, so gpui's and rf-glass's
/// `log` lines (the glass engine's warnings, the stats behind RUSTYFILES_GLASS_STATS) go to
/// `%LOCALAPPDATA%\RustyWallpaper\studio.log`. On when RW_DEBUG or RUSTYFILES_GLASS_STATS is set.
struct FileLog;

impl log::Log for FileLog {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        use std::io::Write as _;
        let dir = match std::env::var_os("LOCALAPPDATA") {
            Some(d) => std::path::PathBuf::from(d).join("RustyWallpaper"),
            None => return,
        };
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("studio.log")) {
            let _ = writeln!(f, "{} {} {}", record.level(), record.target(), record.args());
        }
    }
    fn flush(&self) {}
}

fn init_log() {
    if std::env::var_os("RW_DEBUG").is_some() || std::env::var_os("RUSTYFILES_GLASS_STATS").is_some() {
        static LOG: FileLog = FileLog;
        let _ = log::set_logger(&LOG);
        log::set_max_level(log::LevelFilter::Info);
    }
}

fn main() {
    init_log();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            let text = rustyfiles_settings();
            let p = Palette::of(&settings_value(&text, "theme").unwrap_or_else(|| "dark".into()));
            Theme::change(
                if p.dark { ThemeMode::Dark } else { ThemeMode::Light },
                None,
                cx,
            );
            sync_kit_theme(cx, &p);
            let backdrop = settings_value(&text, "backdrop").unwrap_or_else(|| "mica".into());
            // rustyfiles' HyperGlass look, 0-100 each; its defaults for keys the file lacks
            let hg = [
                settings_u32(&text, "hg_frost").unwrap_or(52) as u8,
                settings_u32(&text, "hg_tint").unwrap_or(50) as u8,
                settings_u32(&text, "hg_refraction").unwrap_or(67) as u8,
                settings_u32(&text, "hg_saturation").unwrap_or(62) as u8,
                settings_u32(&text, "hg_surface").unwrap_or(50) as u8,
            ];
            let look = Look {
                palette: p,
                material: material(&backdrop),
                glass: backdrop == "glass",
                hg,
                hg_freeze: settings_bool(&text, "hg_freeze_behind").unwrap_or(false),
                surface: hg[4],
            };
            cx.on_window_closed(|cx, _| {
                glass::detach_attached();
                cx.quit();
            })
            .detach();
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(900.), px(560.)),
                    cx,
                ))),
                window_min_size: Some(size(px(640.), px(400.))),
                window_background: look.material,
                ..TitleBar::window_options()
            };
            // the OS-level title (not the one drawn in the title bar): without it the window
            // has an empty title and desktop tools (cua-driver, Alt-Tab, accessibility) cannot
            // find it by name
            let mut options = options;
            let mut titlebar = options.titlebar.take().unwrap_or_default();
            titlebar.title = Some("RustyWallpaper".into());
            options.titlebar = Some(titlebar);
            gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| Studio::new(look, window, cx))
            })
                .detach_and_log_err(cx);
        });
}
