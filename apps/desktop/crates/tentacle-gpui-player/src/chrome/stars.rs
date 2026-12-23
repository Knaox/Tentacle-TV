//! Les ÉTOILES de la note, sur l'affiche de fin : celles des cartes (`kit::cards::stars` — cinq étoiles, dix
//! demi-crans, la note posée se retire en la recliquant), à la couleur du FILM : le mauve des cartes n'a
//! pas sa place sur une vidéo, ni l'infobulle de la page.

use gpui::{Div, SharedString, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::cards::stars::{HoverHalf, Pick, star_fraction};
use tentacle_gpui_kit::{Icon, i18n, icon};

use super::tip::tip;
use super::tokens::{fg_3, vivid};

/// Le côté d'une étoile.
const SIDE: f32 = 26.0;

/// Une moitié pleine : sa boîte coupe l'étoile à la moitié.
fn half(right: bool) -> Div {
    let star = icon(Icon::StarFill, px(SIDE), vivid()).absolute().top_0();
    let clip = div().absolute().top_0().bottom_0().w(px(SIDE / 2.0)).overflow_hidden();
    if right {
        clip.right_0().child(star.right_0())
    } else {
        clip.left_0().child(star.left_0())
    }
}

/// La zone d'un demi-cran : il se survole, il se clique.
fn zone(score: u8, placed: Option<u8>, on_hover: HoverHalf, pick: Pick) -> Stateful<Div> {
    let key = if placed == Some(score) {
        "reco:removeRatingAria"
    } else {
        "reco:rateAria"
    };
    div()
        .id(SharedString::from(format!("player-end-rating.star.{score}")))
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(SIDE / 2.0))
        .cursor_pointer()
        .tooltip(tip(i18n::tr_with(key, &[("score", score.to_string())])))
        .on_hover(on_hover)
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            pick(event, window, cx);
        })
}

/// Les cinq étoiles. `value` : la note posée (1..10) ; `hovered` : le cran survolé.
pub fn stars(
    value: Option<u8>,
    hovered: Option<u8>,
    on_hover: impl Fn(u8) -> HoverHalf,
    on_pick: impl Fn(u8) -> Pick,
) -> Div {
    let displayed = hovered.or(value).unwrap_or(0);
    let zone = |score: u8| zone(score, value, on_hover(score), on_pick(score));
    let stars = (1..=5u8).map(|index| {
        let fraction = star_fraction(displayed, index);
        div()
            .relative()
            .flex_none()
            .size(px(SIDE))
            .child(icon(Icon::Star, px(SIDE), fg_3()).absolute().top_0().left_0())
            .children((fraction >= 0.5).then(|| half(false)))
            .children((fraction >= 1.0).then(|| half(true)))
            .child(zone(index * 2 - 1).left_0())
            .child(zone(index * 2).right_0())
    });
    div().flex().flex_none().items_center().children(stars)
}
