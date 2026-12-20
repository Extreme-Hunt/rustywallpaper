//! The engine link. `rustywallpaper-engine.exe` is the vendored LiteWallpaper runtime
//! (`vendor/litewall/runtime`); every action is one CLI call and the runtime answers with a
//! JSON document on stdout. The studio keeps no engine state file of its own.
//!
//! Verbs used here: `--set-video <path> --poster <png> --fit <fit> --settings-file <json>`,
//! `--settings --settings-file <json>`, `--status`, `--pause`, `--resume`, `--stop`.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::state;

pub fn engine_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("RUSTYWALLPAPER_ENGINE") {
        let path = PathBuf::from(path);
        return path.is_file().then_some(path);
    }
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let exe = dir.join("rustywallpaper-engine.exe");
    exe.is_file().then_some(exe)
}

fn hidden(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
}

/// Runs one engine command and returns its JSON answer. The first invocation of any verb
/// starts the resident runtime; that call returns as soon as the command is answered.
pub fn call(args: &[&str]) -> Result<Value, String> {
    let exe = engine_path()
        .ok_or_else(|| "rustywallpaper-engine.exe is not next to the studio".to_string())?;
    let mut cmd = Command::new(exe);
    cmd.args(args);
    hidden(&mut cmd);
    let out = cmd.output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let value: Option<Value> = serde_json::from_str(&text).ok();
    if !out.status.success() {
        return Err(match &value {
            Some(v) => v
                .get("error")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| text.clone()),
            None => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                if err.is_empty() {
                    text
                } else {
                    err
                }
            }
        });
    }
    let value = value.ok_or_else(|| if text.is_empty() { "engine gave no answer".to_string() } else { text })?;
    if value.get("ok").and_then(Value::as_bool) == Some(false) {
        let err = value
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("engine refused the command")
            .to_string();
        return Err(err);
    }
    Ok(value)
}

/// What the runtime says about itself right now (`--status`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// `not-running`, `static-fallback`, `starting`, `video`, ...
    pub state: String,
    pub path: String,
    pub fit: String,
    pub paused: bool,
    pub blocker: String,
    pub blocker_text: String,
    pub presents: u64,
    pub outputs: usize,
}

impl Now {
    /// A wallpaper is applied (motion, or the static fallback while the host is refused).
    pub fn active(&self) -> bool {
        !self.state.is_empty() && self.state != "not-running"
    }

    pub fn status_text(&self) -> String {
        match self.state.as_str() {
            "video" if self.paused => format!("Paused — {}", self.blocker_text),
            "video" => format!("Playing {} · fit {}", crate::file_name(&self.path), self.fit),
            "static-fallback" => {
                if self.blocker_text.is_empty() {
                    "Static fallback".to_string()
                } else {
                    self.blocker_text.clone()
                }
            }
            "" | "not-running" => "Nothing playing — the static wallpaper shows".to_string(),
            other => other.to_string(),
        }
    }
}

pub fn status() -> Option<Now> {
    let v = call(&["--status"]).ok()?;
    let s = |key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    let cfg = v.get("configuration").cloned().unwrap_or(Value::Null);
    let cfg_str = |key: &str| cfg.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    let counters = v.get("lifetime_counters").cloned().unwrap_or(Value::Null);
    Some(Now {
        state: s("state"),
        path: cfg_str("path"),
        fit: cfg_str("fit"),
        paused: v.get("paused_by_app_rule").and_then(Value::as_bool).unwrap_or(false)
            || v.get("gates").and_then(Value::as_f64).map(|g| g > 0.0).unwrap_or(false),
        blocker: s("blocker"),
        blocker_text: s("blocker_text"),
        presents: counters.get("presents").and_then(Value::as_u64).unwrap_or(0),
        outputs: v.get("outputs").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0),
    })
}

/// Writes the settings document the runtime reads (`--settings-file`) into the state dir and
/// returns its path.
pub fn write_settings(settings: &Value) -> Result<PathBuf, String> {
    let dir = state::dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("engine-settings.json");
    std::fs::write(&path, serde_json::to_string_pretty(settings).unwrap_or_default())
        .map_err(|e| e.to_string())?;
    Ok(path)
}

/// Applies a video: the runtime starts on the first call, crossfades on later ones.
/// `settings` is the full `PlaybackSettings` document (speed, fps cap, visual, behaviour,
/// audio); the runtime replaces its stored settings with it.
pub fn play(video: &str, poster: &str, fit: &str, settings: &Value) -> Result<Value, String> {
    let file = write_settings(settings)?;
    let file = file.to_string_lossy().into_owned();
    call(&[
        "--set-video",
        video,
        "--poster",
        poster,
        "--fit",
        fit,
        "--settings-file",
        &file,
    ])
}

pub fn set_settings(settings: &Value) -> Result<Value, String> {
    let file = write_settings(settings)?;
    let file = file.to_string_lossy().into_owned();
    call(&["--settings", "--settings-file", &file])
}

pub fn pause() -> Result<Value, String> {
    call(&["--pause"])
}

pub fn resume() -> Result<Value, String> {
    call(&["--resume"])
}

pub fn stop() -> Result<Value, String> {
    call(&["--stop"])
}
