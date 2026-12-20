//! What is playing right now: `%LOCALAPPDATA%\RustyWallpaper\state.json`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
