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
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Theme, ThemeMode, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use fit::Fit;
use glass::{Glass, Poll};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState, SliderValue};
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
    sync_library_json(&videos);
    videos
}

/// The poster the engine should use for `video`: the generated PNG beside the
/// library when present, else the video path itself (always a real file).
fn poster_path_for(video: &Path) -> String {
    let poster = state::dir().join("posters").join(format!(
        "{}.png",
        video.file_stem().map(|s| s.to_string_lossy()).unwrap_or_default()
    ));
    if poster.is_file() {
        poster.to_string_lossy().into_owned()
    } else {
        video.to_string_lossy().into_owned()
    }
}

/// The engine validates playlist items against `Library/library.json`
/// (path/bytes/revision, revision = FILETIME last-write as a decimal string).
/// Nothing else writes that file, so the studio — which owns the scan — maintains it.
fn sync_library_json(videos: &[PathBuf]) {
    const FILETIME_EPOCH_OFFSET_100NS: u64 = 116_444_736_000_000_000;
    let mut items = Vec::with_capacity(videos.len());
    for p in videos {
        let Ok(meta) = std::fs::metadata(p) else { continue };
        let revision = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| (d.as_nanos() / 100 + FILETIME_EPOCH_OFFSET_100NS as u128).to_string())
            .unwrap_or_default();
        items.push(serde_json::json!({
            "path": p.to_string_lossy(),
            "bytes": meta.len(),
            "revision": revision,
            "kind": "video",
            // validate_assignment absolutizes the poster unconditionally, so it
            // must be a real path: the generated poster when we have one, else the video
            "poster": poster_path_for(p),
        }));
    }
    let dir = state::dir().join("Library");
    let _ = std::fs::create_dir_all(&dir);
    let doc = serde_json::json!({ "items": items });
    if let Ok(text) = serde_json::to_string_pretty(&doc) {
        let _ = std::fs::write(dir.join("library.json"), text);
    }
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

fn this_secs(secs: u32) -> String {
    if secs >= 3600 {
        format!("{:.0}h", secs as f64 / 3600.0)
    } else if secs >= 60 {
        format!("{}m", secs / 60)
    } else {
        format!("{secs}s")
    }
}

/// Writes the playlist form fields (interval/shuffle/loop) into the selected playlist.
fn playlist_save_form(this: &mut Studio) {
    if let Some(idx) = this.playlist_sel {
        if let Some(pl) = this.playlists.get_mut(idx) {
            pl.seconds = this.playlist_secs;
            pl.shuffle = this.playlist_shuffle;
            pl.looped = this.playlist_looped;
            let lists = this.playlists.clone();
            save_playlists(&lists);
        }
    }
}

/// One playlist as stored in `playlists.json` — the exact document the engine's
/// `playlists::load_playlists` reads (id/name/items/seconds/shuffle/loop), so the studio
/// edits the same file the runtime rotates from.
#[derive(Clone)]
struct PlaylistDoc {
    id: String,
    name: String,
    items: Vec<PathBuf>,
    seconds: u32,
    shuffle: bool,
    looped: bool,
}

fn load_playlists() -> Vec<PlaylistDoc> {
    let file = state::dir().join("playlists.json");
    let Ok(text) = std::fs::read_to_string(&file) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    let Some(array) = value.as_array() else {
        return Vec::new();
    };
    array
        .iter()
        .filter_map(|item| {
            Some(PlaylistDoc {
                id: item.get("id")?.as_str()?.to_string(),
                name: item.get("name")?.as_str()?.to_string(),
                items: item
                    .get("items")?
                    .as_array()?
                    .iter()
                    .filter_map(|p| p.as_str().map(PathBuf::from))
                    .collect(),
                seconds: item.get("seconds").and_then(|v| v.as_u64()).unwrap_or(60) as u32,
                shuffle: item.get("shuffle").and_then(|v| v.as_bool()).unwrap_or(false),
                looped: item.get("loop").and_then(|v| v.as_bool()).unwrap_or(true),
            })
        })
        .collect()
}

fn save_playlists(lists: &[PlaylistDoc]) {
    let array: Vec<serde_json::Value> = lists
        .iter()
        .map(|pl| {
            serde_json::json!({
                "id": pl.id,
                "name": pl.name,
                "items": pl.items.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>(),
                "seconds": pl.seconds,
                "shuffle": pl.shuffle,
                "loop": pl.looped,
            })
        })
        .collect();
    let _ = std::fs::write(
        state::dir().join("playlists.json"),
        serde_json::to_string_pretty(&serde_json::Value::Array(array)).unwrap_or_default(),
    );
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
    /// Audio: mute the wallpaper when another app is playing audio
    #[serde(default = "yes")]
    audio_mute_other: bool,
    /// Audio: mute the wallpaper while a fullscreen app runs
    #[serde(default = "yes")]
    audio_mute_fullscreen: bool,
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
            audio_mute_other: true,
            audio_mute_fullscreen: true,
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
        "audio": {"muted": true, "volume": 50, "auto_mute_other_audio": s.audio_mute_other, "auto_mute_fullscreen": s.audio_mute_fullscreen},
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
    /// Playlists page: all playlists from `playlists.json` (the engine's file) + selection
    playlists: Vec<PlaylistDoc>,
    playlist_sel: Option<usize>,
    /// Playlists page: interval (seconds) + shuffle + loop toggles for the edit form
    playlist_secs: u32,
    playlist_shuffle: bool,
    playlist_looped: bool,
    /// Performance page: presents at the previous poll (for the presents/s readout)
    perf_prev_presents: u64,
    perf_prev_at: std::time::Instant,
    /// Inspector: scroll offset state for Playback/Adjust (content is taller than the panel)
    inspector_scroll: ScrollHandle,
    /// Inspector drawer: the open Target / Monitor-mode selector popup (its window)
    drawer: Option<AnyWindowHandle>,
    drawer_for: Option<usize>,
    drawer_cell: Arc<std::sync::Mutex<Option<String>>>,
    /// Painted field rects for the two selector fields, index = `drawer_for` value.
    /// One cell per field: a shared cell let the fields overwrite each other's
    /// anchor, so the popup opened under whichever painted last.
    field_bounds: [Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>; 2],
    /// Inspector sliders: speed (0.25-2.0, step 0.05) + the five Adjust values (-100..100, step 5).
    /// SliderState's `set_value` notifies, so renders here stay in sync with drags.
    speed_slider: Entity<SliderState>,
    /// Visual sliders, index-aligned with Settings::visual (brightness..sharpness).
    visual_sliders: Vec<Entity<SliderState>>,
}

/// Inspector drawer popup: a borderless little window on the studio window's monitor
/// (mirrors rustyfiles' select_box: click-away and focus-loss dismiss it; a picked
/// value lands in the shared cell and the studio's poll consumes it).
struct DrawerView {
    options: Rc<Vec<String>>,
    value: String,
    cell: Arc<std::sync::Mutex<Option<String>>>,
    focus: FocusHandle,
    main: AnyWindowHandle,
    done: bool,
    _lost: Subscription,
    _keys: Subscription,
}

impl DrawerView {
    fn new(options: Vec<String>, value: String, cell: Arc<std::sync::Mutex<Option<String>>>, main: AnyWindowHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let lost_view = cx.weak_entity();
        let lost: Subscription = cx.observe_window_activation(window, move |_, window, cx| {
            if !window.is_window_active() {
                let _ = lost_view.update(cx, |this, cx| this.dismiss(cx));
            }
        });
        Self {
            options: Rc::new(options),
            value,
            cell,
            focus,
            main,
            done: false,
            _lost: lost,
            _keys: Subscription::new(|| {}),
        }
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        if self.done {
            return;
        }
        self.done = true;
        let main = self.main;
        cx.defer(move |cx| {
            let _ = main.update(cx, |_, window, _| window.remove_window());
        });
    }
}

impl Render for DrawerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = current_palette(cx);
        let cell = self.cell.clone();
        v_flex()
            .size_full()
            .p(px(6.))
            .gap_0p5()
            .rounded(px(8.))
            .border_1()
            .border_color(p.border)
            .bg(p.card_bg)
            .shadow_lg()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.dismiss(cx);
                }
            }))
            .children(self.options.iter().enumerate().map(|(ix, opt)| {
                let on = *opt == self.value;
                let picked = (cell.clone(), opt.clone());
                div()
                    .id(ix)
                    .h(px(30.))
                    .px_3()
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .bg(if on { p.selection } else { p.tile_bg })
                    .hover(|s| s.bg(p.tile_hover))
                    .text_color(p.text)
                    .child(opt.clone())
                    .when(on, |d| d.child(glyph('\u{E73E}', 14., p.accent)))
                    .block()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Ok(mut slot) = picked.0.lock() {
                            *slot = Some(picked.1.clone());
                        }
                        this.done = true;
                        let main = this.main;
                        cx.defer(move |cx| {
                            let _ = main.update(cx, |_, window, _| window.remove_window());
                        });
                    }))
            }))
    }
}

fn current_palette(cx: &mut App) -> Palette {
    match cx.global::<Theme>().mode {
        ThemeMode::Dark => Palette::dark(),
        ThemeMode::Light => Palette::light(),
    }
}

impl Studio {
    fn new(look: Look, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings0 = load_settings();
        let speed_slider = cx.new(|_| {
            SliderState::new()
                .min(0.25)
                .max(2.0)
                .step(0.05)
                .default_value(SliderValue::Single(settings0.speed as f32))
        });
        let visual_sliders: Vec<Entity<SliderState>> = settings0
            .visual
            .iter()
            .map(|&v| {
                cx.new(|_| {
                    SliderState::new()
                        .min(-100.0)
                        .max(100.0)
                        .step(5.0)
                        .default_value(SliderValue::Single(v as f32))
                })
            })
            .collect::<Vec<_>>();
        // the status poll: state.json is written by the engine, not by this process
        cx.spawn(async move |this, cx| {
            let mut lib_stamp: Option<std::time::SystemTime> = None;
            loop {
                cx.background_executor().timer(Duration::from_millis(1200)).await;
                let now = cx.background_executor().spawn(async { engine::status() }).await;
                // folder watch, poll-style: library dir mtime changed -> rescan
                let stamp = std::fs::metadata(library_dir())
                    .and_then(|m| m.modified())
                    .ok();
                let changed = stamp.is_some() && stamp != lib_stamp;
                if changed {
                    lib_stamp = stamp;
                }
                let alive = this.update(cx, |this, cx| {
                    // a drawer pick lands here: the popup window only writes its label
                    this.apply_drawer_pick(cx);
                    if this.playing != now {
                        this.playing = now;
                        cx.notify();
                    }
                    if changed {
                        this.refresh(cx);
                    }
                });
                if alive.is_err() {
                    break;
                }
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
        let playlists = load_playlists();
        let playlist_sel = (!playlists.is_empty()).then_some(0);
        let (playlist_secs, playlist_shuffle, playlist_looped) = playlists
            .first()
            .map(|pl| (pl.seconds, pl.shuffle, pl.looped))
            .unwrap_or((60, false, true));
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
        // Inspector sliders: drag anywhere on the track (components) drives settings.
        cx.subscribe(&speed_slider, |this, _, ev: &SliderEvent, cx| match ev {
            &SliderEvent::Change(SliderValue::Single(v)) => {
                this.settings.speed = v as f64;
                cx.notify();
            }
            &SliderEvent::Release(SliderValue::Single(v)) => {
                this.settings.speed = v as f64;
                save_settings(&this.settings);
                cx.notify();
            }
            _ => {}
        })
        .detach();
        for (i, st) in visual_sliders.iter().enumerate() {
            cx.subscribe(st, move |this, _, ev: &SliderEvent, cx| match ev {
                &SliderEvent::Change(SliderValue::Single(v)) => {
                    this.settings.visual[i] = v as f64;
                    cx.notify();
                }
                &SliderEvent::Release(SliderValue::Single(v)) => {
                    this.settings.visual[i] = v as f64;
                    save_settings(&this.settings);
                    cx.notify();
                }
                _ => {}
            })
            .detach();
        }
        Studio {
            look,
            settings: settings0,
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
            // RW_PAGE lets tests/screenshots open a page directly (0 wallpaper,
            // 1 playlists, 2 preferences, 3 performance); unset = wallpaper.
            page: std::env::var("RW_PAGE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(layout::PAGE_WALLPAPER),
            search_state,
            _search_sub: search_sub,
            sort_mode: 0,
            filter_mode: 0,
            recent_paths: recent_paths(),
            pause_app_state,
            _pause_app_sub: pause_app_sub,
            playlists,
            // first playlist selected up front so the page opens populated
            playlist_sel,
            playlist_secs,
            playlist_shuffle,
            playlist_looped,
            perf_prev_presents: 0,
            perf_prev_at: std::time::Instant::now(),
            inspector_scroll: ScrollHandle::new(),
            drawer: None,
            drawer_for: None,
            drawer_cell: Arc::new(std::sync::Mutex::new(None)),
            field_bounds: [
                Arc::new(std::sync::Mutex::new(None)),
                Arc::new(std::sync::Mutex::new(None)),
            ],
            speed_slider,
            visual_sliders,
        }
    }

    /// Consume the drawer popup's picked value (written there while it was open).
    fn take_drawer_value(&mut self) -> Option<String> {
        let mut slot = self.drawer_cell.lock().ok()?;
        slot.take()
    }

    /// Applies a drawer pick to the control it belongs to and closes the popup.
    /// The popup only writes the label; the studio owns the state, so the poll
    /// consumes it (the drawer's own window has no path back into the studio).
    fn apply_drawer_pick(&mut self, cx: &mut Context<Self>) {
        let Some(pick) = self.take_drawer_value() else { return };
        match self.drawer_for {
            Some(0) => {
                self.settings.target = if pick == "All displays" {
                    "all".to_string()
                } else if pick == "Primary display" {
                    "primary".to_string()
                } else {
                    // Label is "Monitor N (W×H)" with N 1-based, built at open time.
                    pick.strip_prefix("Monitor ")
                        .and_then(|rest| rest.split(' ').next())
                        .and_then(|n| n.parse::<usize>().ok())
                        .map(|n| format!("m{}", n.saturating_sub(1)))
                        .unwrap_or_else(|| "all".to_string())
                };
                save_settings(&self.settings);
            }
            Some(1) => {
                self.settings.monitor_mode = if pick == "Span (one picture)" {
                    "span".to_string()
                } else {
                    "per-monitor".to_string()
                };
                save_settings(&self.settings);
                let mode = self.settings.monitor_mode.clone();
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
            }
            _ => {}
        }
        if let Some(old) = self.drawer.take() {
            cx.defer(move |cx| {
                let _ = old.update(cx, |_, window, _| window.remove_window());
            });
        }
        self.drawer_for = None;
        cx.notify();
    }

    /// One Fluent SettingsCard: a hover-tinted card on the card layer with the
    /// title and description on top and the control on its own row beneath,
    /// right-aligned. The inspector is only ~316-360 px wide, so the sideways
    /// Windows layout (words left, control right) overflows: descriptions ran
    /// off the card and wide controls (the fit row, the speed slider) fell
    /// outside the panel entirely. Stacked, every control fits full-width and
    /// descriptions wrap instead of clipping mid-word.
    fn settings_card(p: &Palette, title: &str, desc: &str, control: AnyElement) -> AnyElement {
        v_flex()
            .w_full()
            .px_4()
            .pt_3()
            .pb_3()
            .gap_2()
            .rounded(px(8.))
            .bg(p.tile_bg)
            .border_1()
            .border_color(p.border)
            .hover(|s| s.bg(p.tile_hover))
            .child(
                v_flex()
                    .w_full()
                    .gap_0p5()
                    .text_sm()
                    .text_color(p.text)
                    .child(title.to_string())
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(desc.to_string()),
                    ),
            )
            .child(h_flex().w_full().justify_end().child(control))
            .into_any_element()
    }

    /// Section heading inside the inspector body (small, semibold, above its cards).
    fn settings_section(p: &Palette, title: &str) -> AnyElement {
        div()
            .pt_5()
            .pb_1()
            .text_sm()
            .text_color(p.text)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(title.to_string())
            .into_any_element()
    }

    /// One segment of a segmented control (no colour from the kit's Button):
    /// selected = `p.selection` fill + `p.text`; idle = muted, hover fill.
    fn segment(p: &Palette, id: impl Into<ElementId>, label: &str, on: bool, cx: &mut Context<Self>, pick: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> AnyElement {
        div()
            .id(id)
            .flex_1()
            .h(px(28.))
            .rounded(px(6.))
            .border_1()
            .border_color(if on { p.selection_border } else { p.border })
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .bg(if on { p.selection } else { p.tile_bg })
            .text_color(if on { p.text } else { p.text_secondary })
            .hover(|s| s.bg(p.tile_hover))
            .child(label.to_string())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)))
            .into_any_element()
    }

    /// Fit as four icon segments: the picture frame (outer box) with the
    /// wallpaper's shape inside it (inner box) — fill = image overflows the
    /// frame, fit = fully inside, stretch = fills exactly, center = centred
    /// native size. Drawn divs, not glyphs: no font icon says "fill" clearly.
    fn fit_segment(p: &Palette, kind: Fit, on: bool, label: &str, cx: &mut Context<Self>) -> AnyElement {
        let inner = match kind {
            // frame 14x9; fill image 16x11 (overflows), fit 10x6, stretch 14x9 exact, center 9x6
            Fit::Fill => div().w(px(16.)).h(px(11.)).rounded(px(1.)).bg(p.accent),
            Fit::Fit => div().w(px(10.)).h(px(6.)).rounded(px(1.)).bg(p.accent),
            Fit::Stretch => div().w(px(14.)).h(px(9.)).rounded(px(1.)).bg(p.accent),
            Fit::Center => div().w(px(9.)).h(px(6.)).rounded(px(1.)).bg(p.accent),
        };
        div()
            .id(ElementId::Name(format!("fitseg-{label}").into()))
            .flex_1()
            .h(px(28.))
            .rounded(px(6.))
            .border_1()
            .border_color(if on { p.selection_border } else { p.border })
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_0p5()
            .bg(if on { p.selection } else { p.tile_bg })
            .hover(|s| s.bg(p.tile_hover))
            .child(
                div()
                    .w(px(14.))
                    .h(px(9.))
                    .border_1()
                    .border_color(p.text_tertiary)
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .child(inner),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(if on { p.text } else { p.text_secondary })
                    .child(label.to_string()),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.fit = kind;
                cx.notify();
            }))
            .into_any_element()
    }

    /// The selector field (Target / Monitor mode): a bordered box with the
    /// current value and a chevron-down; opens the drawer popup on click.
    /// A canvas records the field's painted rect so the popup can anchor
    /// to it on the next frame.
    fn selector_field(&self, p: &Palette, id: &'static str, which: usize, label: String, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let cell = self.field_bounds[which].clone();
        h_flex()
            .id(id)
            .relative()
            .w_full()
            .h(px(28.))
            .px_2()
            .gap_2()
            .items_center()
            .rounded(px(6.))
            .border_1()
            .border_color(if open { p.selection_border } else { p.border })
            .bg(if open { p.selection } else { p.tile_bg })
            .hover(|s| s.bg(p.tile_hover))
            .text_sm()
            .text_color(p.text)
            .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(label))
            .child(glyph('\u{E70D}', 12., p.text_secondary))
            .child(
                canvas(
                    move |b, _, _| {
                        if let Ok(mut slot) = cell.lock() {
                            *slot = Some(b);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.open_drawer(which, window, cx);
            }))
            .into_any_element()
    }

    /// The inspector's Playback / Adjust tabs as Fluent SettingsCards.
    fn inspector_cards(&self, p: &Palette, monitors: &[(String, u32, u32, bool)], drawer_open: Option<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        if self.inspector_tab == layout::INSPECTOR_TAB_PLAYBACK {
            // ---- Display ----
            out.push(Self::settings_section(p, "Display"));
            let target_label = if self.settings.target == "primary" {
                "Primary display".to_string()
            } else if let Some(idx) = self
                .settings
                .target
                .strip_prefix('m')
                .and_then(|s| s.parse::<usize>().ok())
            {
                monitors
                    .get(idx)
                    .map(|(_, w, h, _)| format!("Monitor {} ({}×{})", idx + 1, w, h))
                    .unwrap_or_else(|| "All displays".into())
            } else {
                "All displays".to_string()
            };
            out.push(Self::settings_card(
                p,
                "Target",
                "Which display(s) the wallpaper shows on.",
                self.selector_field(p, "target-field", 0, target_label, drawer_open == Some(0), cx),
            ));
            let mode_label = if self.settings.monitor_mode == "span" {
                "Span (one picture)".to_string()
            } else {
                "Per-Monitor (Independent)".to_string()
            };
            out.push(Self::settings_card(
                p,
                "Monitor mode",
                "Show one picture per display, or span a single picture across all of them.",
                self.selector_field(p, "monitor-field", 1, mode_label, drawer_open == Some(1), cx),
            ));
            out.push(Self::settings_card(
                p,
                "Fit",
                "How the wallpaper fills each display.",
                h_flex()
                    .w_full()
                    .gap_1()
                    .children([
                        Self::fit_segment(p, Fit::Fill, self.fit == Fit::Fill, "Fill", cx),
                        Self::fit_segment(p, Fit::Fit, self.fit == Fit::Fit, "Fit", cx),
                        Self::fit_segment(p, Fit::Stretch, self.fit == Fit::Stretch, "Stretch", cx),
                        Self::fit_segment(p, Fit::Center, self.fit == Fit::Center, "Center", cx),
                    ])
                    .into_any_element(),
            ));
            // ---- Motion ----
            out.push(Self::settings_section(p, "Motion"));
            out.push(Self::settings_card(
                p,
                "Playback speed",
                "How fast the wallpaper plays. 1× is normal speed.",
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .w(px(40.))
                            .flex_none()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(format!("{:.2}×", self.settings.speed)),
                    )
                    .child(Slider::new(&self.speed_slider).flex_1().into_any_element())
                    .child(
                        div()
                            .id("speed-reset")
                            .w(px(28.))
                            .h(px(28.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .hover(|s| s.bg(p.tile_hover))
                            .child("1×")
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.settings.speed = 1.0;
                                this.speed_slider.update(cx, |st, cx| {
                                    st.set_value(SliderValue::Single(1.0), window, cx)
                                });
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            ));
            // ---- Performance ----
            out.push(Self::settings_section(p, "Performance"));
            let fps_on = self.settings.max_fps;
            out.push(Self::settings_card(
                p,
                "Frame rate cap",
                "Limits how often frames are drawn. Native uses the display's refresh rate.",
                h_flex().w_full().gap_1().children([
                    Self::segment(p, ("fps", 0usize), "Native", fps_on.is_none(), cx, |this, cx| {
                        this.settings.max_fps = None;
                        cx.notify();
                    }),
                    Self::segment(p, ("fps", 1usize), "30", fps_on == Some(30), cx, |this, cx| {
                        this.settings.max_fps = Some(30);
                        cx.notify();
                    }),
                    Self::segment(p, ("fps", 2usize), "60", fps_on == Some(60), cx, |this, cx| {
                        this.settings.max_fps = Some(60);
                        cx.notify();
                    }),
                    Self::segment(p, ("fps", 3usize), "120", fps_on == Some(120), cx, |this, cx| {
                        this.settings.max_fps = Some(120);
                        cx.notify();
                    }),
                ]).into_any_element(),
            ));
            out.push(Self::settings_card(
                p,
                "Crossfade",
                "Blend the wallpaper into the next one, over this long.",
                h_flex().w_full().gap_1().children([
                    Self::segment(p, ("xf", 0usize), "Off", self.settings.transition_ms == 0, cx, |this, cx| {
                        this.settings.transition_ms = 0;
                        cx.notify();
                    }),
                    Self::segment(p, ("xf", 1usize), "0.3s", self.settings.transition_ms == 300, cx, |this, cx| {
                        this.settings.transition_ms = 300;
                        cx.notify();
                    }),
                    Self::segment(p, ("xf", 2usize), "0.5s", self.settings.transition_ms == 500, cx, |this, cx| {
                        this.settings.transition_ms = 500;
                        cx.notify();
                    }),
                    Self::segment(p, ("xf", 3usize), "1s", self.settings.transition_ms == 1000, cx, |this, cx| {
                        this.settings.transition_ms = 1000;
                        cx.notify();
                    }),
                ]).into_any_element(),
            ));
            // ---- More ----
            out.push(Self::settings_section(p, "Get more"));
            out.push(Self::settings_card(
                p,
                "Wallpaper sources",
                "Free wallpaper sites, opened in your browser.",
                h_flex()
                    .gap_1()
                    .children(social_links::WallpaperSources::all.iter().enumerate().map(|(k, src)| {
                        div()
                            .id(("src", k))
                            .h(px(28.))
                            .px_2()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .flex()
                            .items_center()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .hover(|s| s.bg(p.tile_hover))
                            .child(src.name)
                            .on_click(cx.listener(move |_, _: &ClickEvent, _, _| {
                                let _ = Command::new("cmd")
                                    .args(["/C", "start", "", src.url])
                                    .spawn();
                            }))
                            .into_any_element()
                    }))
                    .into_any_element(),
            ));
        } else {
            // ---- Adjust ----
            out.push(Self::settings_section(p, "Color"));
            let names = ["Brightness", "Contrast", "Saturation", "Hue", "Sharpness"];
            let descs = [
                "How bright the picture is.",
                "Difference between dark and light areas.",
                "How vivid the colours are.",
                "Shifts all colours around the wheel.",
                "Edges: higher is crisper, lower is softer.",
            ];
            for i in 0..5usize {
                let v = self.settings.visual[i];
                out.push(Self::settings_card(
                    p,
                    names[i],
                    descs[i],
                    h_flex()
                        .w_full()
                        .items_center()
                        .gap_2()
                        .child(Slider::new(&self.visual_sliders[i]).flex_1().into_any_element())
                        .child(
                            div()
                                .w(px(36.))
                                .flex_none()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child(format!("{v:.0}")),
                        )
                        .into_any_element(),
                ));
            }
            out.push(
                div()
                    .pt_2()
                    .child(
                        Button::new("adjust-reset")
                            .label("Reset adjustment")
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.settings.visual = [0.0; 5];
                                for (i, st) in this.visual_sliders.iter().enumerate() {
                                    let _ = i;
                                    st.update(cx, |st, cx| {
                                        st.set_value(SliderValue::Single(0.0), window, cx)
                                    });
                                }
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }
        out
    }

    /// Opens the selector popup for one control (`0` Target, `1` Monitor mode):
    /// a borderless window on this monitor anchored under the control (whose
    /// field rect a canvas recorded at paint), sized to the option count.
    /// Clicking the control again, or focus loss, closes it.
    fn open_drawer(&mut self, which: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.drawer_for == Some(which) {
            if let Some(old) = self.drawer.take() {
                cx.defer(move |cx| {
                    let _ = old.update(cx, |_, window, _| window.remove_window());
                });
            }
            self.drawer_for = None;
            cx.notify();
            return;
        }
        if let Some(old) = self.drawer.take() {
            cx.defer(move |cx| {
                let _ = old.update(cx, |_, window, _| window.remove_window());
            });
        }
        self.drawer_for = Some(which);
        let monitors: Vec<(String, u32, u32, bool)> = self
            .playing
            .as_ref()
            .map(|n| n.monitors.clone())
            .unwrap_or_default();
        let (options, value) = if which == 0 {
            let mut opts = vec!["All displays".to_string(), "Primary display".to_string()];
            for (i, (_, w, h, _)) in monitors.iter().enumerate() {
                opts.push(format!("Monitor {} ({}×{})", i + 1, w, h));
            }
            let cur = if self.settings.target == "primary" {
                "Primary display".to_string()
            } else if let Some(idx) = self
                .settings
                .target
                .strip_prefix('m')
                .and_then(|s| s.parse::<usize>().ok())
            {
                monitors
                    .get(idx)
                    .map(|(_, w, h, _)| format!("Monitor {} ({}×{})", idx + 1, w, h))
                    .unwrap_or_else(|| "All displays".to_string())
            } else {
                "All displays".to_string()
            };
            (opts, cur)
        } else {
            (
                vec![
                    "Per-Monitor (Independent)".to_string(),
                    "Span (one picture)".to_string(),
                ],
                if self.settings.monitor_mode == "span" {
                    "Span (one picture)".to_string()
                } else {
                    "Per-Monitor (Independent)".to_string()
                },
            )
        };
        let main = window.window_handle();
        let cell = self.drawer_cell.clone();
        if let Ok(mut slot) = cell.lock() {
            *slot = None;
        }
        // Field rect in window coords, as last painted by its canvas. The popup
        // lands under it (or above it near the display's bottom edge).
        let field = self.field_bounds[which]
            .lock()
            .ok()
            .and_then(|g| *g)
            .unwrap_or_default();
        const EDGE: f32 = 8.0;
        let w = ((f32::from(field.size.width)).max(280.0)).min(520.0);
        let h = 14.0 + (options.len() as f32) * 34.0 + 8.0;
        let win = window.bounds();
        let area = window
            .display(cx)
            .map(|d| d.bounds())
            .unwrap_or(win);
        let (ax, ay) = (f32::from(area.origin.x), f32::from(area.origin.y));
        let (right, bottom) = (
            ax + f32::from(area.size.width),
            ay + f32::from(area.size.height),
        );
        let fx = f32::from(win.origin.x + field.origin.x);
        let ftop = f32::from(win.origin.y + field.origin.y);
        let fbottom = ftop + f32::from(field.size.height);
        let x = fx.clamp(ax + EDGE, (right - EDGE - w).max(ax + EDGE));
        let y = if fbottom + 4.0 + h <= bottom - EDGE {
            fbottom + 4.0
        } else {
            (ftop - 4.0 - h).max(ay + EDGE)
        };
        let opts = options.clone();
        let val = value.clone();
        if let Ok(handle) = cx.open_window_sync(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(x), px(y)),
                    size(px(w), px(h)),
                ))),
                titlebar: None,
                kind: WindowKind::PopUp,
                focus: true,
                show: true,
                is_movable: false,
                is_resizable: false,
                is_minimizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            },
            move |window, cx| cx.new(|cx| DrawerView::new(opts, val, cell, main, window, cx)),
        ) {
            self.drawer = Some(handle.into());
        }
        cx.notify();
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

        // audio rules (116/117): mirror the pause-toggle pattern
        kids.push(cap(x, ctl(116).y - 14.0, "AUDIO"));
        for (id, label, on) in [
            (116, "Mute when other audio plays", self.settings.audio_mute_other),
            (117, "Mute on fullscreen", self.settings.audio_mute_fullscreen),
        ] {
            kids.push(
                at(ctl(id))
                    .id(("pref-audio", id as usize))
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
                    .child(format!("{}: {}", label, if on { "On" } else { "Off" }))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if id == 116 {
                            this.settings.audio_mute_other = !this.settings.audio_mute_other;
                        } else {
                            this.settings.audio_mute_fullscreen =
                                !this.settings.audio_mute_fullscreen;
                        }
                        save_settings(&this.settings);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }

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
        // TARGET picker -> engine --output (monitor device name), "" = all displays
        let output = {
            let monitors: Vec<(String, u32, u32, bool)> = self
                .playing
                .as_ref()
                .map(|n| n.monitors.clone())
                .unwrap_or_default();
            if self.settings.target == "primary" {
                monitors
                    .iter()
                    .find(|(_, _, _, primary)| *primary)
                    .map(|(name, _, _, _)| name.clone())
                    .unwrap_or_default()
            } else if let Some(idx) = self
                .settings
                .target
                .strip_prefix('m')
                .and_then(|s| s.parse::<usize>().ok())
            {
                monitors
                    .get(idx)
                    .map(|(name, _, _, _)| name.clone())
                    .unwrap_or_default()
            } else {
                String::new()
            }
        };
        self.note = None;
        cx.notify();
        // Poster decode and the engine call block for seconds: keep them off the UI thread.
        cx.spawn(async move |this, cx| {
            let (result, now) = cx
                .background_executor()
                .spawn(async move {
                    let result = poster_for(&video)
                        .and_then(|poster| engine::play_to(&path, &poster, &fit, &settings, &output))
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

    /// Copies dropped media files (or files inside dropped folders) into the library,
    /// then Poster-generate + rescan off the UI thread.
    fn import_paths<'a>(&mut self, paths: impl Iterator<Item = &'a PathBuf>, cx: &mut Context<Self>) {
        let mut files: Vec<PathBuf> = Vec::new();
        for p in paths {
            if p.is_dir() {
                if let Ok(rd) = std::fs::read_dir(p) {
                    for e in rd.flatten() {
                        let path = e.path();
                        if path
                            .extension()
                            .and_then(|x| x.to_str())
                            .is_some_and(|x| VIDEO_EXTS.contains(&x.to_ascii_lowercase().as_str()))
                        {
                            files.push(path);
                        }
                    }
                }
            } else if p
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| VIDEO_EXTS.contains(&x.to_ascii_lowercase().as_str()))
            {
                files.push(p.clone());
            }
        }
        if files.is_empty() {
            return;
        }
        let dest = library_dir();
        cx.spawn(async move |this, cx| {
            let copied = cx
                .background_executor()
                .spawn(async move {
                    let mut n = 0;
                    for f in &files {
                        let Some(name) = f.file_name() else { continue };
                        let target = dest.join(name);
                        // already in the library? then it's imported already
                        let same = std::fs::canonicalize(f).ok() == std::fs::canonicalize(&target).ok()
                            && target.exists();
                        if !same {
                            if std::fs::copy(f, &target).is_ok() {
                                n += 1;
                            }
                        }
                        let _ = poster_for(&target);
                    }
                    n
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.note = if copied > 0 {
                    Some(format!("Imported {copied} wallpaper{}", if copied == 1 { "" } else { "s" }))
                } else {
                    Some("Already in your library".into())
                };
                this.refresh(cx);
            });
        })
        .detach();
    }

    /// Syncs the three playlist form fields (interval/shuffle/loop) from the selected
    /// playlist, or defaults for a new one.
    fn playlist_sync_form(&mut self) {
        if let Some(pl) = self.playlist_sel.and_then(|i| self.playlists.get(i)) {
            self.playlist_secs = pl.seconds;
            self.playlist_shuffle = pl.shuffle;
            self.playlist_looped = pl.looped;
        }
    }

    /// The Playlists page body (LiteWallpaper slots 148–164): playlist list + items,
    /// interval/shuffle/loop form, add-from-library, and engine rotation controls.
    /// Edits write `playlists.json` directly (the file the engine rotates from); Play
    /// sends the engine's `playlist` verb.
    fn render_playlists(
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
        let faint = p.text_tertiary;
        let border = p.divider;
        let hover = p.hover;
        let sel = p.selection;
        let accent = p.accent;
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

        let x = sc.center.x + 18.0;
        kids.push(head(x, ctl(148).y - 36.0, "Playlists"));
        kids.push(cap(x, ctl(148).y - 16.0, "PLAYLIST SELECTION"));
        // playlist picker chips row (148/149): one chip per playlist, cycle-free
        let sel_pl = self.playlist_sel.and_then(|i| self.playlists.get(i).cloned());
        if self.playlists.is_empty() {
            kids.push(
                at(ctl(148))
                    .flex()
                    .items_center()
                    .px_3()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .text_sm()
                    .text_color(muted)
                    .child("No playlists yet — create one below")
                    .into_any_element(),
            );
        } else {
            // 148 is the wide field: show the current playlist, click advances.
            let label = sel_pl
                .as_ref()
                .map(|pl| format!("{} ({} items)", pl.name, pl.items.len()))
                .unwrap_or_else(|| "Choose a playlist".into());
            kids.push(
                at(ctl(148))
                    .id("pl-pick")
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .hover(|s| s.bg(sel))
                    .text_sm()
                    .child(label)
                    .child(glyph('\u{E70D}', 10., muted))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if this.playlists.is_empty() {
                            return;
                        }
                        let next = this.playlist_sel.map(|i| (i + 1) % this.playlists.len());
                        this.playlist_sel = Some(next.unwrap_or(0));
                        this.playlist_sync_form();
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        // interval cycler (149)
        let iv_label = match self.playlist_secs {
            30 => "Every 30s".to_string(),
            60 => "Every minute".to_string(),
            300 => "Every 5 min".to_string(),
            900 => "Every 15 min".to_string(),
            _ => format!("Every {} min", self.playlist_secs / 60),
        };
        kids.push(
            at(ctl(149))
                .id("pl-interval")
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .hover(|s| s.bg(sel))
                .text_sm()
                .child(iv_label)
                .child(glyph('\u{E70D}', 10., muted))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.playlist_secs = match this.playlist_secs {
                        30 => 60,
                        60 => 300,
                        300 => 900,
                        900 => 3600,
                        _ => 30,
                    };
                    cx.notify();
                }))
                .into_any_element(),
        );
        // shuffle (150) + loop (151) toggles
        for (id, label, on) in [
            (150, "Shuffle", self.playlist_shuffle),
            (151, "Loop", self.playlist_looped),
        ] {
            kids.push(
                at(ctl(id))
                    .id(("pl-toggle", id as usize))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .px_3()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(if on { accent } else { hover })
                    .text_sm()
                    .text_color(if on { p.accent_text } else { fg })
                    .child(label)
                    .child(if on {
                        glyph('\u{E73E}', 11., p.accent_text)
                    } else {
                        glyph('\u{E73E}', 11., faint)
                    })
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if id == 150 {
                            this.playlist_shuffle = !this.playlist_shuffle;
                        } else {
                            this.playlist_looped = !this.playlist_looped;
                        }
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        // add the library-selected video to the current playlist (152)
        let addable = self.selected.and_then(|i| self.videos.get(i).cloned());
        kids.push(
            at(ctl(152))
                .id("pl-add")
                .flex()
                .items_center()
                .justify_center()
                .gap_2()
                .px_3()
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .hover(|s| s.bg(sel))
                .text_sm()
                .child(glyph('\u{E710}', 11., muted))
                .child("Add selected")
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let Some(path) = addable.clone() else { return };
                    let Some(idx) = this.playlist_sel else {
                        this.note = Some("Create or pick a playlist first".into());
                        cx.notify();
                        return;
                    };
                    if let Some(pl) = this.playlists.get_mut(idx) {
                        if !pl.items.contains(&path) {
                            pl.items.push(path);
                            pl.seconds = this.playlist_secs;
                            pl.shuffle = this.playlist_shuffle;
                            pl.looped = this.playlist_looped;
                            let lists = this.playlists.clone();
                            save_playlists(&lists);
                        }
                    }
                    cx.notify();
                }))
                .into_any_element(),
        );

        // items list (153)
        kids.push(cap(x, ctl(153).y - 14.0, "ITEMS"));
        let lr = ctl(153);
        let mut list = at(lr)
            .rounded(px(8.))
            .border_1()
            .border_color(border)
            .bg(hover)
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .overflow_hidden();
        match &sel_pl {
            Some(pl) if !pl.items.is_empty() => {
                for (i, item) in pl.items.iter().enumerate() {
                    let name = item
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| item.to_string_lossy().into_owned());
                    list = list.child(
                        h_flex()
                            .id(("pl-item", i))
                            .relative()
                            .w_full()
                            .flex_none()
                            .h(px(28.))
                            .items_center()
                            .gap_2()
                            .px_2()
                            .rounded(px(6.))
                            .hover(|s| s.bg(sel))
                            .child(div().text_xs().text_color(faint).child(format!("{}", i + 1)))
                            .child(
                                div()
                                    .flex_1()
                                    .text_sm()
                                    .truncate()
                                    .child(name),
                            )
                            .child(
                                div()
                                    .id(("pl-item-x", i))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(22.))
                                    .h(px(22.))
                                    .text_color(muted)
                                    .hover(|s| s.text_color(p.danger))
                                    .child(glyph('\u{E711}', 10., muted))
                                    .on_click(cx.listener(
                                        move |this, _: &ClickEvent, _, cx| {
                                            if let Some(idx) = this.playlist_sel {
                                                if let Some(pl) = this.playlists.get_mut(idx) {
                                                    if i < pl.items.len() {
                                                        pl.items.remove(i);
                                                        let lists = this.playlists.clone();
                                                        save_playlists(&lists);
                                                    }
                                                }
                                            }
                                            cx.notify();
                                        },
                                    )),
                            ),
                    );
                }
            }
            Some(_) => {
                list = list.child(
                    div()
                        .p_3()
                        .text_sm()
                        .text_color(muted)
                        .child("Empty — add a wallpaper from the library (Wallpaper page, then Add selected)"),
                );
            }
            None => {
                list = list.child(
                    div()
                        .p_3()
                        .text_sm()
                        .text_color(muted)
                        .child("Create a playlist below, then add wallpapers to it"),
                );
            }
        }
        kids.push(list.into_any_element());

        // bottom row: New (154) / Delete (155) / Clear (156) / Save (157)
        for (id, label) in [(154, "New"), (155, "Delete"), (156, "Clear"), (157, "Save")] {
            kids.push(
                at(ctl(id))
                    .id(("pl-btn", id as usize))
                    .flex()
                    .items_center()
                    .justify_center()
                    .px_3()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .hover(|s| s.bg(sel))
                    .text_sm()
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        match id {
                            154 => {
                                let n = this.playlists.len() + 1;
                                this.playlists.push(PlaylistDoc {
                                    id: format!("pl-{n}"),
                                    name: format!("Playlist {n}"),
                                    items: Vec::new(),
                                    seconds: this.playlist_secs,
                                    shuffle: this.playlist_shuffle,
                                    looped: this.playlist_looped,
                                });
                                this.playlist_sel = Some(this.playlists.len() - 1);
                                let lists = this.playlists.clone();
                                save_playlists(&lists);
                            }
                            155 => {
                                if let Some(idx) = this.playlist_sel.take() {
                                    if idx < this.playlists.len() {
                                        this.playlists.remove(idx);
                                    }
                                    this.playlist_sel = (!this.playlists.is_empty())
                                        .then_some(this.playlists.len().saturating_sub(1));
                                    this.playlist_sync_form();
                                    let lists = this.playlists.clone();
                                    save_playlists(&lists);
                                }
                            }
                            156 => {
                                if let Some(idx) = this.playlist_sel {
                                    if let Some(pl) = this.playlists.get_mut(idx) {
                                        pl.items.clear();
                                        let lists = this.playlists.clone();
                                        save_playlists(&lists);
                                    }
                                }
                            }
                            _ => playlist_save_form(this),
                        }
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }

        // right pane: rotation controls (158..164) + live summary
        let rx = sc.right.x + 18.0;
        kids.push(head(rx, ctl(158).y - 36.0, "Rotation"));
        kids.push(cap(rx, ctl(158).y - 16.0, "ENGINE CONTROL"));
        // Play (162): send the playlist verb for the selected list. Only primary
        // (teal) when a playlist with items is actually selected.
        let can_play = sel_pl.as_ref().is_some_and(|pl| !pl.items.is_empty());
        kids.push(
            at(ctl(162))
                .child(
                    Button::new("pl-play")
                        .label("Play playlist")
                        .when(can_play, |b| b.primary())
                        .w_full()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            playlist_save_form(this);
                            let Some(pl) =
                                this.playlist_sel.and_then(|i| this.playlists.get(i).cloned())
                            else {
                                this.note = Some("Pick a playlist first".into());
                                cx.notify();
                                return;
                            };
                            if pl.items.is_empty() {
                                this.note = Some("Playlist is empty".into());
                                cx.notify();
                                return;
                            }
                            let id = pl.id.clone();
                            cx.spawn(async move |this, cx| {
                                let (result, now) = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let r = engine::call(&["--playlist", &id]);
                                        (r.map(|_| ()), engine::status())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    this.note = result.err();
                                    this.playing = now;
                                    cx.notify();
                                });
                            })
                            .detach();
                        })),
                )
                .into_any_element(),
        );
        // Previous (163) / Next (164)
        for (id, label, verb) in [(163, "Previous", "--previous"), (164, "Next", "--next")] {
            kids.push(
                at(ctl(id))
                    .child(
                        Button::new(("pl-nav", id as usize))
                            .label(label)
                            .w_full()
                            .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                                cx.spawn(async move |this, cx| {
                                    let (result, now) = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let r = engine::call(&[verb]);
                                            (r.map(|_| ()), engine::status())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.note = result.err();
                                        this.playing = now;
                                        cx.notify();
                                    });
                                })
                                .detach();
                            })),
                    )
                    .into_any_element(),
            );
        }
        // summary card under the buttons
        let sum = match &sel_pl {
            Some(pl) => format!(
                "{} · {} items · every {}{}",
                pl.name,
                pl.items.len(),
                this_secs(self.playlist_secs),
                if self.playlist_shuffle { " · shuffle" } else { "" }
            ),
            None => "No playlist selected".to_string(),
        };
        let _ = (sel, accent);
        kids.push(
            at(layout::Rect::new(rx, ctl(158).y + 36.0, ctl(160).w, 120.0))
                .rounded(px(8.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .p_3()
                .text_sm()
                .text_color(muted)
                .child(sum)
                .into_any_element(),
        );
        kids
    }

    /// The Performance page body (PAGE_DESKTOP slots): the engine's live counters —
    /// state, decoders, presents/s, private memory, outputs — plus autostart.
    fn render_performance(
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
        let cx0 = sc.center.x;
        let cy0 = sc.center.y + 14.0;
        let iw = sc.center.w - 36.0;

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

        kids.push(head(cx0 + 18.0, cy0, "Live stats"));
        // stat rows: label left, value right — drawn from the last --status poll
        let (state_txt, dec_txt, fps_txt, mem_txt, up_txt, out_txt, err_txt) =
            match &self.playing {
                Some(n) => {
                    let dt = self.perf_prev_at.elapsed().as_secs_f64().max(0.001);
                    let per_sec = if n.presents >= self.perf_prev_presents {
                        (n.presents - self.perf_prev_presents) as f64 / dt
                    } else {
                        0.0
                    };
                    (
                        if n.state.is_empty() { "not running".into() } else { n.state.clone() },
                        format!("{}", n.decoders),
                        format!("{per_sec:.1} /s ({})", n.presents),
                        format!("{:.0} MB", n.private_mb),
                        format!("{:.0}s", n.uptime_s),
                        format!("{}", n.outputs),
                        n.error.clone(),
                    )
                }
                None => (
                    "polling…".into(),
                    "–".into(),
                    "–".into(),
                    "–".into(),
                    "–".into(),
                    "–".into(),
                    String::new(),
                ),
            };
        let rows: [(&str, String); 6] = [
            ("Engine state", state_txt),
            ("Decoders", dec_txt),
            ("Presents", fps_txt),
            ("Engine memory (private)", mem_txt),
            ("Outputs", out_txt),
            ("Engine uptime", up_txt),
        ];
        let mut y = cy0 + 30.0;
        for (label, value) in &rows {
            kids.push(
                at(layout::Rect::new(cx0 + 18.0, y, iw, 26.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .rounded(px(6.))
                    .bg(hover)
                    .child(div().text_sm().text_color(muted).child(label.to_string()))
                    .child(div().text_sm().text_color(fg).child(value.clone()))
                    .into_any_element(),
            );
            y += 34.0;
        }
        if !err_txt.is_empty() {
            kids.push(
                at(layout::Rect::new(cx0 + 18.0, y + 4.0, iw, 26.0))
                    .flex()
                    .items_center()
                    .px_3()
                    .rounded(px(6.))
                    .bg(sel)
                    .text_xs()
                    .text_color(p.danger)
                    .child(err_txt)
                    .into_any_element(),
            );
            y += 34.0;
        }
        // monitors list (also feeds the Wallpaper page TARGET picker)
        kids.push(head(cx0 + 18.0, y + 10.0, "Displays"));
        y += 40.0;
        match &self.playing {
            Some(n) if !n.monitors.is_empty() => {
                for (i, (name, w, h, primary)) in n.monitors.iter().enumerate() {
                    let short: String = name.chars().take(28).collect();
                    kids.push(
                        at(layout::Rect::new(cx0 + 18.0, y, iw, 26.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_3()
                            .rounded(px(6.))
                            .bg(hover)
                            .child(
                                div()
                                    .text_sm()
                                    .truncate()
                                    .child(format!("{} {}×{} — {}", i + 1, w, h, short)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if *primary { p.accent } else { muted })
                                    .child(if *primary { "Primary" } else { "" }),
                            )
                            .into_any_element(),
                    );
                    y += 34.0;
                }
            }
            _ => {
                kids.push(
                    at(layout::Rect::new(cx0 + 18.0, y, iw, 26.0))
                        .flex()
                        .items_center()
                        .px_3()
                        .rounded(px(6.))
                        .bg(hover)
                        .text_sm()
                        .text_color(muted)
                        .child("Engine not running — displays appear here once it starts")
                        .into_any_element(),
                );
                y += 34.0;
            }
        }

        // right pane: autostart toggle (register-startup verb) + engine actions
        let rx = sc.right.x + 18.0;
        let rw = sc.right.w - 36.0;
        kids.push(head(rx, ctl(515).y - 30.0, "Engine"));
        kids.push(cap(rx, ctl(515).y - 14.0, "START WITH WINDOWS"));
        kids.push(
            at(ctl(515))
                .id("perf-autostart")
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .h(px(28.))
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .hover(|s| s.bg(sel))
                .text_sm()
                .child("Start RustyWallpaper at logon")
                .child(glyph('\u{E720}', 11., muted))
                .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                    cx.spawn(async move |this, cx| {
                        let (result, now) = cx
                            .background_executor()
                            .spawn(async move {
                                let q = engine::call(&["--query-startup"]);
                                let on = q
                                    .as_ref()
                                    .map(|v| {
                                        v.get("enabled")
                                            .and_then(|e| e.as_bool())
                                            .unwrap_or(false)
                                    })
                                    .unwrap_or(false);
                                let verb = if on {
                                    "--unregister-startup"
                                } else {
                                    "--register-startup"
                                };
                                let r = engine::call(&[verb]);
                                (r.map(|_| ()), engine::status())
                            })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            this.note = result.err();
                            this.playing = now;
                            cx.notify();
                        });
                    })
                    .detach();
                }))
                .into_any_element(),
        );
        kids.push(cap(rx, ctl(515).y + 44.0, "ABOUT"));
        kids.push(
            at(layout::Rect::new(
                rx,
                ctl(515).y + 60.0,
                rw,
                90.0,
            ))
            .text_xs()
            .text_color(muted)
            .child(format!(
                "RustyWallpaper {} · engine {}\nOpen-source live wallpapers: video, GIF and (soon) web, with live transitions and one shared decoder across monitors.",
                env!("CARGO_PKG_VERSION"),
                "3.0.1"
            ))
            .into_any_element(),
        );
        kids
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
        // the five page entries of LiteWallpaper's sidebar: Wallpaper, Playlists,
        // Preferences and Desktop (Performance) are live; Widgets stays drawn disabled.
        for (i, name) in ["Wallpaper", "Playlists", "Preferences", "Performance", "Widgets"]
            .into_iter()
            .enumerate()
        {
            let r = ctl(180 + i as i32);
            let page_id = [
                layout::PAGE_WALLPAPER,
                layout::PAGE_PLAYLISTS,
                layout::PAGE_PREFERENCES,
                layout::PAGE_DESKTOP,
                -1,
            ][i];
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

        // ---------- center + right: page bodies ----------
        if self.page == layout::PAGE_PREFERENCES {
            kids.extend(self.render_preferences(&sc, &ctl, &at, &cap, &head, cx));
        } else if self.page == layout::PAGE_PLAYLISTS {
            kids.extend(self.render_playlists(&sc, &ctl, &at, &cap, &head, cx));
        } else if self.page == layout::PAGE_DESKTOP {
            kids.extend(self.render_performance(&sc, &ctl, &at, &cap, &head, cx));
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
        // Inspector chrome + tab body, all inside one self-contained card
        // (scrolling body, fixed tabs). Fluent SettingsCards: each control is
        // its own hover-tinted card with a title, a one-line description and
        // the control at its right edge — the form Windows uses for exactly
        // this (Settings › Display), and rustyfiles' settings page copied.
        kids.push(
            at(layout::Rect::new(sc.right.x, sc.right.y + TB, sc.right.w, sc.right.h))
                .rounded(px(10.))
                .border_1()
                .border_color(border)
                .bg(p.content_bg)
                .overflow_hidden()
                .into_any_element(),
        );
        // field rects for the selector popups, recorded by canvases as they
        // paint; the open flag marks which control's drawer is showing.
        let drawer_open = self.drawer_for;
        for (i, label) in ["Playback", "Adjust"].into_iter().enumerate() {
            let r = ctl(270 + i as i32);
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
        // The scroll body sits under the fixed tabs, which cut it off.
        // ctl() already returns absolute coords (it adds sc.right.y), so the
        // body top is just below the tab row — adding sc.right.y again left a
        // ~58 px dead void under the tabs.
        let tabs_bottom = ctl(270).y + 38.0;
        let body_top = tabs_bottom.max(sc.right.y + TB + 46.0);
        let body = div()
            .id("inspector-body")
            .absolute()
            .left(px(sc.right.x + 2.0))
            .top(px(body_top))
            .w(px(sc.right.w - 4.0))
            .h(px((sc.right.y + sc.right.h - body_top).max(0.0)))
            .overflow_y_scroll()
            .track_scroll(&self.inspector_scroll)
            .child(
                // Right inset clears the overlay scrollbar: with only px_2 the
                // scrollbar sat on top of the cards' right borders and controls.
                v_flex().w_full().pl_2().pr_4().pt_1().pb_2().gap_1().children({
                    let monitors: Vec<(String, u32, u32, bool)> = self
                        .playing
                        .as_ref()
                        .map(|n| n.monitors.clone())
                        .unwrap_or_default();
                    self.inspector_cards(&p, &monitors, drawer_open, cx)
                }),
            )
            .child(Scrollbar::vertical(&self.inspector_scroll).id("inspector-scrollbar").mode(ScrollbarMode::Always));
        kids.push(body.into_any_element());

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
            // drag files onto the window to import them into the library
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.import_paths(paths.0.iter(), cx);
            }))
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
