//! The Wallpaper Engine library connection (issue #5): the studio lists the
//! wallpapers the user already owns in Wallpaper Engine instead of asking for
//! copies. frame-scene's library scanner does the discovery (Steam
//! `libraryfolders.vdf`, `steamapps/workshop/content/431960`, Wallpaper
//! Engine's own `projects/defaultprojects` and `projects/myprojects`, plus the
//! folders the user added for wallpapers downloaded elsewhere) — the same
//! discovery frame-rust uses — and every entry is handed to the engine by the
//! path it already lives at: a scene or web project folder, or the video file
//! inside a video project. Nothing is copied, moved or written here.

use std::path::PathBuf;

use frame_scene::{WallpaperLibraryEntry, WallpaperType, scan_wallpaper_library};

/// The engine-addressable paths of the wallpapers found in the user's own
/// Wallpaper Engine library and in `extra_dirs` (folders of downloaded WE
/// wallpapers; no Steam or Wallpaper Engine install needed for those).
/// Strictly read-only: nothing is copied or moved.
pub fn scan(extra_dirs: &[PathBuf]) -> Vec<PathBuf> {
    let result = scan_wallpaper_library(extra_dirs, None);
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

/// Asks the user for a folder of downloaded Wallpaper Engine wallpapers with
/// the Windows folder picker. Runs off the UI thread (a background executor
/// task): the dialog pumps its own modal loop until the user answers.
pub fn pick_folder() -> Option<PathBuf> {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    // STA is what the shell dialog expects; COM is uninitialised on a fresh
    // executor thread, and a second call just bumps the count for this thread.
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let picked = pick_folder_blocking();
    if hr.is_ok() {
        unsafe { CoUninitialize() };
    }
    picked
}

fn pick_folder_blocking() -> Option<PathBuf> {
    use windows::core::HSTRING;
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog,
        SIGDN_FILESYSPATH,
    };
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let options = dialog.GetOptions().ok()?;
        dialog
            .SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
            .ok()?;
        let _ = dialog.SetTitle(&HSTRING::from(
            "Choose a folder of Wallpaper Engine wallpapers",
        ));
        // The picker runs on a background thread and the studio is not
        // foreground when it is driven in the background, so name its own
        // top-level window as the owner (an unowned dialog can open behind
        // whatever window was foreground).
        let owner = FindWindowW(None, windows::core::w!("RustyWallpaper")).ok();
        dialog.Show(owner).ok()?;
        let item = dialog.GetResult().ok()?;
        // IShellItem has no GetPath in windows 0.62; the filesystem display
        // name is the same shell-allocated string.
        let path = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as *const _));
        text.map(PathBuf::from)
    }
}
