//! Studio pages: one file per page, each an `impl Studio` method the shell
//! render dispatches to. Extracted verbatim from studio.rs (foundation split).

use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::engine;
use crate::fit::Fit;
use crate::layout;
use crate::palette::Palette;
use crate::social_links;
use crate::state::{load_settings, save_playlists, save_settings, this_secs, PlaylistDoc, Settings};
use crate::{glyph, playlist_save_form, selection_pill, Studio};


impl Studio {
/// The Playlists page body (LiteWallpaper slots 148–164): playlist list + items,
/// interval/shuffle/loop form, add-from-library, and engine rotation controls.
/// Edits write `playlists.json` directly (the file the engine rotates from); Play
/// sends the engine's `playlist` verb.
pub(crate) fn render_playlists(
    &self,
    sc: &layout::Scene,
    ctl: &dyn Fn(i32) -> layout::Rect,
    at: &dyn Fn(layout::Rect) -> gpui::Div,
    cap: &dyn Fn(f32, f32, &str) -> AnyElement,
    head: &dyn Fn(f32, f32, &str) -> AnyElement,
    cx: &mut Context<Self>,
) -> Vec<AnyElement> {
    let p = self.p;
    let fg = p.text;
    let muted = p.text_secondary;
    let faint = p.text_tertiary;
    let border = p.divider;
    let hover = p.hover;
    let sel = p.selection;
    let accent = p.accent;
    let mut kids: Vec<AnyElement> = Vec::new();

    // card backgrounds (center + right panes)
    kids.push(
        at(layout::Rect::new(sc.center.x, sc.center.y, sc.center.w, sc.center.h))
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .bg(p.content_bg)
            .into_any_element(),
    );
    kids.push(
        at(layout::Rect::new(sc.right.x, sc.right.y, sc.right.w, sc.right.h))
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .bg(p.content_bg)
            .into_any_element(),
    );

    let x = sc.center.x + 18.0;
    kids.push(head(x, ctl(148).y - 36.0, "Playlists"));
    kids.push(cap(x, ctl(148).y - 16.0, "PLAYLIST SELECTION"));
    // playlist picker chips row (148/149): one chip per playlist, cycle-free
    let sel_pl = self.playlist_sel.and_then(|i| self.playlists.get(i).cloned());
    if self.playlists.is_empty() {
        kids.push(
            at(ctl(148))
                .flex()
                .items_center()
                .px_3()
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .text_sm()
                .text_color(muted)
                .child("No playlists yet — create one below")
                .into_any_element(),
        );
    } else {
        // 148 is the wide field: show the current playlist, click advances.
        let label = sel_pl
            .as_ref()
            .map(|pl| format!("{} ({} items)", pl.name, pl.items.len()))
            .unwrap_or_else(|| "Choose a playlist".into());
        kids.push(
            at(ctl(148))
                .id("pl-pick")
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .hover(|s| s.bg(sel))
                .text_sm()
                .child(label)
                .child(glyph('\u{E70D}', 10., muted))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if this.playlists.is_empty() {
                        return;
                    }
                    let next = this.playlist_sel.map(|i| (i + 1) % this.playlists.len());
                    this.playlist_sel = Some(next.unwrap_or(0));
                    this.playlist_sync_form();
                    cx.notify();
                }))
                .into_any_element(),
        );
    }
    // interval cycler (149)
    let iv_label = match self.playlist_secs {
        30 => "Every 30s".to_string(),
        60 => "Every minute".to_string(),
        300 => "Every 5 min".to_string(),
        900 => "Every 15 min".to_string(),
        _ => format!("Every {} min", self.playlist_secs / 60),
    };
    kids.push(
        at(ctl(149))
            .id("pl-interval")
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .rounded(px(6.))
            .border_1()
            .border_color(border)
            .bg(hover)
            .hover(|s| s.bg(sel))
            .text_sm()
            .child(iv_label)
            .child(glyph('\u{E70D}', 10., muted))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.playlist_secs = match this.playlist_secs {
                    30 => 60,
                    60 => 300,
                    300 => 900,
                    900 => 3600,
                    _ => 30,
                };
                cx.notify();
            }))
            .into_any_element(),
    );
    // shuffle (150) + loop (151) toggles
    for (id, label, on) in [
        (150, "Shuffle", self.playlist_shuffle),
        (151, "Loop", self.playlist_looped),
    ] {
        kids.push(
            at(ctl(id))
                .id(("pl-toggle", id as usize))
                .flex()
                .items_center()
                .justify_center()
                .gap_2()
                .px_3()
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(if on { accent } else { hover })
                .text_sm()
                .text_color(if on { p.accent_text } else { fg })
                .child(label)
                .child(if on {
                    glyph('\u{E73E}', 11., p.accent_text)
                } else {
                    glyph('\u{E73E}', 11., faint)
                })
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if id == 150 {
                        this.playlist_shuffle = !this.playlist_shuffle;
                    } else {
                        this.playlist_looped = !this.playlist_looped;
                    }
                    cx.notify();
                }))
                .into_any_element(),
        );
    }
    // add the library-selected video to the current playlist (152)
    let addable = self.selected.and_then(|i| self.videos.get(i).cloned());
    kids.push(
        at(ctl(152))
            .id("pl-add")
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .px_3()
            .rounded(px(6.))
            .border_1()
            .border_color(border)
            .bg(hover)
            .hover(|s| s.bg(sel))
            .text_sm()
            .child(glyph('\u{E710}', 11., muted))
            .child("Add selected")
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let Some(path) = addable.clone() else { return };
                let Some(idx) = this.playlist_sel else {
                    this.note = Some("Create or pick a playlist first".into());
                    cx.notify();
                    return;
                };
                if let Some(pl) = this.playlists.get_mut(idx) {
                    if !pl.items.contains(&path) {
                        pl.items.push(path);
                        pl.seconds = this.playlist_secs;
                        pl.shuffle = this.playlist_shuffle;
                        pl.looped = this.playlist_looped;
                        let lists = this.playlists.clone();
                        save_playlists(&lists);
                    }
                }
                cx.notify();
            }))
            .into_any_element(),
    );

    // items list (153)
    kids.push(cap(x, ctl(153).y - 14.0, "ITEMS"));
    let lr = ctl(153);
    let mut list = at(lr)
        .rounded(px(8.))
        .border_1()
        .border_color(border)
        .bg(hover)
        .p_2()
        .flex()
        .flex_col()
        .gap_1()
        .overflow_hidden();
    match &sel_pl {
        Some(pl) if !pl.items.is_empty() => {
            for (i, item) in pl.items.iter().enumerate() {
                let name = item
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| item.to_string_lossy().into_owned());
                list = list.child(
                    h_flex()
                        .id(("pl-item", i))
                        .relative()
                        .w_full()
                        .flex_none()
                        .h(px(28.))
                        .items_center()
                        .gap_2()
                        .px_2()
                        .rounded(px(6.))
                        .hover(|s| s.bg(sel))
                        .child(div().text_xs().text_color(faint).child(format!("{}", i + 1)))
                        .child(
                            div()
                                .flex_1()
                                .text_sm()
                                .truncate()
                                .child(name),
                        )
                        .child(
                            div()
                                .id(("pl-item-x", i))
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(22.))
                                .h(px(22.))
                                .text_color(muted)
                                .hover(|s| s.text_color(p.danger))
                                .child(glyph('\u{E711}', 10., muted))
                                .on_click(cx.listener(
                                    move |this, _: &ClickEvent, _, cx| {
                                        if let Some(idx) = this.playlist_sel {
                                            if let Some(pl) = this.playlists.get_mut(idx) {
                                                if i < pl.items.len() {
                                                    pl.items.remove(i);
                                                    let lists = this.playlists.clone();
                                                    save_playlists(&lists);
                                                }
                                            }
                                        }
                                        cx.notify();
                                    },
                                )),
                        ),
                );
            }
        }
        Some(_) => {
            list = list.child(
                div()
                    .p_3()
                    .text_sm()
                    .text_color(muted)
                    .child("Empty — add a wallpaper from the library (Wallpaper page, then Add selected)"),
            );
        }
        None => {
            list = list.child(
                div()
                    .p_3()
                    .text_sm()
                    .text_color(muted)
                    .child("Create a playlist below, then add wallpapers to it"),
            );
        }
    }
    kids.push(list.into_any_element());

    // bottom row: New (154) / Delete (155) / Clear (156) / Save (157)
    for (id, label) in [(154, "New"), (155, "Delete"), (156, "Clear"), (157, "Save")] {
        kids.push(
            at(ctl(id))
                .id(("pl-btn", id as usize))
                .flex()
                .items_center()
                .justify_center()
                .px_3()
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .hover(|s| s.bg(sel))
                .text_sm()
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    match id {
                        154 => {
                            let n = this.playlists.len() + 1;
                            this.playlists.push(PlaylistDoc {
                                id: format!("pl-{n}"),
                                name: format!("Playlist {n}"),
                                items: Vec::new(),
                                seconds: this.playlist_secs,
                                shuffle: this.playlist_shuffle,
                                looped: this.playlist_looped,
                            });
                            this.playlist_sel = Some(this.playlists.len() - 1);
                            let lists = this.playlists.clone();
                            save_playlists(&lists);
                        }
                        155 => {
                            if let Some(idx) = this.playlist_sel.take() {
                                if idx < this.playlists.len() {
                                    this.playlists.remove(idx);
                                }
                                this.playlist_sel = (!this.playlists.is_empty())
                                    .then_some(this.playlists.len().saturating_sub(1));
                                this.playlist_sync_form();
                                let lists = this.playlists.clone();
                                save_playlists(&lists);
                            }
                        }
                        156 => {
                            if let Some(idx) = this.playlist_sel {
                                if let Some(pl) = this.playlists.get_mut(idx) {
                                    pl.items.clear();
                                    let lists = this.playlists.clone();
                                    save_playlists(&lists);
                                }
                            }
                        }
                        _ => playlist_save_form(this),
                    }
                    cx.notify();
                }))
                .into_any_element(),
        );
    }

    // right pane: rotation controls (158..164) + live summary
    let rx = sc.right.x + 18.0;
    kids.push(head(rx, ctl(158).y - 36.0, "Rotation"));
    kids.push(cap(rx, ctl(158).y - 16.0, "ENGINE CONTROL"));
    // Play (162): send the playlist verb for the selected list. Only primary
    // (teal) when a playlist with items is actually selected.
    let can_play = sel_pl.as_ref().is_some_and(|pl| !pl.items.is_empty());
    kids.push(
        at(ctl(162))
            .child(
                Button::new("pl-play")
                    .label("Play playlist")
                    .when(can_play, |b| b.primary())
                    .w_full()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        playlist_save_form(this);
                        let Some(pl) =
                            this.playlist_sel.and_then(|i| this.playlists.get(i).cloned())
                        else {
                            this.note = Some("Pick a playlist first".into());
                            cx.notify();
                            return;
                        };
                        if pl.items.is_empty() {
                            this.note = Some("Playlist is empty".into());
                            cx.notify();
                            return;
                        }
                        let id = pl.id.clone();
                        cx.spawn(async move |this, cx| {
                            let (result, now) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = engine::call(&["--playlist", &id]);
                                    (r.map(|_| ()), engine::status())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.note = result.err();
                                this.playing = now;
                                cx.notify();
                            });
                        })
                        .detach();
                    })),
            )
            .into_any_element(),
    );
    // Previous (163) / Next (164)
    for (id, label, verb) in [(163, "Previous", "--previous"), (164, "Next", "--next")] {
        kids.push(
            at(ctl(id))
                .child(
                    Button::new(("pl-nav", id as usize))
                        .label(label)
                        .w_full()
                        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let (result, now) = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let r = engine::call(&[verb]);
                                        (r.map(|_| ()), engine::status())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    this.note = result.err();
                                    this.playing = now;
                                    cx.notify();
                                });
                            })
                            .detach();
                        })),
                )
                .into_any_element(),
        );
    }
    // summary card under the buttons
    let sum = match &sel_pl {
        Some(pl) => format!(
            "{} · {} items · every {}{}",
            pl.name,
            pl.items.len(),
            this_secs(self.playlist_secs),
            if self.playlist_shuffle { " · shuffle" } else { "" }
        ),
        None => "No playlist selected".to_string(),
    };
    let _ = (sel, accent);
    kids.push(
        at(layout::Rect::new(rx, ctl(158).y + 36.0, ctl(160).w, 120.0))
            .rounded(px(8.))
            .border_1()
            .border_color(border)
            .bg(hover)
            .p_3()
            .text_sm()
            .text_color(muted)
            .child(sum)
            .into_any_element(),
    );
    kids
}
}
