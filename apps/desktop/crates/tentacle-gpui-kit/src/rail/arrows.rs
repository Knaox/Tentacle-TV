//! Les FLÈCHES d'une piste horizontale qui n'est pas un `Rail` (L-12, vague 4L) : la distribution, la saga, les
//! extraits d'une fiche, les rangées d'une page d'extension. Les mêmes que celles des rangées de l'accueil
//! (`row_arrow`, `scroll_step`, le glissement doux de `Glide`) : elles ne paraissent qu'au SURVOL, et seulement du
//! côté où la piste continue. Le défilement au doigt (deux doigts de côté, Maj + molette) reste celui de la piste
//! (`wheel.rs`) ; les flèches en sont le pendant VISIBLE — un geste qu'on n'a pas besoin de connaître.
use gpui::{App, ClickEvent, Div, ElementId, ScrollHandle, SharedString, Stateful, Window, div, point, prelude::*, px};

use super::arrow::{self, ArrowLook, row_arrow};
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
    with_arrows_over(id, scroll, arrow::CAPTION, track, window, cx)
}

/// La même, quand il reste `foot` points sous les images de la piste ; 0 : des vignettes nues.
pub fn with_arrows_over(
    id: impl Into<SharedString>,
    scroll: &ScrollHandle,
    foot: f32,
    track: Stateful<Div>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    // Ses flèches changent : sa vue se redessine, pas la fenêtre entière (13 à 15 ms, à chaque rangée qu'on traverse).
    let view = window.current_view();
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
    // La souris sur une flèche n'est plus « dans » la piste pour GPUI (la flèche la couvre) : les flèches restent, et
    // leur fondu ne repart pas de rien quand elle en redescend.
    let held = arrow::hot_at(window.mouse_position(), scroll.bounds(), foot);
    let (fade, track_hover) = crate::motion::hover_held(
        ElementId::Name(SharedString::from(format!("{id}.arrows"))),
        held.is_some(),
        (crate::cards::hover::REVEAL_IN, crate::cards::hover::REVEAL_IN),
        theme::ease_out(),
        window,
        cx,
    );
    let offset = -f32::from(scroll.offset().x);
    let range = f32::from(scroll.max_offset().x);
    let (more_left, more_right) = scroll_edges(offset, range);
    let draw = |side: ScrollSide, more: bool, window: &mut Window, cx: &mut App| {
        (fade > 0.001 && arrow::holds(side, more, held)).then(|| {
            let (scroll, glide) = (scroll.clone(), glide.clone());
            let redraw = move |_: &mut Window, cx: &mut App| cx.notify(view);
            let click = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                let at = -f32::from(scroll.offset().x);
                let range = f32::from(scroll.max_offset().x);
                // Un clic pendant qu'elle glisse encore part de là où elle va.
                let going = glide.read(cx).map_or(at, |running| running.to);
                let width = f32::from(scroll.bounds().size.width);
                let to = scroll_step(going, range, width, 0.0, side);
                glide.update(cx, |glide, cx| {
                    *glide = Some(Glide {
                        from: at,
                        to,
                        started: std::time::Instant::now(),
                    });
                    cx.notify();
                });
            };
            row_arrow(
                SharedString::from(format!("{id}.{side:?}")),
                side,
                ArrowLook { fade, more, foot },
                click,
                redraw,
                window,
                cx,
            )
        })
    };
    let left = draw(ScrollSide::Left, more_left, window, cx);
    let right = draw(ScrollSide::Right, more_right, window, cx);
    div()
        .id(id.clone())
        .relative()
        .w_full()
        .on_hover(move |hovered, window, cx| track_hover(hovered, window, cx))
        .child(track)
        .child(arrow::recheck(scroll.clone(), foot, held, move |_, cx| cx.notify(view)))
        .children(left)
        .children(right)
}
