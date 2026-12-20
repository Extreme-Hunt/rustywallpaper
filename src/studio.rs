//! RustyWallpaper studio — the window the user opens to pick a wallpaper.
//!
//! Built on the same stack as rustyfiles' own windows (gpui-kit 1.0 + gpui-component 1.0 on
//! gelenmedya's GPUI fork), so the palette, the title bar and the controls match what
//! rustyfiles draws. It never draws the wallpaper itself: it starts
//! `rustywallpaper-engine.exe` (beside it) with `--apply`, and lists the videos in
//! `%LOCALAPPDATA%\RustyWallpaper\library`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[allow(dead_code)]
mod fit;
mod glass;
mod palette;
#[allow(dead_code)]
mod state;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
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

fn engine_path() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let exe = dir.join("rustywallpaper-engine.exe");
    exe.is_file().then_some(exe)
}

fn hidden(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
}

fn spawn_engine(args: &[&str]) -> Result<(), String> {
    let exe = engine_path().ok_or("rustywallpaper-engine.exe is not next to the studio")?;
    let mut cmd = Command::new(exe);
    cmd.args(args);
    hidden(&mut cmd);
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Runs `--stop` to completion: the engine removes its state file on the way out, and the
/// studio's status poll reads that file.
fn stop_engine() {
    if let Some(exe) = engine_path() {
        let mut cmd = Command::new(exe);
        cmd.arg("--stop");
        hidden(&mut cmd);
        let _ = cmd.status();
    }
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

struct Studio {
    look: Look,
    p: Palette,
    glass: Glass,
    glass_started: bool,
    glass_shown: bool,
    videos: Vec<PathBuf>,
    selected: Option<usize>,
    fit: Fit,
    playing: Option<state::State>,
    note: Option<String>,
}

impl Studio {
    fn new(look: Look, cx: &mut Context<Self>) -> Self {
        // the status poll: state.json is written by the engine, not by this process
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(800)).await;
            let alive = this.update(cx, |this, cx| {
                let now = state::read();
                let changed = match (&this.playing, &now) {
                    (None, None) => false,
                    (Some(a), Some(b)) => a.pid != b.pid || a.path != b.path || a.fit != b.fit,
                    _ => true,
                };
                if changed {
                    this.playing = now;
                    cx.notify();
                }
            });
            if alive.is_err() {
                break;
            }
        })
        .detach();

        let videos = scan_library();
        let selected = (!videos.is_empty()).then_some(0);
        Studio {
            look,
            p: look.palette,
            glass: Glass::default(),
            glass_started: false,
            glass_shown: false,
            videos,
            selected,
            fit: Fit::Fill,
            playing: state::read(),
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
        cx.notify();
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        let Some(i) = self.selected else {
            self.note = Some("Pick a video from the library first".into());
            cx.notify();
            return;
        };
        let path = self.videos[i].to_string_lossy().into_owned();
        stop_engine();
        let r = spawn_engine(&["--apply", &path, "--fit", self.fit.name()]);
        self.note = r.err();
        self.playing = state::read();
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        stop_engine();
        self.playing = state::read();
        self.note = None;
        cx.notify();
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
}

impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.look.glass && !self.glass_started {
            self.glass_started = true;
            self.start_glass(window, cx);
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
            Some(p) => format!(
                "Playing {}  ·  {}×{}  ·  fit {}",
                file_name(&p.path),
                p.width,
                p.height,
                p.fit
            ),
            None => "Nothing playing — the static wallpaper shows".to_string(),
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

fn main() {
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
            gpui_kit::open_window(options, cx, move |_, cx| cx.new(|cx| Studio::new(look, cx)))
                .detach_and_log_err(cx);
        });
}
