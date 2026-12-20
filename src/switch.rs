//! Switching wallpapers while the engine runs: `--switch <video>` drops a request in
//! `%LOCALAPPDATA%\RustyWallpaper\switch.json`; the running engine picks it up, loads the new
//! video and crossfades from the old frame to the new one (LiteWallpaper's smooth transition)
//! instead of the studio stopping and starting the engine.
//!
//! When no engine is running there is nobody to take the request, so the caller falls back to
//! a normal `--apply`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Request {
    pub path: String,
    #[serde(default)]
    pub fit: Option<String>,
    #[serde(default)]
    pub speed: Option<f64>,
    #[serde(default)]
    pub transition_ms: Option<u64>,
}

pub fn file() -> PathBuf {
    super::state::dir().join("switch.json")
}

pub fn send(req: &Request) -> Result<(), String> {
    let dir = super::state::dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(req).map_err(|e| e.to_string())?;
    std::fs::write(file(), text).map_err(|e| e.to_string())
}

/// Reads and removes the request, if there is one. The engine polls this between frames.
pub fn take() -> Option<Request> {
    let path = file();
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    serde_json::from_str(&text).ok()
}
