//! L'AFFICHE PLEINE de fin (`NextEpisodeFullscreen.tsx`) : l'épisode est fini, le suivant occupe
//! tout le lecteur — son image en fond, assombrie par deux dégradés NOIRS empilés (un latéral qui
//! ancre le panneau à gauche, un vertical qui assoit le bas), la croix qui SORT du lecteur (« Retour
//! à la fiche »), et en bas à gauche : la vignette 16:9, « À SUIVRE », l'étiquette de l'épisode, son
//! titre, son résumé (3 lignes), la pilule ivoire avec son décompte et « Retour à la fiche ».
//! Sans bannière de série au moteur : la vignette de l'épisode fait le fond, comme la référence
//! sans `seriesBackdropUrl`.

use gpui::{
    Animation, AnimationExt, Background, Div, InteractiveElement, IntoElement, ParentElement, Rgba, SharedString,
    Stateful, StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, px, relative, size,
};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, components, icon, motion, t};

use super::tokens::tabular_nums;

const IVORY: u32 = 0xF4F2EE;
const INK: u32 = 0x131315;
/// `max-w-[280px] sm:w-72` : la vignette, 288 points.
const THUMB_WIDTH: f32 = 288.0;

/// Ce que l'affiche montre de l'épisode suivant.
pub struct FinalCard {
    /// L'étiquette (« S01E02 ») et le titre, coupés au « — » comme la référence.
    pub label: Option<SharedString>,
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub image: Option<String>,
    pub play_label: SharedString,
    /// La fraction écoulée du décompte (la jauge de la pilule), `None` sans décompte.
    pub elapsed: Option<f32>,
    /// La note de l'épisode qu'on vient de voir ; `None` : pas d'étoiles (identité incomplète, hors ligne).
    pub rating: Option<RatingRow>,
}

/// `EndCardRatingRow` : geste SECONDAIRE, sous les actions — le libellé discret (« Notez l'épisode que
/// vous venez de voir — S01E02 »), les étoiles du kit (déjà câblées) et la note posée (« 7/10 »).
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

fn gradient(angle: f32, from: Rgba, to: Rgba) -> Background {
    linear_gradient(angle, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0))
}

/// Un dégradé à trois arrêts (0 %, 45 %, 100 %) en deux bandes, dans le sens `row` (latéral) ou
/// en colonne (vertical, du BAS vers le haut comme `linear-gradient(0deg, …)`).
fn three_stops(row: bool, start: f32, middle: f32, end: f32) -> Div {
    let (a, b, c) = (
        hex_alpha(0x000000, start),
        hex_alpha(0x000000, middle),
        hex_alpha(0x000000, end),
    );
    let (first, second) = if row {
        (gradient(90.0, a, b), gradient(90.0, b, c))
    } else {
        // De haut en bas : la fin (haut) vers le milieu, puis le milieu vers le début (bas).
        (gradient(180.0, c, b), gradient(180.0, b, a))
    };
    let (first_share, second_share) = if row { (0.45, 0.55) } else { (0.55, 0.45) };
    let band = |share: f32, bg: Background| {
        let band = div().bg(bg);
        if row {
            band.h_full().w(relative(share))
        } else {
            band.w_full().h(relative(share))
        }
    };
    let layer = div().absolute().inset_0().flex();
    let layer = if row { layer.flex_row() } else { layer.flex_col() };
    layer.child(band(first_share, first)).child(band(second_share, second))
}

fn shadowed_text(size_px: f32, line: f32, weight: gpui::FontWeight, color: Rgba) -> Div {
    div()
        .text_size(px(size_px))
        .line_height(px(line))
        .font_weight(weight)
        .text_color(color)
}

/// `cross` et `back` portent le même geste (sortir vers la fiche) ; `window` : la taille du fond.
pub fn final_card(
    card: FinalCard,
    play: Stateful<Div>,
    cross: Stateful<Div>,
    back: Stateful<Div>,
    window: gpui::Size<gpui::Pixels>,
) -> impl IntoElement {
    let mut root =
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .occlude()
            .bg(gradient(135.0, hex(0x242428), hex(0x0B0B0C)));
    if card.image.is_some() {
        root = root.child(
            div().absolute().inset_0().child(
                ImageBox::new("player-final-backdrop", card.image.clone())
                    .display_size(window)
                    .placeholder(Placeholder::None)
                    .eager(),
            ),
        );
    }
    let root = root
        .child(three_stops(true, 0.88, 0.52, 0.26))
        .child(three_stops(false, 0.85, 0.20, 0.45));
    let dismiss_cross = cross
        .absolute()
        .right(px(20.0))
        .top(px(20.0))
        .size(px(44.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0x000000, 0.65))
        .cursor_pointer()
        .child(icon(Icon::X, px(16.0), hex_alpha(0xFFFFFF, 0.85)))
        .children(bench::probe("player.final-cross"))
        .tooltip(components::tip(t!("player:backToDetails")));
    let thumb_size = size(px(THUMB_WIDTH), px(THUMB_WIDTH * 9.0 / 16.0));
    let mut thumb = div()
        .flex_none()
        .w(thumb_size.width)
        .h(thumb_size.height)
        .rounded(theme::RADIUS_LG)
        .bg(hex(0x1B1B1E))
        .shadow(theme::box_shadow(&[theme::ShadowLayer {
            x: 0.0,
            y: 12.0,
            blur: 32.0,
            spread: 0.0,
            color: hex_alpha(0x000000, 0.55),
            inset: false,
        }]));
    if card.image.is_some() {
        thumb = thumb.child(
            ImageBox::new("player-final-thumb", card.image)
                .display_size(thumb_size)
                .placeholder(Placeholder::None)
                .rounded(theme::RADIUS_LG)
                .eager(),
        );
    }
    let mut info = div().min_w_0().max_w(px(672.0)).flex_1().child(
        shadowed_text(11.0, 16.0, WEIGHT_BOLD, hex_alpha(0xFFFFFF, 0.6))
            .child(SharedString::from(t!("player:upNext").to_uppercase())),
    );
    if let Some(label) = card.label {
        info = info.child(
            shadowed_text(12.0, 16.0, WEIGHT_BOLD, hex_alpha(0xFFFFFF, 0.6))
                .mt(px(8.0))
                .child(SharedString::from(label.to_uppercase())),
        );
    }
    info = info.child(
        shadowed_text(36.0, 40.0, WEIGHT_BOLD, hex(0xFFFFFF))
            .mt(px(4.0))
            .font_family(theme::FONT_DISPLAY)
            .child(card.title),
    );
    if let Some(description) = card.description {
        info = info.child(
            shadowed_text(15.0, 24.0, gpui::FontWeight::NORMAL, hex_alpha(0xFFFFFF, 0.7))
                .mt(px(12.0))
                .line_clamp(3)
                .child(description),
        );
    }
    let play = play
        .relative()
        .min_h(px(44.0))
        .px(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(hex(IVORY))
        .cursor_pointer()
        .children(card.elapsed.map(|elapsed| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w(relative(elapsed.clamp(0.0, 1.0)))
                .rounded_l(theme::RADIUS_PILL)
                .bg(hex_alpha(0x000000, 0.1))
        }))
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_BOLD)
                .font_features(tabular_nums())
                .text_color(hex(INK))
                .child(icon(Icon::PlayFill, px(16.0), hex(INK)))
                .child(card.play_label),
        )
        .children(bench::probe("player.final-play"));
    let back = back
        .min_h(px(44.0))
        .px(px(24.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0x18181B, 0.74))
        .hover(|style| style.bg(hex(0x18181B)))
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(hex(0xFFFFFF))
        .child(SharedString::from(t!("player:backToDetails")))
        .children(bench::probe("player.final-back"));
    info = info.child(
        div()
            .mt(px(24.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .child(play)
            .child(back),
    );
    if let Some(rating) = card.rating {
        let value = rating.value.map(|value| {
            shadowed_text(14.0, 20.0, WEIGHT_SEMIBOLD, hex_alpha(0xFFFFFF, 0.8))
                .font_features(tabular_nums())
                .child(value)
        });
        info = info.child(
            div()
                .mt(px(20.0))
                .child(
                    shadowed_text(11.0, 16.0, WEIGHT_BOLD, hex_alpha(0xFFFFFF, 0.6))
                        .child(SharedString::from(rating.label.to_uppercase())),
                )
                .child(
                    div()
                        .mt(px(8.0))
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(rating.stars)
                        .children(value),
                ),
        );
    }
    // `duration.slow` en fondu ; le panneau monte de 16 points (`initial y: 16`), ease-out.
    let panel = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .p(px(64.0))
        .flex()
        .items_end()
        .gap(px(24.0))
        .child(thumb)
        .child(info)
        .with_animation(
            "player-final-panel",
            Animation::new(theme::DURATION_SLOW).with_easing(theme::ease_out()),
            |panel, t| panel.opacity(t).bottom(px(-16.0 * (1.0 - t))),
        );
    motion::fade_in(
        "player-final",
        root.child(dismiss_cross).child(panel),
        theme::DURATION_SLOW,
    )
}
