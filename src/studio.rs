//! RustyWallpaper studio — the window the user opens to pick a wallpaper.
//!
//! Built on the same stack as rustyfiles' own windows (gpui-kit 1.0 + gpui-component 1.0 on
//! gelenmedya's GPUI fork), so the palette, the title bar and the controls match what
//! rustyfiles draws. It never draws the wallpaper itself: it starts
//! `rustywallpaper-engine.exe` (beside it) with `--apply`, and lists the videos in
//! `%LOCALAPPDATA%\RustyWallpaper\library`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod brand;
mod engine;
#[allow(dead_code)]
mod fit;
mod glass;
mod hotkey;
mod layout;
#[allow(dead_code)]
mod social_links;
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
use gpui_kit::component::input::{Input, InputEvent, InputState};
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

/// A Segoe Fluent glyph at `size` px (the font Windows ships; crisp at every size, no
/// asset loading — the same zero-I/O approach rustyfiles uses for its symbols).
fn glyph(code: char, size: f32, color: gpui::Hsla) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .font_family("Segoe Fluent Icons")
        .text_size(px(size))
        .text_color(color)
        .child(code.to_string())
        .into_any_element()
}

/// The selection marker shared by every list: a short rounded accent bar on the left edge
/// of a selected row (3 px wide, 8 px insets), over the row's quiet neutral fill — so the
/// selected state never relies on colour alone. The row must be `relative()`.
fn selection_pill(accent: gpui::Hsla) -> AnyElement {
    div()
        .absolute()
        .left(px(2.))
        .top(px(8.))
        .bottom(px(8.))
        .w(px(3.))
        .rounded(px(1.5))
        .bg(accent)
        .into_any_element()
}

fn open_folder(path: &Path) {
    let _ = Command::new("explorer.exe").arg(path).spawn();
}

/// The paths the engine recorded in `recent.json` (the library's Favorites pill).
fn recent_paths() -> Vec<PathBuf> {
    std::fs::read_to_string(state::dir().join("recent.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| {
            v.as_array().map(|rows| {
                rows.iter()
                    .filter_map(|r| r.get("path").and_then(|p| p.as_str()))
                    .map(PathBuf::from)
                    .collect()
            })
        })
        .unwrap_or_default()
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
    /// LiteWallpaper's Adjust tab: brightness, contrast, saturation, hue, sharpness (-100..=100)
    #[serde(default)]
    visual: [f64; 5],
    /// Inspector TARGET combo: "all" displays or "primary" only (studio-side, persisted)
    #[serde(default = "all_displays")]
    target: String,
    /// Inspector MONITOR MODE combo: "per-monitor" or "span" (sent to the engine)
    #[serde(default = "per_monitor")]
    monitor_mode: String,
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
fn all_displays() -> String {
    "all".into()
}
fn per_monitor() -> String {
    "per-monitor".into()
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
            visual: [0.0; 5],
            target: "all".into(),
            monitor_mode: "per-monitor".into(),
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
        "visual": {
            "brightness": s.visual[0],
            "contrast": s.visual[1],
            "saturation": s.visual[2],
            "hue": s.visual[3],
            "sharpness": s.visual[4],
        },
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
    /// LiteWallpaper's inspector tab: INSPECTOR_TAB_PLAYBACK or INSPECTOR_TAB_ADJUST
    inspector_tab: i32,
    /// Current LiteWallpaper page: PAGE_WALLPAPER or PAGE_PREFERENCES (the rest stay disabled)
    page: i32,
    /// Library search text (the sidebar search field)
    search_state: Entity<InputState>,
    _search_sub: Subscription,
    /// Library sort: 0 manual (folder order), 1 name, 2 size (largest first)
    sort_mode: i32,
    /// Library filter pill: 0 All, 1 Favorites (recent.json), 2 Pinned (now playing)
    filter_mode: i32,
    /// Paths seen in `recent.json` (the Favorites pill's data)
    recent_paths: Vec<PathBuf>,
    /// Preferences page: the pause-apps text field
    pause_app_state: Entity<InputState>,
    _pause_app_sub: Subscription,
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
        // Library search field: every keystroke re-filters the list.
        let search_state = cx.new(|cx| InputState::new(window, cx).placeholder("Search..."));
        let search_sub = cx.subscribe_in(
            &search_state,
            window,
            |_, _, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    cx.notify();
                }
            },
        );
        // Preferences: the pause-apps field (Enter adds the app).
        let pause_app_state =
            cx.new(|cx| InputState::new(window, cx).placeholder("app.exe"));
        let pause_app_sub = cx.subscribe_in(
            &pause_app_state,
            window,
            |this, input, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    let typed = input.read(cx).value().to_string();
                    let app = typed.trim().to_string();
                    if !app.is_empty() && !this.settings.pause_apps.contains(&app) {
                        this.settings.pause_apps.push(app);
                        save_settings(&this.settings);
                    }
                    input.update(cx, |st, cx| st.set_value("", window, cx));
                    cx.notify();
                }
            },
        );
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
            // Not queried here: with no engine running, status() spawns one and polls
            // for its pipe (up to ~6 s) — on the UI thread that froze the window after
            // first paint. The 1.2 s poller above fills this in on its first tick.
            playing: None,
            note: None,
            inspector_tab: layout::INSPECTOR_TAB_PLAYBACK,
            page: layout::PAGE_WALLPAPER,
            search_state,
            _search_sub: search_sub,
            sort_mode: 0,
            filter_mode: 0,
            recent_paths: recent_paths(),
            pause_app_state,
            _pause_app_sub: pause_app_sub,
        }
    }

    /// The Preferences page body (LiteWallpaper's `PAGE_PREFERENCES` layout slots):
    /// transition type (146/147), pause-on-fullscreen (114) + reset (115), and the
    /// pause-apps editor (287 input, 288 Add, 281 Clear, list below). Every click
    /// writes `settings.json` at once; the footer's Apply sends them to the engine.
    fn render_preferences(
        &self,
        sc: &layout::Scene,
        ctl: &dyn Fn(i32) -> layout::Rect,
        at: &dyn Fn(layout::Rect) -> gpui::Div,
        cap: &dyn Fn(f32, f32, &str) -> AnyElement,
        head: &dyn Fn(f32, f32, &str) -> AnyElement,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let p = self.p;
        let fg = p.text;
        let muted = p.text_secondary;
        let border = p.divider;
        let hover = p.hover;
        let sel = p.selection;
        let mut kids: Vec<AnyElement> = Vec::new();

        // card backgrounds (center + right panes)
        kids.push(
            at(layout::Rect::new(sc.center.x, sc.center.y, sc.center.w, sc.center.h))
                .rounded(px(10.))
                .border_1()
                .border_color(border)
                .bg(p.content_bg)
                .into_any_element(),
        );
        kids.push(
            at(layout::Rect::new(sc.right.x, sc.right.y, sc.right.w, sc.right.h))
                .rounded(px(10.))
                .border_1()
                .border_color(border)
                .bg(p.content_bg)
                .into_any_element(),
        );

        let x = ctl(146).x;
        kids.push(head(x, ctl(146).y - 34.0, "Behavior"));
        kids.push(cap(x, ctl(146).y - 14.0, "TRANSITION TYPE"));
        for (k, (val, label)) in [("fade", "Fade"), ("circle", "Circle")]
            .into_iter()
            .enumerate()
        {
            let r = ctl([146, 147][k]);
            let on = self.settings.transition == val;
            kids.push(
                at(r)
                    .id(("pref-transition", k))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .hover(|s| s.bg(hover))
                    .when(on, |d| d.bg(sel).text_color(fg))
                    .when(!on, |d| d.text_color(muted))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.settings.transition = val.to_string();
                        save_settings(&this.settings);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(cap(x, ctl(114).y - 14.0, "FULLSCREEN"));
        let pf_on = self.settings.pause_fullscreen;
        kids.push(
            at(ctl(114))
                .id("pref-pause-fullscreen")
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .hover(|s| s.bg(hover))
                .when(pf_on, |d| d.bg(sel).text_color(fg))
                .when(!pf_on, |d| d.text_color(muted))
                .child(if pf_on {
                    "Pause on fullscreen: On"
                } else {
                    "Pause on fullscreen: Off"
                })
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.settings.pause_fullscreen = !this.settings.pause_fullscreen;
                    save_settings(&this.settings);
                    cx.notify();
                }))
                .into_any_element(),
        );
        kids.push(
            at(ctl(115))
                .id("pref-reset")
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(muted)
                .hover(|s| s.bg(hover))
                .child("Reset defaults")
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.settings = Settings::default();
                    save_settings(&this.settings);
                    cx.notify();
                }))
                .into_any_element(),
        );

        // pause-apps editor
        let ex = ctl(287).x;
        kids.push(head(ex, ctl(287).y - 34.0, "Pause apps"));
        kids.push(cap(ex, ctl(287).y - 14.0, "PAUSE WHILE RUNNING (ENTER TO ADD)"));
        kids.push(
            at(ctl(287))
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .px_2()
                .flex()
                .items_center()
                .child(
                    Input::new(&self.pause_app_state)
                        .appearance(false)
                        .px_0(),
                )
                .into_any_element(),
        );
        kids.push(
            at(ctl(288))
                .child(
                    Button::new("pref-add-app")
                        .label("Add")
                        .w_full()
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            let typed = this.pause_app_state.read(cx).value().to_string();
                            let app = typed.trim().to_string();
                            if !app.is_empty() && !this.settings.pause_apps.contains(&app) {
                                this.settings.pause_apps.push(app);
                                save_settings(&this.settings);
                            }
                            this.pause_app_state
                                .update(cx, |st, cx| st.set_value("", window, cx));
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        kids.push(
            at(ctl(281))
                .child(
                    Button::new("pref-clear-apps")
                        .label("Clear")
                        .w_full()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.settings.pause_apps.clear();
                            save_settings(&this.settings);
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        // the list, drawn in the card below the editor row (rows are plain divs)
        let ly = ctl(287).y + 44.0;
        if self.settings.pause_apps.is_empty() {
            kids.push(cap(ex, ly, "No apps — the wallpaper never pauses for an app."));
        }
        for (i, app) in self.settings.pause_apps.iter().enumerate() {
            let ry = ly + i as f32 * 30.0;
            kids.push(
                div()
                    .id(("pref-app", i))
                    .absolute()
                    .left(px(ex))
                    .top(px(ry))
                    .h(px(26.))
                    .w(px(ctl(287).w + ctl(288).w + 12.0))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .child(app.clone())
                    .child(
                        div()
                            .id(("pref-app-x", i))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(muted)
                            .hover(|s| s.text_color(fg))
                            .child(glyph('\u{E711}', 10., muted))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if i < this.settings.pause_apps.len() {
                                    this.settings.pause_apps.remove(i);
                                    save_settings(&this.settings);
                                }
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }

        // right pane: what Apply will send
        let rx = ctl(190).x;
        kids.push(head(rx, ctl(190).y - 34.0, "Engine settings"));
        let summary = format!(
            "Transition: {} ({} ms)\nPause fullscreen: {}\nPause apps: {}\nSpeed: {:.2}× · FPS cap: {}",
            self.settings.transition,
            self.settings.transition_ms,
            if self.settings.pause_fullscreen { "on" } else { "off" },
            if self.settings.pause_apps.is_empty() {
                "none".to_string()
            } else {
                self.settings.pause_apps.join(", ")
            },
            self.settings.speed,
            self.settings
                .max_fps
                .map(|f| f.to_string())
                .unwrap_or_else(|| "native".into()),
        );
        kids.push(
            div()
                .absolute()
                .left(px(rx))
                .top(px(ctl(190).y))
                .w(px(ctl(190).w))
                .text_xs()
                .text_color(muted)
                .child(summary)
                .into_any_element(),
        );
        kids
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
        // On the Preferences page Apply sends the settings document itself (no video
        // change); on the Wallpaper page it plays the selected video with them.
        if self.page == layout::PAGE_PREFERENCES {
            save_settings(&self.settings);
            let settings = engine_settings(&self.settings);
            self.note = None;
            cx.notify();
            cx.spawn(async move |this, cx| {
                let (result, now) = cx
                    .background_executor()
                    .spawn(async move {
                        let result = engine::set_settings(&settings).map(|_| ());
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
            return;
        }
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

    fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        let paused = self.playing.as_ref().map(|p| p.paused).unwrap_or(false);
        cx.spawn(async move |this, cx| {
            let now = cx
                .background_executor()
                .spawn(async move {
                    if paused {
                        let _ = engine::resume();
                    } else {
                        let _ = engine::pause();
                    }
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
        let fg = p.text;
        let muted = p.text_secondary;
        let faint = p.text_tertiary;
        let border = p.divider;
        let accent = p.accent;
        let hover = p.hover;
        let sel = p.selection;

        // LiteWallpaper's layout geometry (vendored src/layout.rs): its page starts under the
        // 34 px title bar, so the scene is computed for the height left below it and every y is
        // shifted by TITLE_BAR_HEIGHT.
        // the scene is drawn inside the content div below the 34 px TitleBar, so no y shift
        const TB: f32 = 0.0;
        let vp = window.viewport_size();
        let w = f32::from(vp.width);
        let h = f32::from(vp.height);
        let sc = layout::layout(
            w,
            (h - 34.0).max(200.0),
            self.page,
            self.inspector_tab,
        );
        let ctl = |id: i32| -> layout::Rect {
            match sc.controls.iter().find(|c| c.id == id) {
                Some(c) => {
                    let (ox, oy) = match c.pane {
                        layout::Pane::Shell => (0.0, 0.0),
                        layout::Pane::Center => (sc.center.x, sc.center.y),
                        layout::Pane::Right => (sc.right.x, sc.right.y),
                    };
                    layout::Rect::new(c.rect.x + ox, c.rect.y + oy + TB, c.rect.w, c.rect.h)
                }
                None => layout::Rect::new(0.0, 0.0, 0.0, 0.0),
            }
        };
        let at = |r: layout::Rect| {
            div()
                .absolute()
                .left(px(r.x))
                .top(px(r.y))
                .w(px(r.w))
                .h(px(r.h))
        };
        let cap = |x: f32, y: f32, text: &str| -> AnyElement {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .h(px(16.))
                .flex()
                .items_center()
                .text_xs()
                .text_color(muted)
                .child(text.to_string())
                .into_any_element()
        };
        let head = |x: f32, y: f32, text: &str| -> AnyElement {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .text_sm()
                .text_color(fg)
                .child(text.to_string())
                .into_any_element()
        };
        let sel_video = self.selected.and_then(|i| self.videos.get(i)).cloned();
        let sel_name = sel_video
            .as_ref()
            .and_then(|v| v.file_name())
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_default();
        let sel_poster = sel_video.as_ref().map(|v| poster_path(v));
        let sel_size = sel_video
            .as_ref()
            .and_then(|v| v.metadata().ok())
            .map(|m| m.len() as f64 / 1_048_576.0)
            .unwrap_or(0.0);
        let sel_ext = sel_video
            .as_ref()
            .and_then(|v| v.extension())
            .map(|e| e.to_string_lossy().to_uppercase())
            .unwrap_or_default();

        let mut kids: Vec<AnyElement> = Vec::new();

        // ---------- sidebar ----------
        kids.push(
            at(sc.sidebar)
                .border_r_1()
                .border_color(border)
                .into_any_element(),
        );
        kids.push(
            div()
                .absolute()
                .left(px(14.))
                .top(px(TB + 14.))
                .h(px(28.))
                .flex()
                .items_center()
                .gap_2()
                .child({
                    let tile = div()
                        .w(px(32.))
                        .h(px(32.))
                        .flex_none()
                        .rounded(px(8.))
                        .overflow_hidden();
                    match brand::mark() {
                        Some(mark) => tile.child(
                            img(mark).w_full().h_full().object_fit(ObjectFit::Contain),
                        ),
                        None => tile
                            .bg(accent)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(p.accent_text)
                            .child("R"),
                    }
                })
                .child(div().text_sm().child("RustyWallpaper"))
                .into_any_element(),
        );
        // the five page entries of LiteWallpaper's sidebar: Wallpaper and Preferences are
        // live pages; Playlists/Desktop/Widgets stay drawn disabled (no page behind them yet)
        for (i, name) in ["Wallpaper", "Playlists", "Preferences", "Desktop", "Widgets"]
            .into_iter()
            .enumerate()
        {
            let r = ctl(180 + i as i32);
            let page_id = [layout::PAGE_WALLPAPER, -1, layout::PAGE_PREFERENCES, -1, -1][i];
            let on = self.page == page_id && page_id >= 0;
            let mut row = div()
                .id(("nav", i))
                .absolute()
                .left(px(r.x))
                .top(px(r.y))
                .w(px(r.w))
                .h(px(r.h))
                .rounded(px(6.))
                .px_2()
                .flex()
                .items_center()
                .text_sm()
                .child(name.to_string());
            row = if on {
                row.relative()
                    .bg(sel)
                    .text_color(fg)
                    .child(selection_pill(accent))
            } else if page_id >= 0 {
                row.text_color(muted)
                    .hover(|s| s.bg(hover))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.page = page_id;
                        cx.notify();
                    }))
            } else {
                row.text_color(faint)
            };
            kids.push(row.into_any_element());
        }
        kids.push(
            div()
                .absolute()
                .left(px(14.))
                .top(px(TB + sc.library_title_y))
                .h(px(18.))
                .flex()
                .items_center()
                .gap_2()
                .child(div().text_xs().text_color(muted).child("LIBRARY"))
                .child(
                    div()
                        .text_xs()
                        .text_color(faint)
                        .child(format!("{}", self.videos.len())),
                )
                .into_any_element(),
        );
        kids.push(
            at(ctl(140))
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .px_2()
                .flex()
                .items_center()
                .child(Input::new(&self.search_state).appearance(false).px_0())
                .into_any_element(),
        );
        let sort_label = ["Manual", "Name", "Size"][self.sort_mode.clamp(0, 2) as usize];
        kids.push(
            at(ctl(141))
                .id("sort-combo")
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .px_2()
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .hover(|s| s.bg(sel))
                .child(div().text_xs().text_color(muted).child(sort_label))
                .child(glyph('\u{E70D}', 12., muted))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.sort_mode = (this.sort_mode + 1) % 3;
                    cx.notify();
                }))
                .into_any_element(),
        );
        for (i, name) in ["All", "Favorites", "Pinned"].into_iter().enumerate() {
            let r = ctl(196 + i as i32);
            let on = self.filter_mode == i as i32;
            let mut pill = div()
                .id(("filter", i))
                .absolute()
                .left(px(r.x))
                .top(px(r.y))
                .w(px(r.w))
                .h(px(r.h))
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .hover(|s| s.bg(hover))
                .child(name)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.filter_mode = i as i32;
                    cx.notify();
                }));
            pill = if on {
                pill.bg(sel).text_color(fg)
            } else {
                pill.text_color(faint)
            };
            kids.push(pill.into_any_element());
        }

        // library rows: LiteWallpaper's 68 px LIBRARY_ROW_HEIGHT, filtered by the
        // search field + pill and ordered by the sort combo (indices into `videos`)
        let list_r = ctl(110);
        let query = self
            .search_state
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        let playing_path = self
            .playing
            .as_ref()
            .filter(|pl| pl.active())
            .map(|pl| PathBuf::from(pl.path.clone()));
        let mut visible: Vec<usize> = self
            .videos
            .iter()
            .enumerate()
            .filter(|(_, v)| {
                let name = v
                    .file_name()
                    .map(|n| n.to_string_lossy().to_ascii_lowercase())
                    .unwrap_or_default();
                if !query.is_empty() && !name.contains(&query) {
                    return false;
                }
                match self.filter_mode {
                    1 => self.recent_paths.contains(v),
                    2 => playing_path.as_ref().is_some_and(|pp| pp == *v),
                    _ => true,
                }
            })
            .map(|(i, _)| i)
            .collect();
        match self.sort_mode {
            1 => visible.sort_by(|&a, &b| {
                let na = self.videos[a]
                    .file_name()
                    .map(|n| n.to_string_lossy().to_ascii_lowercase())
                    .unwrap_or_default();
                let nb = self.videos[b]
                    .file_name()
                    .map(|n| n.to_string_lossy().to_ascii_lowercase())
                    .unwrap_or_default();
                na.cmp(&nb)
            }),
            2 => visible.sort_by_key(|&i| {
                std::cmp::Reverse(
                    self.videos[i].metadata().map(|m| m.len()).unwrap_or(0),
                )
            }),
            _ => {}
        }
        let rows: Vec<AnyElement> = visible
            .iter()
            .map(|&i| {
                let video = &self.videos[i];
                let name = video
                    .file_name()
                    .map(|x| x.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let poster = poster_path(video);
                let has_poster = poster.exists();
                let size = video
                    .metadata()
                    .map(|m| format!("{:.1} MB", m.len() as f64 / 1_048_576.0))
                    .unwrap_or_default();
                let chosen = self.selected == Some(i);
                let row = h_flex()
                    .id(("librow", i))
                    .relative()
                    .w_full()
                    .flex_none()
                    .h(px(layout::LIBRARY_ROW_HEIGHT))
                    .gap_2()
                    .items_center()
                    .px_2()
                    .rounded(px(6.))
                    .when(chosen, |d| d.bg(sel).child(selection_pill(accent)))
                    .when(!chosen, |d| d.hover(|s| s.bg(hover)))
                    .child(
                        div()
                            .w(px(48.))
                            .h(px(48.))
                            .flex_none()
                            .rounded(px(4.))
                            .overflow_hidden()
                            .bg(hover)
                            .when(has_poster, |d| {
                                d.child(
                                    img(poster.clone())
                                        .w_full()
                                        .h_full()
                                        .object_fit(ObjectFit::Cover),
                                )
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_1()
                            .overflow_hidden()
                            .child(div().text_sm().truncate().child(name.clone()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .truncate()
                                    .child(if size.is_empty() {
                                        "Video".to_string()
                                    } else {
                                        format!("Video · {size}")
                                    }),
                            ),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.selected = Some(i);
                        cx.notify();
                    }));
                row.into_any_element()
            })
            .collect();
        kids.push(
            v_flex()
                .id("library-list")
                .absolute()
                .left(px(list_r.x))
                .top(px(list_r.y))
                .w(px(list_r.w))
                .h(px(list_r.h))
                .overflow_y_scroll()
                .gap_1()
                .children(rows)
                .into_any_element(),
        );

        // library utility row + Add wallpaper (Segoe Fluent glyphs: refresh, open folder,
        // chevron up/down, close)
        let util: [(i32, char); 5] = [
            (142, '\u{E72C}'),
            (143, '\u{E8F4}'),
            (144, '\u{E70E}'),
            (145, '\u{E70D}'),
            (111, '\u{E711}'),
        ];
        for (k, (id, code)) in util.into_iter().enumerate() {
            let r = ctl(id);
            kids.push(
                div()
                    .id(("util", k))
                    .absolute()
                    .left(px(r.x))
                    .top(px(r.y))
                    .w(px(r.w))
                    .h(px(r.h))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(muted)
                    .hover(|s| s.bg(hover))
                    .child(glyph(code, 12., muted))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| match k {
                        0 => this.refresh(cx),
                        1 => open_folder(&library_dir()),
                        2 => {
                            if let Some(i) = this.selected {
                                this.selected = Some(i.saturating_sub(1));
                                cx.notify();
                            }
                        }
                        3 => {
                            if let Some(i) = this.selected {
                                if i + 1 < this.videos.len() {
                                    this.selected = Some(i + 1);
                                    cx.notify();
                                }
                            }
                        }
                        _ => this.stop(cx),
                    }))
                    .into_any_element(),
            );
        }
        kids.push(
            at(ctl(100))
                .child(
                    Button::new("add-wallpaper")
                        .label("+ Add wallpaper")
                        .w_full()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            open_folder(&library_dir());
                            this.refresh(cx);
                        })),
                )
                .into_any_element(),
        );

        // ---------- center + right: wallpaper page body, or the Preferences page ----------
        if self.page == layout::PAGE_PREFERENCES {
            kids.extend(self.render_preferences(&sc, &ctl, &at, &cap, &head, cx));
        } else {
        let preview_r = layout::Rect::new(
            sc.center.x + sc.preview.x,
            sc.center.y + sc.preview.y + TB,
            sc.preview.w,
            sc.preview.h,
        );
        let mut preview = at(preview_r)
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .bg(hover);
        match sel_poster.as_ref() {
            Some(poster) if poster.exists() => {
                preview = preview.child(
                    img(poster.clone())
                        .w_full()
                        .h_full()
                        .object_fit(ObjectFit::Cover),
                )
            }
            _ => {
                preview = preview
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().text_sm().text_color(muted).child("No wallpaper selected"))
            }
        }
        kids.push(preview.into_any_element());
        let info_r = layout::Rect::new(
            sc.center.x + sc.information.x,
            sc.center.y + sc.information.y + TB,
            sc.information.w,
            sc.information.h,
        );
        kids.push(
            at(info_r)
                .rounded(px(10.))
                .border_1()
                .border_color(border)
                .bg(p.content_bg)
                .px_4()
                .flex()
                .flex_col()
                .justify_center()
                .gap_1()
                .child(div().text_sm().truncate().child(if sel_name.is_empty() {
                    "No wallpaper selected".to_string()
                } else {
                    sel_name.clone()
                }))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(format!("{sel_ext} · {sel_size:.1} MB")),
                )
                .into_any_element(),
        );

        // ---------- right: inspector ----------
        kids.push(
            at(layout::Rect::new(sc.right.x, sc.right.y + TB, sc.right.w, sc.right.h))
                .rounded(px(10.))
                .border_1()
                .border_color(border)
                .bg(p.content_bg)
                .into_any_element(),
        );
        for (i, (id, label)) in [(270, "Playback"), (271, "Adjust")].into_iter().enumerate() {
            let r = ctl(id);
            let on = self.inspector_tab == i as i32;
            let mut tab = div()
                .id(("itab", i))
                .absolute()
                .left(px(r.x))
                .top(px(r.y))
                .w(px(r.w))
                .h(px(r.h))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.inspector_tab = i as i32;
                    cx.notify();
                }));
            tab = if on {
                tab.bg(p.tab_active).text_color(fg)
            } else {
                tab.text_color(muted).hover(|s| s.bg(hover))
            };
            kids.push(tab.into_any_element());
        }

        if self.inspector_tab == layout::INSPECTOR_TAB_PLAYBACK {
            let x = ctl(104).x;
            kids.push(head(x, ctl(104).y - 32.0, "Display"));
            kids.push(cap(x, ctl(104).y - 13.0, "TARGET"));
            let target_label = if self.settings.target == "primary" {
                "Primary display"
            } else {
                "All displays"
            };
            kids.push(
                at(ctl(104))
                    .id("target-combo")
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .hover(|s| s.bg(sel))
                    .child(target_label)
                    .child(glyph('\u{E70D}', 12., muted))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.settings.target = if this.settings.target == "primary" {
                            "all".into()
                        } else {
                            "primary".into()
                        };
                        save_settings(&this.settings);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
            kids.push(cap(x, ctl(255).y - 13.0, "MONITOR MODE"));
            let mode_label = if self.settings.monitor_mode == "span" {
                "Span (one picture)"
            } else {
                "Per-Monitor (Independent)"
            };
            kids.push(
                at(ctl(255))
                    .id("monitor-mode-combo")
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .hover(|s| s.bg(sel))
                    .child(mode_label)
                    .child(glyph('\u{E70D}', 12., muted))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.settings.monitor_mode =
                            if this.settings.monitor_mode == "span" {
                                "per-monitor".into()
                            } else {
                                "span".into()
                            };
                        save_settings(&this.settings);
                        let mode = this.settings.monitor_mode.clone();
                        cx.spawn(async move |this, cx| {
                            let _ = cx
                                .background_executor()
                                .spawn(async move { engine::set_monitor_mode(&mode) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.playing = engine::status();
                                cx.notify();
                            });
                        })
                        .detach();
                        cx.notify();
                    }))
                    .into_any_element(),
            );
            kids.push(cap(x, ctl(245).y - 12.0, "FIT MODE"));
            for (k, name) in ["Fill", "Fit", "Stretch", "Center"].into_iter().enumerate() {
                let r = ctl([245, 246, 247, 254][k]);
                let f = [Fit::Fill, Fit::Fit, Fit::Stretch, Fit::Center][k];
                let on = self.fit == f;
                kids.push(
                    at(r)
                        .child(
                            Button::new(("fit", k))
                                .label(name)
                                .when(on, |b| b.primary())
                                .w_full()
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.fit = f;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                );
            }
            // Motion heading, then SPEED label on the pills' row (slider directly below).
            kids.push(head(x, ctl(272).y - 22.0, "Motion"));
            kids.push(cap(x, ctl(272).y + 3.0, "SPEED"));
            let sp = self.settings.speed;
            kids.push(
                at(ctl(272))
                    .id("speed-1x")
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(muted)
                    .hover(|s| s.bg(hover))
                    .child("1×")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.settings.speed = 1.0;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
            kids.push(
                at(ctl(249))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .child(format!("{sp:.2}"))
                    .into_any_element(),
            );
            let sr = ctl(248);
            let frac = (((sp.clamp(0.25, 2.0) - 0.25) / 1.75) as f32).clamp(0.0, 1.0);
            kids.push(
                at(sr)
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(4.))
                            .rounded(px(2.))
                            .bg(border)
                            .child(
                                div()
                                    .absolute()
                                    .left(px(0.))
                                    .top(px(0.))
                                    .h(px(4.))
                                    .w(px(frac * sr.w))
                                    .rounded(px(2.))
                                    .bg(accent),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(frac * sr.w - 6.))
                                    .top(px(-4.))
                                    .w(px(12.))
                                    .h(px(12.))
                                    .rounded(px(6.))
                                    .bg(accent),
                            ),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            let fx = ((f32::from(ev.position.x) - sr.x) / sr.w).clamp(0.0, 1.0);
                            this.settings.speed = (((0.25 + fx * 1.75) * 20.0).round() / 20.0) as f64;
                            cx.notify();
                        }),
                    )
                    .into_any_element(),
            );
            kids.push(head(x, ctl(256).y - 28.0, "Performance"));
            kids.push(cap(x, ctl(256).y - 12.0, "FRAME RATE CAP (FPS)"));
            for (k, fps) in [None, Some(30u32), Some(60), Some(120)].into_iter().enumerate() {
                let r = ctl(256 + k as i32);
                let on = self.settings.max_fps == fps;
                let label = match fps {
                    None => "Native".to_string(),
                    Some(v) => v.to_string(),
                };
                kids.push(
                    at(r)
                        .child(
                            Button::new(("fps", k))
                                .label(label)
                                .when(on, |b| b.primary())
                                .w_full()
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.settings.max_fps = fps;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                );
            }
            kids.push(cap(x, ctl(273).y - 12.0, "CROSSFADE TRANSITION"));
            for (k, (ms, label)) in [(0u64, "Off"), (300, "0.3s"), (500, "0.5s"), (1000, "1s")]
                .into_iter()
                .enumerate()
            {
                let r = ctl(273 + k as i32);
                let on = self.settings.transition_ms == ms;
                kids.push(
                    at(r)
                        .child(
                            Button::new(("xfade", k))
                                .label(label)
                                .when(on, |b| b.primary())
                                .w_full()
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.settings.transition_ms = ms;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                );
            }
            // External sources are tertiary: quiet text buttons, not full settings pills.
            kids.push(cap(
                x,
                ctl(layout::WALLPAPER_SOURCE_BASE).y - 12.0,
                "GET MORE WALLPAPERS",
            ));
            for (k, src) in social_links::WallpaperSources::all
                .into_iter()
                .enumerate()
            {
                let r = ctl(layout::WALLPAPER_SOURCE_BASE + k as i32);
                kids.push(
                    at(r)
                        .child(
                            Button::new(("src", k))
                                .label(src.name)
                                .w_full()
                                .on_click(cx.listener(move |_, _: &ClickEvent, _, _| {
                                    let _ = Command::new("cmd")
                                        .args(["/C", "start", "", src.url])
                                        .spawn();
                                })),
                        )
                        .into_any_element(),
                );
            }
        }

        if self.inspector_tab == layout::INSPECTOR_TAB_ADJUST {
            let names = ["Brightness", "Contrast", "Saturation", "Hue", "Sharpness"];
            for i in 0..5usize {
                let r = ctl(130 + i as i32);
                let v = self.settings.visual[i] as f32;
                let frac = ((v + 100.0) / 200.0).clamp(0.0, 1.0);
                kids.push(
                    div()
                        .absolute()
                        .left(px(r.x - 84.))
                        .top(px(r.y + 4.))
                        .text_xs()
                        .text_color(muted)
                        .child(names[i])
                        .into_any_element(),
                );
                kids.push(
                    at(r)
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .relative()
                                .w_full()
                                .h(px(4.))
                                .rounded(px(2.))
                                .bg(border)
                                .child(
                                    div()
                                        .absolute()
                                        .left(px(0.))
                                        .top(px(0.))
                                        .h(px(4.))
                                        .w(px(frac * r.w))
                                        .rounded(px(2.))
                                        .bg(accent),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .left(px(frac * r.w - 6.))
                                        .top(px(-4.))
                                        .w(px(12.))
                                        .h(px(12.))
                                        .rounded(px(6.))
                                        .bg(accent),
                                ),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                let fx = ((f32::from(ev.position.x) - r.x) / r.w).clamp(0.0, 1.0);
                                this.settings.visual[i] =
                                    (((fx * 200.0 - 100.0) / 5.0).round() * 5.0) as f64;
                                cx.notify();
                            }),
                        )
                        .into_any_element(),
                );
                kids.push(
                    at(ctl(225 + i as i32))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(border)
                        .bg(hover)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .child(format!("{v:.0}"))
                        .into_any_element(),
                );
            }
            kids.push(
                at(ctl(135))
                    .child(
                        Button::new("adjust-reset")
                            .label("Reset")
                            .w_full()
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.settings.visual = [0.0; 5];
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }
        } // wallpaper page body

        // ---------- footer ----------
        let fr = sc.footer;
        kids.push(
            at(layout::Rect::new(fr.x, fr.y + TB, fr.w, fr.h))
                .border_t_1()
                .border_color(border)
                .into_any_element(),
        );
        let th = layout::Rect::new(20.0, fr.y + TB + 16.0, 64.0, 40.0);
        let mut thumb = at(th).rounded(px(4.)).overflow_hidden().bg(hover);
        if let Some(poster) = sel_poster.as_ref() {
            if poster.exists() {
                thumb = thumb.child(
                    img(poster.clone())
                        .w_full()
                        .h_full()
                        .object_fit(ObjectFit::Cover),
                );
            }
        }
        kids.push(thumb.into_any_element());
        let status_line = match &self.playing {
            Some(pl) if pl.active() => pl.status_text(),
            _ => "Nothing playing — the static wallpaper shows".to_string(),
        };
        let detail = match &self.playing {
            Some(pl) if pl.active() => {
                let mut d = format!("{} outputs · {} presents", pl.outputs, pl.presents);
                if let Some(n) = &self.note {
                    d.push_str(&format!(" · {n}"));
                }
                d
            }
            _ => self
                .note
                .clone()
                .unwrap_or_else(|| "Pick a wallpaper in the library and press Apply".to_string()),
        };
        let paused = self.playing.as_ref().map(|p| p.paused).unwrap_or(false);
        kids.push(
            at(ctl(108))
                .flex()
                .items_center()
                .text_sm()
                .truncate()
                .child(status_line)
                .into_any_element(),
        );
        kids.push(
            at(ctl(109))
                .flex()
                .items_center()
                .text_xs()
                .text_color(muted)
                .truncate()
                .child(detail)
                .into_any_element(),
        );
        kids.push(
            at(ctl(101))
                .flex()
                .items_center()
                .child(
                    Button::new("apply")
                        .primary()
                        .label("Apply")
                        .w_full()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.apply(cx);
                        })),
                )
                .into_any_element(),
        );
        kids.push(
            at(ctl(102))
                .flex()
                .items_center()
                .child(
                    Button::new("pause")
                        .label(if paused { "Resume" } else { "Pause" })
                        .w_full()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.toggle_pause(cx);
                        })),
                )
                .into_any_element(),
        );
        kids.push(
            at(ctl(103))
                .flex()
                .items_center()
                .child(
                    Button::new("restore")
                        .label("Restore")
                        .w_full()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.stop(cx);
                        })),
                )
                .into_any_element(),
        );
        kids.push(
            at(ctl(175))
                .child(
                    Button::new("refresh")
                        .label("⟳")
                        .w_full()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.refresh(cx);
                        })),
                )
                .into_any_element(),
        );

        let state_short = match &self.playing {
            Some(pl) if pl.active() => pl.status_text(),
            _ => "idle".to_string(),
        };

        v_flex()
            .size_full()
            .bg(p.window_bg)
            .text_color(fg)
            .track_focus(&self.focus)
            .child(
                TitleBar::new().bg(p.window_bg).child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .gap_2()
                        // the page title sits past the sidebar column, as in LiteWallpaper
                        .child(div().w(px(sc.sidebar.w)).flex_none())
                        .child(div().text_sm().child(if self.page == layout::PAGE_PREFERENCES {
                            "Preferences"
                        } else {
                            "Wallpaper"
                        }))
                        .child(div().flex_1())
                        .child(div().text_xs().text_color(muted).child(state_short)),
                ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .children(kids),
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
    // Kit buttons read the legacy `tokens` snapshot, not `colors` (button.rs
    // `tokens.button_primary`): rebuild tokens from colors so primary buttons wear
    // the palette accent instead of the kit default. `background` is in colors too,
    // so the root-plugin paint above is preserved.
    t.tokens = t.colors.clone().into();
    t.tokens.background = p.window_bg.into();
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
                    size(px(1280.), px(780.)),
                    cx,
                ))),
                window_min_size: Some(size(px(1100.), px(660.))),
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
