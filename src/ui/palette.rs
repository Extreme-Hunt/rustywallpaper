//! Command palette (Ctrl+Shift+P / F1): fuzzy-filter the studio's
//! commands and run one. Based on rustyfiles' `command_palette.rs`
//! (`Cmd` table, subsequence filter, row list) reduced to what this
//! window owns: pages, playback commands, library, fit, animations.
//! Keyboard (`↑`/`↓`/`enter`/`esc`, typing) is handled by the studio
//! root's key handler; this module owns the table, the filter (pure,
//! tested) and the overlay render.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gpui_kit::component::input::Input;

use crate::fit::Fit;
use crate::layout;
use crate::motion::AnimPref;
use crate::state::{library_dir, open_folder, save_settings, Settings};
use crate::Studio;

/// One palette command: label, shown shortcut, and the id that runs it.
struct Cmd {
    label: &'static str,
    keys: &'static str,
    id: CmdId,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CmdId {
    Page(i32),
    Apply,
    TogglePause,
    Restore,
    Refresh,
    OpenLibrary,
    AddWallpaper,
    Fit(Fit),
    Anim(AnimPref),
    ResetDefaults,
}

fn commands() -> Vec<Cmd> {
    vec![
        Cmd { label: "Go to Wallpaper", keys: "", id: CmdId::Page(layout::PAGE_WALLPAPER) },
        Cmd { label: "Go to Playlists", keys: "", id: CmdId::Page(layout::PAGE_PLAYLISTS) },
        Cmd { label: "Go to Preferences", keys: "", id: CmdId::Page(layout::PAGE_PREFERENCES) },
        Cmd { label: "Go to Performance", keys: "", id: CmdId::Page(layout::PAGE_PERFORMANCE) },
        Cmd { label: "Go to Widgets", keys: "", id: CmdId::Page(layout::PAGE_WIDGETS) },
        Cmd { label: "Apply wallpaper", keys: "", id: CmdId::Apply },
        Cmd { label: "Pause / resume", keys: "", id: CmdId::TogglePause },
        Cmd { label: "Restore desktop", keys: "", id: CmdId::Restore },
        Cmd { label: "Refresh library", keys: "", id: CmdId::Refresh },
        Cmd { label: "Open library folder", keys: "", id: CmdId::OpenLibrary },
        Cmd { label: "Add wallpaper", keys: "", id: CmdId::AddWallpaper },
        Cmd { label: "Fit: Fill", keys: "", id: CmdId::Fit(Fit::Fill) },
        Cmd { label: "Fit: Fit", keys: "", id: CmdId::Fit(Fit::Fit) },
        Cmd { label: "Fit: Stretch", keys: "", id: CmdId::Fit(Fit::Stretch) },
        Cmd { label: "Fit: Center", keys: "", id: CmdId::Fit(Fit::Center) },
        Cmd { label: "Animations: System", keys: "", id: CmdId::Anim(AnimPref::System) },
        Cmd { label: "Animations: On", keys: "", id: CmdId::Anim(AnimPref::On) },
        Cmd { label: "Animations: Off", keys: "", id: CmdId::Anim(AnimPref::Off) },
        Cmd { label: "Reset Preferences defaults", keys: "", id: CmdId::ResetDefaults },
    ]
}

/// Fuzzy score of `query` against `label`: subsequence match (letters in
/// order, case-insensitive); prefix beats substring beats scattered, and
/// shorter labels win ties. `None` = no match. Empty query matches all
/// at score 0 (the table order is the order shown).
pub fn fuzzy_score(query: &str, label: &str) -> Option<i32> {
    let q = query.trim().to_ascii_lowercase();
    let l = label.to_ascii_lowercase();
    if q.is_empty() {
        return Some(0);
    }
    if l.starts_with(&q) {
        return Some(1000 - l.len() as i32);
    }
    if let Some(at) = l.find(&q) {
        return Some(500 - at as i32 - l.len() as i32);
    }
    // scattered subsequence
    let mut it = l.chars();
    for ch in q.chars() {
        if !it.by_ref().any(|c| c == ch) {
            return None;
        }
    }
    Some(100 - l.len() as i32)
}

/// The commands matching `query`, best first (table order breaks ties).
pub fn palette_filtered(query: &str) -> Vec<CmdId> {
    let mut scored: Vec<(i32, usize, CmdId)> = commands()
        .iter()
        .enumerate()
        .filter_map(|(i, c)| fuzzy_score(query, c.label).map(|s| (s, i, c.id)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, id)| id).collect()
}

fn label_of(id: CmdId) -> &'static str {
    commands()
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.label)
        .unwrap_or("")
}

/// Runs one palette command on the studio.
pub fn run_palette_row(studio: &mut Studio, id: CmdId, cx: &mut Context<Studio>) {
    match id {
        CmdId::Page(page) => studio.goto_page(page, cx),
        CmdId::Apply => studio.apply(cx),
        CmdId::TogglePause => studio.toggle_pause(cx),
        CmdId::Restore => studio.stop(cx),
        CmdId::Refresh => studio.refresh(cx),
        CmdId::OpenLibrary => {
            open_folder(&library_dir());
            cx.notify();
        }
        CmdId::AddWallpaper => {
            open_folder(&library_dir());
            studio.refresh(cx);
        }
        CmdId::Fit(fit) => {
            studio.fit = fit;
            studio.toast(format!("Fit: {}", fit.name()), cx);
        }
        CmdId::Anim(pref) => {
            studio.set_anim_pref(pref, cx);
            studio.toast(format!("Animations: {}", pref.code()), cx);
        }
        CmdId::ResetDefaults => {
            studio.settings = Settings::default();
            save_settings(&studio.settings);
            studio.toast("Preferences reset to defaults", cx);
            cx.notify();
        }
    }
}

/// The palette overlay: a dim scrim, a centered panel with the query
/// line and the matching commands. The studio root owns the keyboard.
pub fn render_palette(studio: &Studio, cx: &mut Context<Studio>) -> AnyElement {
    let p = studio.p;
    let rows = palette_filtered(&studio.palette_query);
    let cursor = studio.palette_cursor.min(rows.len().saturating_sub(1));
    let shown: Vec<CmdId> = rows.iter().copied().take(10).collect();

    let mut list = v_flex().w_full().gap_0p5().p_2();
    if shown.is_empty() {
        list = list.child(
            div()
                .px_3()
                .py_2()
                .text_sm()
                .text_color(p.text_secondary)
                .child("No matching commands"),
        );
    }
    for (i, id) in shown.iter().enumerate() {
        let id = *id;
        let on = i == cursor;
        list = list.child(
            h_flex()
                .id(("palette-row", i))
                .w_full()
                .h(px(34.))
                .px_3()
                .rounded(px(6.))
                .items_center()
                .justify_between()
                .text_sm()
                .when(on, |d| d.bg(p.selection).text_color(p.text))
                .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)))
                .child(label_of(id).to_string())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    run_palette_row(this, id, cx);
                    this.palette_open = false;
                    cx.notify();
                })),
        );
    }

    let panel = v_flex()
        .w(px(560.))
        .rounded(px(10.))
        .border_1()
        .border_color(p.divider)
        .bg(p.card_bg)
        .shadow_lg()
        .overflow_hidden()
        .child(
            h_flex()
                .w_full()
                .px_3()
                .h(px(44.))
                .items_center()
                .gap_2()
                .border_b_1()
                .border_color(p.divider)
                .child(
                    div()
                        .flex_1()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(Input::new(&studio.palette_input).appearance(false).px_0()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_tertiary)
                        .child("↑↓ navigate · enter run · esc close"),
                ),
        )
        .child(list);

    div()
        .absolute()
        .inset_0()
        .flex()
        .justify_center()
        .child(
            div()
                .absolute()
                .inset_0()
                .bg(gpui_kit::hsla(0., 0., 0., 0.45)),
        )
        .child(
            v_flex()
                .w_full()
                .items_center()
                .pt(px(90.))
                .child(panel),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_lists_everything_in_table_order() {
        let all = palette_filtered("");
        assert_eq!(all.len(), commands().len());
        assert_eq!(all[0], CmdId::Page(layout::PAGE_WALLPAPER));
    }

    #[test]
    fn prefix_beats_substring_beats_scattered() {
        // "fit" is a prefix of the Fit commands, a substring of nothing else
        let scored = palette_filtered("fit");
        assert!(scored.iter().all(|id| matches!(id, CmdId::Fit(_))));
        // scattered subsequence still matches ("apl" in "Apply wallpaper")
        assert!(fuzzy_score("apl", "Apply wallpaper").is_some());
        assert!(fuzzy_score("zzz", "Apply wallpaper").is_none());
        let go = palette_filtered("go to pref");
        assert_eq!(go.first(), Some(&CmdId::Page(layout::PAGE_PREFERENCES)));
    }

    #[test]
    fn scores_are_ranked() {
        let p = fuzzy_score("go", "Go to Widgets").unwrap();
        let s = fuzzy_score("go", "Animations: On").unwrap_or(i32::MIN);
        assert!(p > s, "prefix outranks later substring");
    }
}
