//! The Wallpaper Engine library connection (issue #5): the studio lists the
//! wallpapers the user already owns in Wallpaper Engine instead of asking for
//! copies. frame-scene's library scanner does the discovery (Steam
//! `libraryfolders.vdf`, `steamapps/workshop/content/431960`, and Wallpaper
//! Engine's own `projects/defaultprojects` and `projects/myprojects`) — the
//! same discovery frame-rust uses — and every entry is handed to the engine by
//! the path it already lives at: a scene or web project folder, or the video
//! file inside a video project. Nothing is copied, moved or written here.

use std::path::PathBuf;

use frame_scene::{WallpaperLibraryEntry, WallpaperType, scan_wallpaper_library};

/// The engine-addressable paths of the wallpapers found in the user's own
/// Wallpaper Engine library. Strictly read-only: nothing is copied or moved.
pub fn scan() -> Vec<PathBuf> {
    let result = scan_wallpaper_library(&[], None);
    let mut entries: Vec<PathBuf> = Vec::new();
    for item in &result.entries {
        if let Some(path) = engine_path(item)
            && !entries.iter().any(|have| same_path(have, &path))
        {
            entries.push(path);
        }
    }
    entries
}

/// The path the engine can play for a discovered project, if it is a kind the
/// engine runs. Applications, Live2D models and presets are skipped: handing
/// them over would only fail on Apply.
fn engine_path(entry: &WallpaperLibraryEntry) -> Option<PathBuf> {
    match entry.wallpaper_type {
        // A scene project folder (project.json beside scene.pkg or scene.json)
        // and a web project folder both run in place, and keeping the folder
        // lets the library tile find the project's own preview.jpg.
        WallpaperType::Scene | WallpaperType::Web => Some(entry.dir.clone()),
        // A video wallpaper project is one media file inside the folder.
        WallpaperType::Video => entry
            .entry_file
            .is_file()
            .then(|| entry.entry_file.clone()),
        _ => None,
    }
}

fn same_path(a: &std::path::Path, b: &std::path::Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(&b.to_string_lossy())
}
