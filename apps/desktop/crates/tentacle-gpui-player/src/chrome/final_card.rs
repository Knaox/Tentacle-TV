//! L'AFFICHE PLEINE de fin : l'épisode est fini, le suivant occupe tout le lecteur — son image, « À
//! suivre », son titre en grand, son résumé (trois lignes), le geste blanc et son décompte, « Retour à
//! la fiche ». Dessous, discrète, la note de l'épisode qu'on vient de voir. La croix, en haut à droite,
//! sort du lecteur elle aussi.

use gpui::{
    Animation, AnimationExt, Div, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful, Styled,
    Window, div, px,
};
use tentacle_gpui_kit::components::TitleSize;
use tentacle_gpui_kit::playback::countdown_fill;
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{Icon, bench, icon, motion, t};

use super::buttons::pill;
use super::poster::{big_title, line, poster, words};
use super::tokens::{INLINE, fg, fg_2, fg_3, on_white, tabular_nums};

/// Ce que l'affiche montre de l'épisode suivant.
pub struct FinalCard {
    /// L'étiquette (« S01E02 ») et le titre, coupés au « — ».
    pub label: Option<SharedString>,
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub image: Option<String>,
    pub play_label: SharedString,
    /// La fraction écoulée du décompte (la jauge du geste), `None` sans décompte.
    pub elapsed: Option<f32>,
    /// La note de l'épisode qu'on vient de voir ; `None` : pas d'étoiles (identité incomplète, hors ligne).
    pub rating: Option<RatingRow>,
}

/// Geste SECONDAIRE, sous les actions — le libellé discret (« Notez l'épisode que vous venez de voir —
/// S01E02 »), les étoiles du kit (déjà câblées) et la note posée (« 7/10 »).
pub struct RatingRow {
    pub label: SharedString,
    pub stars: Div,
    pub value: Option<SharedString>,
}

impl FinalCard {
    /// « S01E02 — Titre » : l'étiquette avant le tiret, le titre après.
    pub fn split_title(full: &str) -> (Option<SharedString>, SharedString) {
        match full.split_once(" — ") {
            Some((label, title)) if !label.is_empty() => (Some(label.to_owned().into()), title.to_owned().into()),
            _ => (None, full.to_owned().into()),
        }
    }
}

fn rating_row(rating: RatingRow) -> Div {
    div()
        .mt(px(26.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(14.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .child(div().text_color(fg_3()).child(rating.label))
        .child(rating.stars)
        .children(rating.value.map(|value| {
            div()
                .font_weight(WEIGHT_650)
                .font_features(tabular_nums())
                .text_color(fg_2())
                .child(value)
        }))
}

/// `cross` et `back` portent le même geste (sortir vers la fiche), déjà câblés et habillés pour `cross`.
pub fn final_card(
    card: FinalCard,
    play: Stateful<Div>,
    cross: Stateful<Div>,
    back: Stateful<Div>,
    window: &Window,
) -> impl IntoElement {
    let eyebrow = [Some(SharedString::from(t!("player:upNext"))), card.label]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
    let action = div()
        .relative()
        .flex()
        .items_center()
        .gap(px(9.0))
        .font_features(tabular_nums())
        .child(icon(Icon::PlayFill, px(17.0), on_white()))
        .child(card.play_label);
    let play = pill(play.children(countdown_fill(card.elapsed)), action, true)
        .h(px(52.0))
        .px(px(26.0))
        .text_size(px(16.0))
        .children(bench::probe("player.final-play"));
    let back = pill(back, SharedString::from(t!("player:backToDetails")), false)
        .h(px(52.0))
        .px(px(24.0))
        .text_size(px(16.0))
        .children(bench::probe("player.final-back"));
    let words = words(INLINE + px(6.0))
        .child(line(eyebrow).font_weight(WEIGHT_650).text_color(fg()))
        .child(big_title(card.title, TitleSize::D1, window).mt(px(8.0)))
        .children(card.description.map(|description| {
            div()
                .mt(px(14.0))
                .max_w(px(640.0))
                .text_size(px(16.0))
                .line_height(px(24.0))
                .text_color(fg_2())
                .line_clamp(3)
                .child(description)
        }))
        .child(
            div()
                .mt(px(24.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(play)
                .child(back),
        )
        .children(card.rating.map(rating_row))
        .with_animation(
            "player-final-panel",
            Animation::new(theme::DURATION_SLOW).with_easing(theme::ease_out()),
            |panel, t| panel.opacity(t).bottom(INLINE + px(6.0 - 16.0 * (1.0 - t))),
        );
    let root = poster("player-final-backdrop", card.image, window.viewport_size(), 0.34)
        .occlude()
        .child(cross.children(bench::probe("player.final-cross")))
        .child(words);
    motion::fade_in("player-final", root, theme::DURATION_SLOW)
}
