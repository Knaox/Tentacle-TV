//! La BARRE DE DÉFILEMENT de la page — celle du web (`index.css` : `::-webkit-scrollbar` de 8 de
//! large, piste `--surface-0`, pouce `--surface-4` en pilule, `--fill-strong` au survol). La
//! référence lui RÉSERVE ses 8 points : une page fait 1432 de large dans une fenêtre de 1440, et la
//! barre du haut s'arrête au même bord. La coquille pose donc cette gouttière pour TOUTES les pages
//! (sauf la scène du lecteur) ; une page ne s'en occupe pas.
//!
//! Une page qui défile dans SON cadre (`page::own_scroll` : la page d'extension, comme le cadre
//! `tentacle://plugin` de la référence) n'a pas de gouttière : son cadre a la barre du SYSTÈME, en
//! surimpression — un pouce sans piste, posé sur le bord droit du cadre, qui paraît quand on défile
//! et s'efface ensuite (`overlay`).
use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{App, Div, InteractiveElement, ParentElement, ScrollHandle, Styled, Window, div, px};
use tentacle_gpui_kit::{page, theme};

/// Le pouce ne descend pas sous cette longueur (celle de Chromium).
const MIN_THUMB: f32 = 32.0;
/// La barre en surimpression du système : un pouce de 7, à 2 du bord, visible encore un instant
/// après le dernier défilement, puis un fondu.
const OVERLAY_WIDTH: f32 = 7.0;
const OVERLAY_INSET: f32 = 2.0;
const OVERLAY_HOLD: Duration = Duration::from_millis(800);
const OVERLAY_FADE: Duration = Duration::from_millis(250);

thread_local! {
    /// Le défilement vu à la dernière image, et l'instant où il a bougé pour la dernière fois.
    static LAST: Cell<(f32, Option<Instant>)> = const { Cell::new((0.0, None)) };
}

/// La gouttière et son pouce, d'après le défilement de la page courante.
pub(crate) fn page_scrollbar(window: &mut Window, cx: &App) -> Div {
    if let Some(handle) = page::own_scroll(cx) {
        return overlay(&handle, window);
    }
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
    let (top, length) = thumb(view, max, f32::from(page::scroll_top(cx)));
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

/// La place et la longueur du pouce dans une piste de `view`, pour un défilement `top` sur `max`.
/// PUR, testé.
pub(crate) fn thumb(view: f32, max: f32, top: f32) -> (f32, f32) {
    let length = (view * view / (view + max)).max(MIN_THUMB).min(view);
    ((top / max).clamp(0.0, 1.0) * (view - length), length)
}

/// L'opacité du pouce en surimpression, `since` après le dernier défilement. PUR, testé.
pub(crate) fn overlay_opacity(since: Duration) -> f32 {
    if since <= OVERLAY_HOLD {
        return 1.0;
    }
    let fade = (since - OVERLAY_HOLD).as_secs_f32() / OVERLAY_FADE.as_secs_f32();
    (1.0 - fade).max(0.0)
}

/// Le pouce en surimpression sur le cadre d'une page qui défile en lui-même (sa poignée `handle`,
/// en coordonnées de la fenêtre — la scène commence sous le bandeau des feux).
fn overlay(handle: &ScrollHandle, window: &mut Window) -> Div {
    let layer = div().absolute().top_0().right_0().bottom_0().w(px(0.0));
    let bounds = handle.bounds();
    let (view, max) = (f32::from(bounds.size.height), f32::from(handle.max_offset().y));
    let top = -f32::from(handle.offset().y);
    let now = Instant::now();
    let (seen, moved) = LAST.get();
    let moved = if (seen - top).abs() > 0.25 { Some(now) } else { moved };
    LAST.set((top, moved));
    let Some(moved) = moved.filter(|_| max > 0.5 && view > 0.0) else {
        return layer;
    };
    let opacity = overlay_opacity(now - moved);
    if opacity <= 0.0 {
        return layer;
    }
    // Tant qu'il est à l'écran, une image de plus : il s'efface seul, sans autre réveil.
    window.request_animation_frame();
    let (at, length) = thumb(view - 2.0 * OVERLAY_INSET, max, top);
    let frame_top = f32::from(bounds.origin.y) - f32::from(theme::BAND_HEIGHT);
    let p = theme::palette();
    layer.child(
        div()
            .absolute()
            .right(px(OVERLAY_INSET))
            .w(px(OVERLAY_WIDTH))
            .top(px(frame_top + OVERLAY_INSET + at))
            .h(px(length))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_strong)
            .opacity(opacity),
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{overlay_opacity, thumb};

    #[test]
    fn le_pouce_suit_le_defilement() {
        // Une page deux fois plus haute que sa fenêtre : un pouce de moitié, en haut puis en bas.
        assert_eq!(thumb(800.0, 800.0, 0.0), (0.0, 400.0));
        assert_eq!(thumb(800.0, 800.0, 800.0), (400.0, 400.0));
        // Une page immense : le pouce garde sa longueur minimale.
        assert_eq!(thumb(800.0, 1_000_000.0, 0.0).1, 32.0);
    }

    #[test]
    fn la_surimpression_tient_puis_s_efface() {
        assert_eq!(overlay_opacity(Duration::from_millis(0)), 1.0);
        assert_eq!(overlay_opacity(Duration::from_millis(800)), 1.0);
        assert!((overlay_opacity(Duration::from_millis(925)) - 0.5).abs() < 0.01);
        assert_eq!(overlay_opacity(Duration::from_millis(2000)), 0.0);
    }
}
