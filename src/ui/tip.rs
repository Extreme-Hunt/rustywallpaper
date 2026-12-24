//! Small text tooltips (GPUI's native `.tooltip()` with our own pill
//! instead of the kit's, which pins no tooltip in this build).

use gpui_kit::*;

use crate::palette::Palette;

/// The tooltip pill view: theme-aware via the palette captured at build
/// (tooltips are short-lived; the palette at hover time is right enough).
pub struct TipView {
    text: String,
    p: Palette,
}

impl Render for TipView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(320.))
            .px_2()
            .py_1()
            .rounded(px(6.))
            .border_1()
            .border_color(self.p.border)
            .bg(self.p.card_bg)
            .shadow_md()
            .text_xs()
            .text_color(self.p.text)
            .child(self.text.clone())
    }
}

/// Attaches a text tooltip. `text` is full (untruncated) — used for the
/// names the UI middle-truncates and for icon-only controls.
pub fn tip(p: &Palette, text: impl Into<String>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: String = text.into();
    let text = crate::i18n::t(&text).to_string();
    let p = p.clone();
    move |window, cx| {
        let view = TipView { text: text.clone(), p: p.clone() };
        cx.new(|_| view).into()
    }
}
