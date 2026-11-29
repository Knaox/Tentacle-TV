//! La BARRE DE DÉFILEMENT de la page — celle du web (`index.css` : `::-webkit-scrollbar` de 8 de
//! large, piste `--surface-0`, pouce `--surface-4` en pilule, `--fill-strong` au survol). La
//! référence lui RÉSERVE ses 8 points : une page fait 1432 de large dans une fenêtre de 1440, et la
//! barre du haut s'arrête au même bord. La coquille pose donc cette gouttière pour TOUTES les pages
//! (sauf la scène du lecteur) ; une page ne s'en occupe pas.
use gpui::{App, Div, InteractiveElement, ParentElement, Styled, div, px};
use tentacle_gpui_kit::{page, theme};

/// Le pouce ne descend pas sous cette longueur (celle de Chromium).
const MIN_THUMB: f32 = 32.0;

/// La gouttière et son pouce, d'après le défilement de la page courante.
pub(crate) fn page_scrollbar(cx: &App) -> Div {
    let p = theme::palette();
    let handle = page::scroll(cx);
    let view = f32::from(handle.bounds().size.height);
    let max = f32::from(handle.max_offset().y);
    let track = div()
        .absolute()
        .top_0()
        .right_0()
        .bottom_0()
        .w(px(page::SCROLLBAR_WIDTH))
        .bg(p.surface_0);
    if max <= 0.5 || view <= 0.0 {
        return track;
    }
    let length = (view * view / (view + max)).max(MIN_THUMB).min(view);
    let top = (f32::from(page::scroll_top(cx)) / max).clamp(0.0, 1.0) * (view - length);
    track.child(
        div()
            .id("page-scroll-thumb")
            .absolute()
            .left_0()
            .right_0()
            .top(px(top))
            .h(px(length))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_4)
            .hover(move |style| style.bg(p.fill_strong)),
    )
}
