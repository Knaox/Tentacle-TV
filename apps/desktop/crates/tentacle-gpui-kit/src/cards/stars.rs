//! Les ÉTOILES de la note au survol — `rating/StarRating.tsx` (ton `onMedia`) : cinq étoiles, dix
//! demi-crans. Survoler un demi-cran montre la note qu'il poserait ; cliquer la pose, cliquer la
//! note déjà posée la retire. L'état (cran survolé) vit dans la carte ; ici le dessin seul.
use gpui::{App, ClickEvent, Div, Rgba, SharedString, Stateful, Window, div, prelude::*, px};

use super::frame::Scale;
use super::markers::STAR;
use crate::components::tip;
use crate::theme;
use crate::{Icon, i18n, icon};

pub type Pick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
pub type HoverHalf = Box<dyn Fn(&bool, &mut Window, &mut App)>;

/// La part remplie d'une étoile (0, ½ ou 1) pour une note affichée de 0 à 10.
pub fn star_fraction(displayed: u8, star: u8) -> f32 {
    let filled = i16::from(displayed) - (i16::from(star) - 1) * 2;
    f32::from(filled.clamp(0, 2)) / 2.0
}

/// Une moitié d'étoile pleine : la boîte coupe l'étoile à sa moitié (`clip-path: inset(…)`).
fn half(ink: Rgba, side: f32, right: bool) -> Div {
    let star = icon(Icon::StarFill, px(side), ink).absolute().top_0();
    let clip = div().absolute().top_0().bottom_0().w(px(side / 2.0)).overflow_hidden();
    if right {
        clip.right_0().child(star.right_0())
    } else {
        clip.left_0().child(star.left_0())
    }
}

/// Les cinq étoiles. `value` : la note posée (1..10) ; `hovered` : le cran survolé ; `star` : le
/// côté d'une étoile au repos (16 sur une carte) ; les fermetures fabriquent survol et clic d'un cran.
pub fn hover_stars(
    id: &str,
    s: Scale,
    star: f32,
    value: Option<u8>,
    hovered: Option<u8>,
    on_hover: impl Fn(u8) -> HoverHalf,
    on_pick: impl Fn(u8) -> Pick,
) -> Div {
    let inks = (STAR, theme::hex_alpha(0xFFFFFF, 0.8));
    stars_in(inks, id, star * s.0, (value, hovered), on_hover, on_pick)
}

/// Les mêmes, à ces encres (pleine, contour) : dans un volet, celles de son film.
pub fn stars_in(
    (ink, outline): (Rgba, Rgba),
    id: &str,
    side: f32,
    (value, hovered): (Option<u8>, Option<u8>),
    on_hover: impl Fn(u8) -> HoverHalf,
    on_pick: impl Fn(u8) -> Pick,
) -> Div {
    let displayed = hovered.or(value).unwrap_or(0);
    let stars = (1..=5u8).map(|index| {
        let fraction = star_fraction(displayed, index);
        let button = |score: u8, right: bool| -> Stateful<Div> {
            let key = if value == Some(score) {
                "reco:removeRatingAria"
            } else {
                "reco:rateAria"
            };
            let label = i18n::tr_with(key, &[("score", score.to_string())]);
            let pick = on_pick(score);
            let zone = div()
                .id(SharedString::from(format!("{id}.star.{score}")))
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(side / 2.0))
                .cursor_pointer()
                .tooltip(tip(label))
                .on_hover(on_hover(score))
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    pick(event, window, cx);
                });
            if right { zone.right_0() } else { zone.left_0() }
        };
        div()
            .relative()
            .flex_none()
            .size(px(side))
            .child(icon(Icon::Star, px(side), outline).absolute().top_0().left_0())
            .children((fraction >= 0.5).then(|| half(ink, side, false)))
            .children((fraction >= 1.0).then(|| half(ink, side, true)))
            .child(button(index * 2 - 1, false))
            .child(button(index * 2, true))
    });
    div().flex().flex_none().items_center().children(stars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_follow_the_score() {
        assert_eq!(star_fraction(0, 1), 0.0);
        assert_eq!(star_fraction(1, 1), 0.5);
        assert_eq!(star_fraction(2, 1), 1.0);
        assert_eq!(star_fraction(7, 4), 0.5);
        assert_eq!(star_fraction(7, 3), 1.0);
        assert_eq!(star_fraction(7, 5), 0.0);
        assert_eq!(star_fraction(10, 5), 1.0);
    }
}
