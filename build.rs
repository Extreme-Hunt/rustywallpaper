//! Embeds `rustywallpaper.rc` (app icon id 1 + version info) into the studio and engine
//! binaries, the way rustyfiles embeds its icon: GPUI loads icon id 1 for its windows and
//! the tray extracts it from the exe.

fn main() {
    println!("cargo:rerun-if-changed=rustywallpaper.rc");
    println!("cargo:rerun-if-changed=assets-logo/rustywallpaper.ico");
    let out = std::env::var("OUT_DIR").unwrap();
    let copy = std::path::Path::new(&out).join("rustywallpaper.rc");
    let text = std::fs::read_to_string("rustywallpaper.rc").expect("read .rc");
    // rc paths are relative to the .rc file; point the icon at the absolute source.
    let ico_abs = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets-logo/rustywallpaper.ico");
    let text = text.replace(
        "assets-logo/rustywallpaper.ico",
        &ico_abs.to_string_lossy().replace('\\', "/"),
    );
    // The version info follows Cargo.toml instead of a second hand-kept copy.
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version
        .split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0).to_string())
        .chain(std::iter::repeat("0".to_string()))
        .take(4)
        .collect::<Vec<_>>()
        .join(",");
    let text = text
        .replace("0,1,0,0", &numbers)
        .replace("\"0.1.0\"", &format!("\"{version}\""));
    std::fs::write(&copy, text).expect("write .rc copy");
    embed_resource::compile_for(&copy, ["rustywallpaper"], embed_resource::NONE)
        .manifest_optional()
        .expect("embed resources");
}
