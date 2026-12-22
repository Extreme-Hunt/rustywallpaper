//! What is playing right now: `%LOCALAPPDATA%\RustyWallpaper\state.json`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct State {
    pub pid: u32,
    pub path: String,
    pub host: String,
    pub width: u32,
    pub height: u32,
    pub fps_num: u32,
    pub fps_den: u32,
    pub fit: String,
    /// the engine was started with `--audio`
    #[serde(default)]
    pub audio: bool,
}

pub(crate) const VIDEO_EXTS: &[&str] = &["mp4", "webm", "mkv", "mov", "m4v", "avi", "wmv"];
pub(crate) const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "bmp", "webp", "tif", "tiff", "gif"];
/// Web wallpapers: a single .html file runs in the engine's WebView2 host.
pub(crate) const WEB_EXTS: &[&str] = &["html", "htm"];

/// What the engine calls this file: "video", "image" or "gif".
pub fn media_kind(path: &Path) -> &'static str {
    crate::media_jobs::media_kind_for_path(path)
}

/// A file the studio offers as a wallpaper: video, still image or GIF.
pub fn is_library_media(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            let e = e.to_ascii_lowercase();
            VIDEO_EXTS.contains(&e.as_str())
                || IMAGE_EXTS.contains(&e.as_str())
                || WEB_EXTS.contains(&e.as_str())
        })
        .unwrap_or(false)
}

pub fn dir() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("RustyWallpaper")
}

pub fn file() -> PathBuf {
    dir().join("state.json")
}

pub fn write(state: &State) {
    let _ = std::fs::create_dir_all(dir());
    if let Ok(text) = serde_json::to_string_pretty(state) {
        let _ = std::fs::write(file(), text);
    }
}

pub fn read() -> Option<State> {
    let text = std::fs::read_to_string(file()).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn remove() {
    let _ = std::fs::remove_file(file());
}

pub fn to_json(state: &State) -> String {
    serde_json::to_string(state).unwrap_or_default()
}

// --- studio state: library, settings, playlists (moved from studio.rs; no gpui types here) ---

pub fn library_dir() -> PathBuf {
    let dir = dir().join("library");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn scan_library() -> Vec<PathBuf> {
    scan_library_inner(true)
}

/// [`scan_library`] without the `library.json` sync: the boot path —
/// first paint must not stat every video and rewrite the engine's
/// library file before the window is on screen. The full scan (sync
/// included) runs right after, on the background executor.
pub fn scan_library_fast() -> Vec<PathBuf> {
    scan_library_inner(false)
}

fn scan_library_inner(sync: bool) -> Vec<PathBuf> {
    let mut videos: Vec<PathBuf> = std::fs::read_dir(library_dir())
        .map(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.is_file() && is_library_media(p)
                })
                .collect()
        })
        .unwrap_or_default();
    videos.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()));
    if sync {
        sync_library_json(&videos);
    }
    videos
}

/// The lighter re-encode of `video` (Muivly's "Lighten" shape):
/// `library/light/<stem>.mp4`. The original is never modified or
/// deleted — the light copy is a separate file the studio may play
/// instead when `use_light_copies` is on. Missing = no light copy.
pub fn light_path_for(video: &Path) -> PathBuf {
    let stem = video
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "wallpaper".into());
    library_dir().join("light").join(format!("{stem}.mp4"))
}

pub fn light_copy_exists(video: &Path) -> bool {
    light_path_for(video).is_file()
}

/// The file the engine should actually play for `video`: the light
/// copy when the user opted in and one exists, else the original.
pub fn playable_path(video: &Path, use_light: bool) -> PathBuf {
    if use_light {
        let light = light_path_for(video);
        if light.is_file() {
            return light;
        }
    }
    video.to_path_buf()
}

/// The original library video a path points at: a light copy
/// (`library/light/<name>.mp4`) resolves to `library/<name>.mp4`;
/// anything else is returned unchanged. Layouts are keyed by the
/// original, so a light copy and its source share one widget layout —
/// without this the live layout lookup missed when Lighten was playing
/// the copy and the studio fell back to General (and sent its empty
/// widget doc over the wallpaper's real one).
pub fn light_source(video: &Path) -> PathBuf {
    let light = library_dir().join("light");
    let is_light = match (video.parent(), std::fs::canonicalize(&light).ok()) {
        (Some(parent), Some(lp)) => std::fs::canonicalize(parent)
            .map(|p| p.to_string_lossy().eq_ignore_ascii_case(&lp.to_string_lossy()))
            .unwrap_or(false),
        _ => false,
    };
    if is_light {
        if let Some(name) = video.file_name() {
            return library_dir().join(name);
        }
    }
    video.to_path_buf()
}

/// Encode `src` to its light copy with ffmpeg: scale to at most the
/// largest screen width (2560 cap here; the caller passes the real
/// max), ONE reference frame, CRF 18, audio copied. The decoder's
/// picture buffers are refs × frame size — both belong to the file,
/// so shrinking the file shrinks the floor no engine knob reaches.
/// Blocking: call on the background executor only.
/// Rename a freshly encoded light temp over the destination.
/// Windows cannot replace a file the engine holds open, and the
/// engine does NOT release the old source on a wallpaper switch
/// (measured: locked 8 s+ after switch-away, free the instant the
/// engine stops). So the caller stops the engine, publishes here,
/// then restarts on the new copy — one brief blink at publish,
/// never a failed encode. Poll briefly for the close to land.
/// Encode `src` to the light temp beside its destination and
/// return the temp path. Publishing is the caller's job: when the
/// destination is the file currently playing, the engine must stop
/// first (see `publish_light_tmp`).
pub fn encode_light_tmp(src: &Path, max_width: u32) -> Result<PathBuf, String> {
    let dst = light_path_for(src);
    std::fs::create_dir_all(dst.parent().expect("light dir")).map_err(|e| e.to_string())?;
    let tmp = {
        let stem = dst
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "wallpaper".into());
        dst.with_file_name(format!("{stem}.light-tmp.mp4"))
    };
    let _ = std::fs::remove_file(&tmp);
    let w = max_width.clamp(640, 3840);
    let vf = format!("scale='min({w},iw)':-2");
    let status = std::process::Command::new("ffmpeg")
        .args(["-y", "-i"])
        .arg(src)
        .args([
            "-vf", &vf,
            "-c:v", "libx264",
            "-preset", "medium",
            "-crf", "18",
            "-refs", "1",
            "-pix_fmt", "yuv420p",
            "-c:a", "copy",
            "-movflags", "+faststart",
        ])
        .arg(&tmp)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("ffmpeg not found ({e}). Install it, or add it to PATH."))?;
    if status.success() && tmp.is_file() {
        Ok(tmp)
    } else {
        let _ = std::fs::remove_file(&tmp);
        Err(format!("ffmpeg failed (exit {status})"))
    }
}

pub fn publish_light_tmp(tmp: &Path, dst: &Path) -> Result<PathBuf, String> {
    let mut last_err = None;
    for _ in 0..20 {
        match std::fs::rename(tmp, dst) {
            Ok(()) => return Ok(dst.to_path_buf()),
            Err(e) => {
                last_err = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
        }
    }
    Err(format!(
        "Couldn't install the new light copy ({}). Is the wallpaper still playing it?",
        last_err.map(|e| e.to_string()).unwrap_or_default()
    ))
}

pub fn make_light_copy(src: &Path, max_width: u32) -> Result<PathBuf, String> {
    let dst = light_path_for(src);
    let tmp = encode_light_tmp(src, max_width)?;
    publish_light_tmp(&tmp, &dst)
}

/// The poster the engine should use for `video`: the generated PNG beside the
/// library when present, else the video path itself (always a real file).
pub fn poster_path_for(video: &Path) -> String {
    if media_kind(video) == "web" {
        return poster_for(video).unwrap_or_else(|_| video.to_string_lossy().into_owned());
    }
    if media_kind(video) != "video" {
        return video.to_string_lossy().into_owned();
    }
    let poster = dir().join("posters").join(format!(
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
pub fn sync_library_json(videos: &[PathBuf]) {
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
            "kind": media_kind(p),
            // validate_assignment absolutizes the poster unconditionally, so it
            // must be a real path: the generated poster when we have one, else the video
            "poster": poster_path_for(p),
        }));
    }
    let dir = dir().join("Library");
    let _ = std::fs::create_dir_all(&dir);
    let doc = serde_json::json!({ "items": items });
    if let Ok(text) = serde_json::to_string_pretty(&doc) {
        let _ = std::fs::write(dir.join("library.json"), text);
    }
}

/// Per-wallpaper playback look: fit, speed and the five visual sliders,
/// keyed by the canonical wallpaper path. Saved on Apply, loaded when that
/// wallpaper is selected, removed by Reset properties.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct WallpaperProps {
    #[serde(default)]
    pub fit: Option<String>,
    #[serde(default)]
    pub speed: Option<f64>,
    #[serde(default)]
    pub visual: Option<[f64; 5]>,
}

#[derive(Serialize, Deserialize, Default)]
struct WallpaperPropsFile {
    #[serde(default)]
    schema: u32,
    #[serde(default)]
    props: std::collections::BTreeMap<String, WallpaperProps>,
}

pub fn load_wallpaper_props() -> std::collections::BTreeMap<String, WallpaperProps> {
    let path = dir().join("wallpaper-props.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Default::default();
    };
    serde_json::from_str::<WallpaperPropsFile>(&text)
        .map(|f| f.props)
        .unwrap_or_default()
}

pub fn save_wallpaper_props(props: &std::collections::BTreeMap<String, WallpaperProps>) {
    let file = WallpaperPropsFile {
        schema: 1,
        props: props.clone(),
    };
    let _ = std::fs::create_dir_all(dir());
    if let Ok(text) = serde_json::to_string_pretty(&file) {
        let _ = std::fs::write(dir().join("wallpaper-props.json"), text);
    }
}

pub fn this_secs(secs: u32) -> String {
    if secs >= 3600 {
        format!("{:.0}h", secs as f64 / 3600.0)
    } else if secs >= 60 {
        format!("{}m", secs / 60)
    } else {
        format!("{secs}s")
    }
}

/// One playlist as stored in `playlists.json` — the exact document the engine's
/// `playlists::load_playlists` reads (id/name/items/seconds/shuffle/loop), so the studio
/// edits the same file the runtime rotates from.
#[derive(Clone)]
pub struct PlaylistDoc {
    pub id: String,
    pub name: String,
    pub items: Vec<PathBuf>,
    pub seconds: u32,
    pub shuffle: bool,
    pub looped: bool,
}

pub fn load_playlists() -> Vec<PlaylistDoc> {
    let file = dir().join("playlists.json");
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

pub fn save_playlists(lists: &[PlaylistDoc]) {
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
        dir().join("playlists.json"),
        serde_json::to_string_pretty(&serde_json::Value::Array(array)).unwrap_or_default(),
    );
}

pub fn open_folder(path: &Path) {
    let _ = Command::new("explorer.exe").arg(path).spawn();
}

/// User-starred favorites (`%LOCALAPPDATA%\RustyWallpaper\favorites.json`):
/// a plain array of wallpaper paths, studio-owned (the engine's
/// `recent.json` stays the "Recent" pill's data, not this star).
pub fn favorite_paths() -> Vec<PathBuf> {
    std::fs::read_to_string(dir().join("favorites.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| {
            v.as_array().map(|rows| {
                rows.iter()
                    .filter_map(|r| r.as_str())
                    .map(PathBuf::from)
                    .collect()
            })
        })
        .unwrap_or_default()
}

pub fn save_favorite_paths(paths: &[PathBuf]) {
    let _ = std::fs::create_dir_all(dir());
    let text = serde_json::to_string_pretty(
        &paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>(),
    )
    .unwrap_or_default();
    let _ = std::fs::write(dir().join("favorites.json"), text);
}

/// The library kind label for a path (frame-rust's Type filter / chip):
/// "Video" for the engine's formats, "Image" for stills (poster files
/// also count as library entries once animated thumbs land).
pub fn library_kind(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("mp4" | "webm" | "mkv" | "mov" | "m4v" | "avi" | "wmv") => "Video",
        Some("gif") => "GIF",
        Some("png" | "jpg" | "jpeg" | "webp" | "bmp") => "Image",
        Some("html" | "htm") => "Web",
        _ => "Video",
    }
}

/// One quality preset: the fps cap, visual vector and quality dials
/// (render scale, battery cap, buffered frames, preload) it applies.
/// The engine knows no preset names — applying one writes these into
/// `Settings` and the normal Apply sends them. Internal names stay
/// `low/medium/high/ultra` so existing `settings.json` keeps working;
/// the labels read Battery Saver / Balanced / Smooth / Max Quality.
pub struct QualityPreset {
    pub name: &'static str,
    pub label: &'static str,
    pub fps: Option<u32>,
    pub visual: [f64; 5],
    pub render_scale_pct: u32,
    pub battery_fps_cap: u32,
    pub buffered_frames: u32,
    pub preload_neighbors: bool,
    pub blurb: &'static str,
}

pub const QUALITY_PRESETS: &[QualityPreset] = &[
    QualityPreset {
        name: "low",
        label: "Battery Saver",
        fps: Some(15),
        visual: [-10.0, -5.0, 0.0, 0.0, 0.0],
        render_scale_pct: 75,
        battery_fps_cap: 15,
        buffered_frames: 1,
        preload_neighbors: false,
        blurb: "15 FPS · 75% render · least RAM",
    },
    QualityPreset {
        name: "medium",
        label: "Balanced",
        fps: Some(30),
        visual: [-5.0, 0.0, 5.0, 0.0, 0.0],
        render_scale_pct: 100,
        battery_fps_cap: 24,
        buffered_frames: 2,
        preload_neighbors: true,
        blurb: "30 FPS · full render · 2 waiting frames",
    },
    QualityPreset {
        name: "high",
        label: "Smooth",
        fps: Some(30),
        visual: [0.0, 0.0, 0.0, 0.0, 0.0],
        render_scale_pct: 100,
        battery_fps_cap: 0,
        buffered_frames: 4,
        preload_neighbors: true,
        blurb: "30 FPS · native picture · 4 waiting frames",
    },
    QualityPreset {
        name: "ultra",
        label: "Max Quality",
        fps: None,
        visual: [5.0, 5.0, 10.0, 0.0, 5.0],
        render_scale_pct: 100,
        battery_fps_cap: 0,
        buffered_frames: 4,
        preload_neighbors: true,
        blurb: "Uncapped · boosted colour and sharpness",
    },
];

pub fn quality_preset(name: &str) -> &'static QualityPreset {
    QUALITY_PRESETS
        .iter()
        .find(|q| q.name == name)
        .unwrap_or(&QUALITY_PRESETS[2])
}

/// The paths the engine recorded in `recent.json` (the library's Favorites pill).
pub fn recent_paths() -> Vec<PathBuf> {
    std::fs::read_to_string(dir().join("recent.json"))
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

pub fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// Middle-truncates a long file name to `max` chars, keeping the head and
/// the tail (extension + resolution suffix) visible: WE/frame-rust
/// head-truncate (`anime-girl-by-the…`), which hides exactly the part
/// that distinguishes same-prefixed downloads.
pub fn middle_truncate(name: &str, max: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max || max < 8 {
        return name.to_string();
    }
    let head = (max - 1) / 2;
    let tail = max - 1 - head;
    let mut out: String = chars[..head].iter().collect();
    out.push('…');
    out.extend(&chars[chars.len() - tail..]);
    out
}

/// The studio's own settings (`%LOCALAPPDATA%\RustyWallpaper\settings.json`), handed to the
/// engine on Apply: LiteWallpaper's speed, transition, fps cap and pause rules.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    #[serde(default = "one")]
    pub speed: f64,
    #[serde(default = "half_second")]
    pub transition_ms: u64,
    /// "fade" (engine crossfade) or "circle" (hyprpaper's circle reveal)
    #[serde(default = "fade")]
    pub transition: String,
    #[serde(default)]
    pub max_fps: Option<u32>,
    #[serde(default)]
    pub pause_apps: Vec<String>,
    #[serde(default = "yes")]
    pub pause_fullscreen: bool,
    /// LiteWallpaper's Adjust tab: brightness, contrast, saturation, hue, sharpness (-100..=100)
    #[serde(default)]
    pub visual: [f64; 5],
    /// Inspector TARGET combo: "all" displays or "primary" only (studio-side, persisted)
    #[serde(default = "all_displays")]
    pub target: String,
    /// Inspector MONITOR MODE combo: "per-monitor" or "span" (sent to the engine)
    #[serde(default = "per_monitor")]
    pub monitor_mode: String,
    /// Audio: mute the wallpaper when another app is playing audio
    #[serde(default = "yes")]
    pub audio_mute_other: bool,
    /// Audio: mute the wallpaper while a fullscreen app runs
    #[serde(default = "yes")]
    pub audio_mute_fullscreen: bool,
    /// Behavior: what happens on focus loss (`keep` | `pause`)
    #[serde(default = "keep_str")]
    pub focus_mode: String,
    /// Behavior: what happens when covered by other windows (`keep` | `pause`)
    #[serde(default = "pause_str")]
    pub covered_mode: String,
    /// Behavior: fullscreen mode is 3-way in the engine (`pause` | `keep` | `release`);
    /// the bool above is the on/off face. Fullscreen selects the mode itself.
    #[serde(default = "pause_str")]
    pub fullscreen_mode: String,
    /// Behavior: power policy (`normal` | `reduce` | `pause`)
    #[serde(default = "reduce_str")]
    pub power_mode: String,
    /// Behavior: adaptive governor (`auto` | `quality` | `eco`)
    #[serde(default = "auto_str")]
    pub adaptive_mode: String,
    /// Playback quality: render-scale ceiling percent (50/60/70/75/85/100)
    #[serde(default = "hundred_u32")]
    pub render_scale_pct: u32,
    /// Playback quality: fps cap used while conserving power (0 = none)
    #[serde(default)]
    pub battery_fps_cap: u32,
    /// Playback quality: decoded frames kept ready per output (1|2|3|4)
    #[serde(default = "four_u32")]
    pub buffered_frames: u32,
    /// Playback quality: preload playlist/library neighbours
    #[serde(default = "yes")]
    pub preload_neighbors: bool,
    /// Playback quality: return memory when paused/stopped
    #[serde(default = "yes")]
    pub trim_on_pause: bool,
    /// Playback quality: only the primary display builds a presenter
    /// (others untouched). Empty/false = every display. Sent as
    /// behavior.only_output = "primary".
    #[serde(default)]
    pub single_output: bool,
    /// Behavior: global hotkeys master switch (the four bindings below)
    #[serde(default)]
    pub hotkeys: bool,
    /// Selector shortcut (`Win+T` default, `Ctrl+Alt+W` also always lives).
    /// Studio-side only: never enters the engine doc. Empty = defaults.
    #[serde(default)]
    pub hotkey_selector: String,
    #[serde(default)]
    pub hotkey_pause: String,
    #[serde(default)]
    pub hotkey_mute: String,
    #[serde(default)]
    pub hotkey_next: String,
    #[serde(default)]
    pub hotkey_prev: String,
    /// Behavior: day/night auto-switch (`off` | `theme` | `schedule`) + bounds
    #[serde(default = "off_str")]
    pub auto_switch_mode: String,
    #[serde(default)]
    pub day_path: String,
    #[serde(default)]
    pub day_poster: String,
    #[serde(default)]
    pub night_path: String,
    #[serde(default)]
    pub night_poster: String,
    #[serde(default = "day_hour_default")]
    pub day_hour: u32,
    #[serde(default = "night_hour_default")]
    pub night_hour: u32,
    /// Behavior: start with Windows (engine startup task, queried live)
    #[serde(default)]
    pub start_with_windows: bool,
    /// Appearance: accent colour as `#RRGGBB`; empty = the house teal
    /// (dark `#2DD4BF`, light `#0F766E`). Studio-side only; never sent
    /// to the engine. Drives `Palette` accent + the recolored brand mark.
    #[serde(default)]
    pub accent_color: String,
    /// Appearance: UI font family; empty = RustyFiles' default story
    /// (Segoe UI Variable Text when installed, else Segoe UI / system).
    /// `Inal Sans` names the bundled faces in `src/ui_font.rs`.
    #[serde(default)]
    pub font_family: String,
    /// Appearance: UI text size, percent of the usual 16px rem
    /// (87/93/100/112/125 like RustyFiles). Studio-side only.
    #[serde(default = "hundred_u16")]
    pub text_percent: u16,
    /// Appearance: UI animations (`system` | `on` | `off`) — studio-side
    /// only, resolved by `motion::AnimPref` and pushed via
    /// `App::set_reduce_motion`; never sent to the engine (its strict
    /// parser would reject the key).
    #[serde(default = "anim_system")]
    pub animations: String,
    /// Behavior: desktop chrome master switches — each defaults on; off
    /// hides that whole surface from the desktop (see Desktop page).
    #[serde(default = "yes")]
    pub show_taskbar: bool,
    #[serde(default = "yes")]
    pub show_widgets: bool,
    #[serde(default = "yes")]
    pub show_start_menu: bool,
    #[serde(default = "yes")]
    pub show_radial: bool,
    #[serde(default = "yes")]
    pub show_hud: bool,
    /// Explorer's desktop icon/file layer (the SysListView32 under
    /// SHELLDLL_DefView). Off hides every desktop icon and file;
    /// reconciled against the live visibility on apply (the DESK
    /// widget can also flip it — the switch re-reads, never assumes).
    #[serde(default = "yes")]
    pub show_desktop_icons: bool,
    /// Per-monitor wallpaper assignment: monitor name -> wallpaper path.
    /// Sent to the engine as `assign` (see `engine::assign_monitors`);
    /// monitors absent here follow the shared selection.
    #[serde(default)]
    pub monitor_assignments: std::collections::BTreeMap<String, String>,
    /// Per-monitor fit override (monitor name -> fill|fit|stretch|center).
    /// Absent = the shared fit. Rides the per-output assignment document.
    #[serde(default)]
    pub monitor_fits: std::collections::BTreeMap<String, String>,
    /// Audio: master mute + volume (0..=100)
    #[serde(default = "yes")]
    pub audio_muted: bool,
    /// Library presentation (WE-shaped studio): `false` = list rows
    /// (LiteWallpaper default), `true` = 2-column thumbnail grid.
    #[serde(default)]
    pub library_grid: bool,
    /// Library tile density (frame-rust's S/M/L): 0 compact (158px),
    /// 1 medium (212px, default), 2 large (276px). Studio-side only.
    #[serde(default = "density_default")]
    pub library_density: u8,
    /// The frame-rust Filter Results drawer is open beside the grid.
    #[serde(default)]
    pub filter_drawer_open: bool,
    /// Quality preset (`low` | `medium` | `high` | `ultra`): maps to the
    /// fps cap + visual sliders below. Studio-side only (the preset name
    /// never enters the engine document).
    #[serde(default = "quality_default")]
    pub quality_preset: String,
    #[serde(default = "volume_default")]
    pub audio_volume: i32,
    /// Lighter copies (Muivly "Lighten"): when on, a wallpaper with a
    /// re-encoded light copy in `library/light/` plays THAT file
    /// (screen-sized, 1 reference frame) instead of the original.
    /// The original is never touched or deleted; off is byte-identical
    /// to pre-feature behaviour. Studio-side only.
    #[serde(default)]
    pub use_light_copies: bool,
    /// Remembered studio window frame (px; `window_max` for a maximized
    /// window). Written when the studio closes; absent = the centred
    /// 1280x780 default. Studio-side only.
    #[serde(default)]
    pub window_set: bool,
    #[serde(default)]
    pub window_max: bool,
    #[serde(default)]
    pub window_x: f32,
    #[serde(default)]
    pub window_y: f32,
    #[serde(default = "win_w_default")]
    pub window_w: f32,
    #[serde(default = "win_h_default")]
    pub window_h: f32,
}

pub fn win_w_default() -> f32 {
    1280.0
}
pub fn win_h_default() -> f32 {
    780.0
}

pub fn hundred_u16() -> u16 {
    100
}
pub fn hundred_u32() -> u32 {
    100
}
pub fn four_u32() -> u32 {
    4
}

pub fn anim_system() -> String {
    "system".into()
}
pub fn one() -> f64 {
    1.0
}
pub fn half_second() -> u64 {
    500
}
pub fn fade() -> String {
    "circle".into()
}
pub fn yes() -> bool {
    true
}
pub fn all_displays() -> String {
    "all".into()
}
pub fn per_monitor() -> String {
    "per-monitor".into()
}
pub fn keep_str() -> String {
    "keep".into()
}
pub fn pause_str() -> String {
    "pause".into()
}
pub fn reduce_str() -> String {
    "reduce".into()
}
pub fn auto_str() -> String {
    "auto".into()
}
pub fn off_str() -> String {
    "off".into()
}
pub fn day_hour_default() -> u32 {
    6
}
pub fn night_hour_default() -> u32 {
    18
}
pub fn volume_default() -> i32 {
    50
}
pub fn density_default() -> u8 {
    1
}
pub fn quality_default() -> String {
    "high".into()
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
            focus_mode: "keep".into(),
            covered_mode: "pause".into(),
            fullscreen_mode: "pause".into(),
            power_mode: "reduce".into(),
            adaptive_mode: "auto".into(),
            render_scale_pct: 100,
            battery_fps_cap: 0,
            buffered_frames: 4,
            preload_neighbors: true,
            trim_on_pause: true,
            single_output: false,
            hotkeys: false,
            hotkey_selector: String::new(),
            hotkey_pause: String::new(),
            hotkey_mute: String::new(),
            hotkey_next: String::new(),
            hotkey_prev: String::new(),
            auto_switch_mode: "off".into(),
            day_path: String::new(),
            day_poster: String::new(),
            night_path: String::new(),
            night_poster: String::new(),
            day_hour: 6,
            night_hour: 18,
            start_with_windows: false,
            accent_color: String::new(),
            font_family: String::new(),
            text_percent: 100,
            animations: "system".into(),
            show_taskbar: true,
            show_widgets: true,
            show_start_menu: true,
            show_desktop_icons: true,
            show_radial: true,
            show_hud: true,
            monitor_assignments: Default::default(),
            monitor_fits: Default::default(),
            audio_muted: true,
            library_grid: true,
            library_density: 1,
            filter_drawer_open: false,
            quality_preset: "high".into(),
            audio_volume: 50,
            use_light_copies: false,
            window_set: false,
            window_max: false,
            window_x: 0.0,
            window_y: 0.0,
            window_w: 1280.0,
            window_h: 780.0,
        }
    }
}

/// Display label for a pause rule, e.g. `pause` -> "Pause wallpaper".
pub fn behavior_label(mode: &str) -> &'static str {
    match mode {
        "pause" => "Pause wallpaper",
        "release" => "Release wallpaper",
        _ => "Keep running",
    }
}

/// One line describing the effective automation state (Preferences footer).
pub fn automation_summary(s: &Settings) -> String {
    let hotkeys = if s.hotkeys { "On" } else { "Disabled" };
    let day = if s.day_path.is_empty() { "Unassigned" } else { "Set" };
    let night = if s.night_path.is_empty() { "Unassigned" } else { "Set" };
    format!("Hotkeys: {hotkeys} · Day: {day} · Night: {night}")
}

/// The accent colour as written (`#RRGGBB`/`RRGGBB`/`#RGB`), `None` when
/// empty or not a colour (rustyfiles' `rf_win::accent::parse_hex`).
pub fn parse_hex_color(text: &str) -> Option<u32> {
    let t = text.trim().trim_start_matches('#');
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match t.len() {
        6 => u32::from_str_radix(t, 16).ok(),
        3 => {
            let d: Vec<u32> = t.chars().filter_map(|c| c.to_digit(16)).collect();
            Some((d[0] * 17) << 16 | (d[1] * 17) << 8 | d[2] * 17)
        }
        _ => None,
    }
}

/// A colour as it is kept in the settings: `#RRGGBB`.
pub fn to_hex_color(color: u32) -> String {
    format!("#{:06X}", color & 0xFF_FFFF)
}

/// The base rem size (px) for a text-size percent (RustyFiles' `rem_for`).
pub fn rem_for_percent(percent: u16) -> f32 {
    16.0 * f32::from(percent.clamp(75, 125)) / 100.0
}

/// RustyFiles' Fluent accent choices, plus the house teal.
pub const ACCENT_CHOICES: [u32; 10] = [
    0x2DD4BF, 0x0078D4, 0x8764B8, 0xE3008C, 0xE81123, 0xF7630C, 0xFFB900, 0x107C10, 0x00B7C3, 0x69797E,
];

pub fn load_settings() -> Settings {
    std::fs::read_to_string(dir().join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_settings(s: &Settings) {
    let dir = dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(t) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(dir.join("settings.json"), t);
    }
}

/// The runtime's `PlaybackSettings` document, built from the studio's settings: the runtime
/// replaces all of its settings with this document on every Apply.
pub fn engine_settings(s: &Settings) -> serde_json::Value {
    // The fullscreen bool is the on/off face; the 3-way mode rides underneath
    // so Release stays selectable. Off always means engine-keep.
    let fullscreen = if s.pause_fullscreen {
        if s.fullscreen_mode == "release" { "release" } else { "pause" }
    } else {
        "keep"
    };
    // NOTE: no desktop-visibility keys here — PlaybackSettings::parse
    // rejects unknown keys, so the studio sends those through the
    // tool-config verbs instead (apply_desktop_visibility).
    let mut behavior = serde_json::json!({
        "fullscreen": fullscreen,
        "focus": s.focus_mode,
        "covered": s.covered_mode,
        "power": s.power_mode,
        "hotkeys": s.hotkeys,
        "transition_ms": s.transition_ms,
        "transition": s.transition,
        "pause_apps": s.pause_apps,
        "adaptive_mode": s.adaptive_mode,
    });
    let obj = behavior.as_object_mut().expect("behavior object");
    if !s.hotkey_pause.is_empty() {
        obj.insert("hotkey_pause".into(), serde_json::json!(s.hotkey_pause));
    }
    if !s.hotkey_mute.is_empty() {
        obj.insert("hotkey_mute".into(), serde_json::json!(s.hotkey_mute));
    }
    if !s.hotkey_next.is_empty() {
        obj.insert("hotkey_next".into(), serde_json::json!(s.hotkey_next));
    }
    if !s.hotkey_prev.is_empty() {
        obj.insert("hotkey_prev".into(), serde_json::json!(s.hotkey_prev));
    }
    // Quality dials: sent only when non-default so untouched
    // settings stay out of the engine doc (its parser is strict but
    // the new keys are allowlisted; defaults elide for cleanliness).
    if s.render_scale_pct != 100 {
        obj.insert("render_scale_pct".into(), serde_json::json!(s.render_scale_pct));
    }
    if s.battery_fps_cap != 0 {
        obj.insert("battery_fps_cap".into(), serde_json::json!(s.battery_fps_cap));
    }
    if s.buffered_frames != 4 {
        obj.insert("buffered_frames".into(), serde_json::json!(s.buffered_frames));
    }
    if !s.preload_neighbors {
        obj.insert("preload_neighbors".into(), serde_json::json!(false));
    }
    if !s.trim_on_pause {
        obj.insert("trim_on_pause".into(), serde_json::json!(false));
    }
    if s.single_output {
        obj.insert("only_output".into(), serde_json::json!("primary"));
    }
    if s.auto_switch_mode != "off"
        || !s.day_path.is_empty()
        || !s.night_path.is_empty()
        || s.day_hour != 6
        || s.night_hour != 18
    {
        // Day/night slots play through the same playable-path rule as
        // the shared wallpaper: light copy when opted in and present,
        // else the stored original. Posters stay the original's (the
        // light copy is a re-encode of the same picture).
        let resolve = |p: &str| -> String {
            if p.is_empty() {
                return String::new();
            }
            playable_path(std::path::Path::new(p), s.use_light_copies)
                .to_string_lossy()
                .into_owned()
        };
        obj.insert("auto_switch_mode".into(), serde_json::json!(s.auto_switch_mode));
        obj.insert("day_path".into(), serde_json::json!(resolve(&s.day_path)));
        obj.insert("day_poster".into(), serde_json::json!(s.day_poster));
        obj.insert("night_path".into(), serde_json::json!(resolve(&s.night_path)));
        obj.insert("night_poster".into(), serde_json::json!(s.night_poster));
        obj.insert("day_hour".into(), serde_json::json!(s.day_hour));
        obj.insert("night_hour".into(), serde_json::json!(s.night_hour));
    }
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
        "behavior": behavior,
        "audio": {"muted": s.audio_muted, "volume": s.audio_volume.clamp(0, 100), "auto_mute_other_audio": s.audio_mute_other, "auto_mute_fullscreen": s.audio_mute_fullscreen},
    })
}

/// The frame-0 poster the runtime requires for a video, made with the vendored LiteWallpaper
/// codec path (`make_preview`: Media Foundation frame 0 → PNG, at most 1280×720).
pub fn poster_path(video: &Path) -> PathBuf {
    if media_kind(video) == "web" {
        // Web wallpapers have no frame to grab; a drawn globe stands in.
        return dir().join("posters").join(format!("web-{}.png", poster_stem(video)));
    }
    if media_kind(video) != "video" {
        return video.to_path_buf();
    }
    let stem = video
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "wallpaper".into());
    dir().join("posters").join(format!("{stem}.png"))
}

/// The hover-animated preview thumb (`posters\<stem>.anim.gif`),
/// generated beside the still poster. `None` until generated.
pub fn animated_thumb_path(video: &Path) -> PathBuf {
    let stem = video
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "wallpaper".into());
    dir().join("posters").join(format!("{stem}.anim.gif"))
}

/// The animated thumb path IF it already exists on disk. Render must
/// never generate: thumbnail decoding is seconds of Media Foundation
/// work and would freeze the UI thread on the first paint of every
/// tile. Generation happens on the background executor (see
/// `ensure_animated_thumb` in studio.rs); render only reads.
pub fn animated_thumb_if_exists(video: &Path) -> Option<PathBuf> {
    let thumb = animated_thumb_path(video);
    thumb.exists().then_some(thumb)
}

/// Generates the animated thumb when stale/absent; returns the path if
/// generation succeeded. Best-effort: any failure is `None` and the
/// tile keeps its static poster (frame-rust falls back the same way).
/// Call OFF the render path only.
///
/// Single-flight per video AND globally one-at-a-time (`Mutex`):
/// hover sweeps and import bursts must never queue concurrent full-file
/// Media Foundation decodes — that was the studio RAM spike (each job
/// holds a multi-MB frame buffer plus a decoder pool).
pub fn animated_thumb(video: &Path) -> Option<PathBuf> {
    static IN_FLIGHT: Mutex<Option<PathBuf>> = Mutex::new(None);
    {
        let mut guard = IN_FLIGHT.lock().ok()?;
        if guard.is_some() {
            return None;
        }
        *guard = Some(video.to_path_buf());
    }
    let result = animated_thumb_claimed(video);
    if let Ok(mut guard) = IN_FLIGHT.lock() {
        *guard = None;
    }
    result
}

fn animated_thumb_claimed(video: &Path) -> Option<PathBuf> {
    if media_kind(video) != "video" {
        return None;
    }
    let dirp = dir().join("posters");
    std::fs::create_dir_all(&dirp).ok()?;
    let thumb = animated_thumb_path(video);
    let fresh = match (thumb.metadata(), video.metadata()) {
        (Ok(t), Ok(v)) => t.modified().ok().map(|tm| tm >= v.modified().unwrap_or(tm)).unwrap_or(false) && t.len() > 0,
        _ => false,
    };
    if !fresh {
        crate::media_jobs::make_animated_thumb(video, &thumb).ok()?;
    }
    thumb.exists().then_some(thumb)
}

pub fn poster_for(video: &Path) -> Result<String, String> {
    if media_kind(video) == "web" {
        if !video.is_file() {
            return Err(format!("{} is not in the library any more", video.display()));
        }
        let dir = dir().join("posters");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let poster = poster_path(video);
        let stale = poster
            .metadata()
            .map(|m| m.len() == 0)
            .unwrap_or(true);
        if stale {
            write_web_poster(&poster)?;
        }
        return Ok(poster.to_string_lossy().into_owned());
    }
    if media_kind(video) != "video" {
        if !video.is_file() {
            return Err(format!("{} is not in the library any more", video.display()));
        }
        return Ok(video.to_string_lossy().into_owned());
    }
    let dir = dir().join("posters");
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
        crate::media_jobs::make_preview(video, &poster).map_err(|e| e.to_string())?;
    }
    Ok(poster.to_string_lossy().into_owned())
}


fn poster_stem(video: &Path) -> String {
    video
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "wallpaper".into())
}

/// A 480x270 card with a teal wireframe globe: the stand-in thumbnail for
/// a web wallpaper, which has no video frame to grab.
fn write_web_poster(path: &Path) -> Result<(), String> {
    let w = 480u32;
    let h = 270u32;
    let mut img = image::RgbaImage::new(w, h);
    let cx = w as f32 / 2.0;
    let cy = h as f32 / 2.0;
    let r = 74.0f32;
    for y in 0..h {
        for x in 0..w {
            let fx = x as f32 - cx;
            let fy = y as f32 - cy;
            let d = (fx * fx + fy * fy).sqrt();
            // Vertical shade from #10171a to #0e2b29.
            let t = y as f32 / h as f32;
            let mut c = [
                16.0 - 2.0 * t,
                23.0 + 20.0 * t,
                26.0 + 15.0 * t,
            ];
            let ring = (d - r).abs() < 2.0;
            let meridian = ((fx / (r * 0.42)).powi(2) + (fy / r).powi(2) - 1.0).abs() < 0.03
                && fx.abs() <= r;
            let equator = fy.abs() < 1.6 && fx.abs() <= r;
            if d <= r && (ring || meridian || equator) {
                c = [47.0, 214.0, 201.0];
            }
            img.put_pixel(x, y, image::Rgba([c[0] as u8, c[1] as u8, c[2] as u8, 255]));
        }
    }
    img.save(path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod settings_tests {
    use super::*;

    #[test]
    fn new_switches_default_on_except_startup() {
        let s = Settings::default();
        assert!(s.show_taskbar && s.show_widgets && s.show_start_menu && s.show_radial && s.show_hud && s.show_desktop_icons);
        assert!(!s.start_with_windows);
    }

    #[test]
    fn engine_document_has_only_the_accepted_keys() {
        // The engine's strict parser (keys()) rejects anything extra, so
        // the document must stay exactly speed/fps_cap/visual/behavior/audio.
        let doc = engine_settings(&Settings::default());
        let obj = doc.as_object().unwrap();
        let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
        keys.sort();
        assert_eq!(keys, vec!["audio", "behavior", "fps_cap", "speed", "visual"]);
    }

    #[test]
    fn monitor_assignments_default_empty() {
        assert!(Settings::default().monitor_assignments.is_empty());
    }

    #[test]
    fn accent_and_type_defaults_are_rustyfiles() {
        let s = Settings::default();
        assert!(s.accent_color.is_empty());
        assert!(s.font_family.is_empty());
        assert_eq!(s.text_percent, 100);
        assert_eq!(parse_hex_color("#F7630C"), Some(0xF7630C));
        assert_eq!(parse_hex_color("#abc"), Some(0xAABBCC));
        assert_eq!(parse_hex_color("turuncu"), None);
        assert_eq!(to_hex_color(0xF7630C), "#F7630C");
        assert!((rem_for_percent(87) - 13.92).abs() < 0.01);
        assert!((rem_for_percent(125) - 20.0).abs() < 0.01);
    }

    #[test]
    fn animations_default_to_system() {
        assert_eq!(Settings::default().animations, "system");
    }

    #[test]
    fn middle_truncate_keeps_head_and_tail() {
        let long = "anime-girl-by-the-sunset-window.3840x2160.mp4";
        let out = middle_truncate(long, 24);
        // head 11 + "…" + tail 12 = 24 chars
        assert_eq!(out, "anime-girl-…840x2160.mp4");
        assert_eq!(out.chars().count(), 24);
        assert_eq!(middle_truncate("short.mp4", 24), "short.mp4");
        assert_eq!(middle_truncate("x.mp4", 4), "x.mp4");
    }

    #[test]
    fn behavior_labels_match_the_modes() {
        assert_eq!(behavior_label("pause"), "Pause wallpaper");
        assert_eq!(behavior_label("release"), "Release wallpaper");
        assert_eq!(behavior_label("keep"), "Keep running");
    }

    #[test]
    fn automation_summary_reflects_state() {
        let s = Settings::default();
        assert_eq!(automation_summary(&s), "Hotkeys: Disabled · Day: Unassigned · Night: Unassigned");
    }
}
