//! Les FLÈCHES d'une piste horizontale qui n'est pas un `Rail` (L-12, vague 4L) : la distribution, la saga, les
//! extraits d'une fiche, les rangées d'une page d'extension. Les mêmes que celles des rangées de l'accueil
//! (`row_arrow`, `scroll_step`, le glissement doux de `Glide`) : elles ne paraissent qu'au SURVOL, et seulement du
//! côté où la piste continue. Le défilement au doigt (deux doigts de côté, Maj + molette) reste celui de la piste
//! (`wheel.rs`) ; les flèches en sont le pendant VISIBLE — un geste qu'on n'a pas besoin de connaître.
use gpui::{App, ClickEvent, Div, ElementId, ScrollHandle, SharedString, Stateful, Window, div, point, prelude::*, px};

use super::parts::row_arrow;
use super::scroll::{Glide, ScrollSide, scroll_edges, scroll_step};
use crate::theme;

/// La piste `track` (déjà `.horizontal_track().track_scroll(scroll)`), dans un cadre qui porte ses flèches.
/// `id` : unique dans la fenêtre (l'état du survol et du glissement y est rangé).
pub fn with_arrows(
    id: impl Into<SharedString>,
    scroll: &ScrollHandle,
    track: Stateful<Div>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let glide = window.use_keyed_state(
        ElementId::Name(SharedString::from(format!("{id}.glide"))),
        cx,
        |_, _| None::<Glide>,
    );
    // Un glissement en cours : la position de cette image.
    if let Some(running) = *glide.read(cx) {
        let (position, done) = running.at();
        scroll.set_offset(point(px(-position), px(0.0)));
        if done {
            glide.update(cx, |glide, _| *glide = None);
        } else {
            window.request_animation_frame();
        }
    }
    let (fade, track_hover) = crate::motion::hover(
        ElementId::Name(SharedString::from(format!("{id}.arrows"))),
        (crate::cards::hover::REVEAL_IN, crate::cards::hover::REVEAL_IN),
        theme::ease_out(),
        window,
        cx,
    );
    let offset = -f32::from(scroll.offset().x);
    let range = f32::from(scroll.max_offset().x);
    let (more_left, more_right) = scroll_edges(offset, range);
    let arrow = |side: ScrollSide, shown: bool, window: &mut Window, cx: &mut App| {
        (shown && fade > 0.001).then(|| {
            let (scroll, glide) = (scroll.clone(), glide.clone());
            let click = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                let from = -f32::from(scroll.offset().x);
                let range = f32::from(scroll.max_offset().x);
                let width = f32::from(scroll.bounds().size.width);
                let to = scroll_step(from, range, width, 0.0, side);
                glide.update(cx, |glide, cx| {
                    *glide = Some(Glide {
                        from,
                        to,
                        started: std::time::Instant::now(),
                    });
                    cx.notify();
                });
            };
            row_arrow(
                SharedString::from(format!("{id}.{side:?}")),
                side,
                fade,
                click,
                window,
                cx,
            )
        })
    };
    let left = arrow(ScrollSide::Left, more_left, window, cx);
    let right = arrow(ScrollSide::Right, more_right, window, cx);
    div()
        .id(id.clone())
        .relative()
        .w_full()
        .on_hover(move |hovered, window, cx| track_hover(hovered, window, cx))
        .child(track)
        .children(left)
        .children(right)
}
