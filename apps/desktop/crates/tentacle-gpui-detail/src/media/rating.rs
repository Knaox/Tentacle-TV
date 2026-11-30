//! VOTRE NOTE — `DetailRating.tsx` (`tone="media"`), `StarRating.tsx` : cinq étoiles, dix niveaux
//! (demi-étoiles), une note de 1 à 10. Le survol prévisualise, le clic valide, la même valeur
//! recliquée retire. Chaque étoile porte DEUX zones (moitié gauche, moitié droite).
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::theme::{self, TextScaleExt, ThemeMode};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::MediaPage;
use super::actions::capsule;
use super::facts::ON_MEDIA_ACCENT;
use super::state;
use super::title::secondary;

/// `SIZE_CLASS.md` : `h-6 w-6`.
const STAR: f32 = 24.0;

/// Une moitié de l'étoile PLEINE : l'étoile entière, vue par une fenêtre d'une demi-largeur.
fn filled_half(right: bool) -> Div {
    let glyph = icon(Icon::StarFill, px(STAR), ON_MEDIA_ACCENT)
        .absolute()
        .top_0()
        .left(px(if right { -STAR / 2.0 } else { 0.0 }));
    div()
        .absolute()
        .top_0()
        .left(px(if right { STAR / 2.0 } else { 0.0 }))
        .w(px(STAR / 2.0))
        .h(px(STAR))
        .overflow_hidden()
        .child(glyph)
}

fn star(index: u8, displayed: u8, cx: &mut Context<MediaPage>) -> Div {
    // Le remplissage de CETTE étoile : 0, une moitié ou deux, selon la note affichée.
    let halves = displayed.saturating_sub((index - 1) * 2).min(2);
    let zone = |score: u8, right: bool, cx: &mut Context<MediaPage>| {
        let id = SharedString::from(format!("detail.rate.{score}"));
        div()
            .id(id.clone())
            .children(bench::probe(id))
            .absolute()
            .top_0()
            .left(px(if right { STAR / 2.0 } else { 0.0 }))
            .w(px(STAR / 2.0))
            .h(px(STAR))
            .cursor_pointer()
            .tooltip(tip(t!("reco:rateAria", score = score)))
            .on_hover(cx.listener(move |page, hovered: &bool, _, cx| {
                // La zone quittée n'efface la prévisualisation que si c'est encore la sienne.
                if *hovered {
                    page.hover_score(Some(score), cx);
                } else if page.actions.hover_score == Some(score) {
                    page.hover_score(None, cx);
                }
            }))
            .on_click(cx.listener(move |page, _, _, cx| page.rate(score, cx)))
    };
    div()
        .relative()
        .flex_none()
        .size(px(STAR))
        .child(icon(Icon::Star, px(STAR), secondary()).absolute().top_0().left_0())
        .when(halves >= 1, |d| d.child(filled_half(false)))
        .when(halves == 2, |d| d.child(filled_half(true)))
        .child(zone(index * 2 - 1, false, cx))
        .child(zone(index * 2, true, cx))
}

/// La capsule « Votre note » ; rien quand le titre n'est pas notable ou que la fonction manque.
pub fn rating(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    if state::offline(cx) || !state::capability(cx, "library.personalRating") {
        return None;
    }
    page.identity(view)?;
    let p = theme::palette_of(ThemeMode::Dark);
    let score = page
        .actions
        .score
        .get()
        .copied()
        .flatten()
        .map(|score| score.round().clamp(0.0, 10.0) as u8);
    let displayed = page.actions.hover_score.or(score).unwrap_or(0);
    let stars = div()
        .flex()
        .items_center()
        .children((1..=5u8).map(|index| star(index, displayed, cx)));
    Some(
        capsule()
            .gap(px(12.0))
            .px(px(20.0))
            .child(
                div()
                    .text_scale(theme::TEXT_SM)
                    .text_color(secondary())
                    .child(i18n::tr("reco:yourRating")),
            )
            .child(stars)
            .children(score.map(|score| {
                div()
                    .text_scale(theme::TEXT_SM)
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.on_media_primary)
                    .child(t!("reco:ratingValue", score = score))
            })),
    )
}
