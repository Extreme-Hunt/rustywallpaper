//! Subset of frame-rust's `frame-scene` crate: the `project.json` data model
//! (WallpaperProject, WallpaperType, ProjectProperty) and the tolerant serde
//! helpers it uses. Taken from frame-rust 2.3.3 (MIT OR Apache-2.0, see
//! ../LICENSE-APACHE and ../LICENSE-MIT); scene/material/particle/steam modules
//! are not vendored because the web wallpaper host does not need them.

pub mod flex;
pub mod jsonc;
pub mod project;

pub use project::{
    ComboOption, ProjectError, ProjectGeneral, ProjectProperty, Result, WallpaperProject,
    WallpaperType,
};

/// Returns the crate identifier for smoke testing the workspace layout.
#[must_use]
pub const fn crate_name() -> &'static str {
    "frame-scene"
}
