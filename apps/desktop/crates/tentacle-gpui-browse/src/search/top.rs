//! LE MEILLEUR RÉSULTAT en grand (`TopResultHero.tsx`) et les PUCES de genres et de studios
//! (`FacetChips`) de la page de recherche, sous « Tout ».
//!
//! Un titre : son décor (s'il en a un à lui) sous un voile d'encre plus épais à gauche, son
//! affiche (120 × 180), « Meilleur résultat », son nom en grand, sa méta, la raison, « Lire » (un
//! film) et « Détails ». Une personne : sa photo de 112, « Voir la filmographie ».
//! Écart : le voile de la référence a quatre arrêts (0,92 → 0,74 → 0,5 → 0,34), ici deux.
use crate::titles::seasons::SeasonTarget;
use gpui::{AnyElement, Div, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px, size};
use tentacle_client::{CardModel, OmniboxLine};
use tentacle_gpui_kit::components::{Button, ButtonVariant, eyebrow, panel};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, arrival, bench, i18n, route};

use super::palette::rows::said;

fn meta_of(line: &OmniboxLine) -> String {
    let mut meta: Vec<String> = line.meta.iter().map(said).filter(|part| !part.is_empty()).collect();
    if let Some(tail) = &line.meta_tail {
        meta.push(format!("— {}", said(tail)));
    }
    meta.join(" · ").replace(" · —", " —")
}

/// L'image d'un résultat (affiche ou photo ronde), à sa taille.
fn picture(id: &str, url: Option<String>, initials: Option<String>, width: f32, height: f32, radius: f32) -> Div {
    let p = theme::palette();
    let frame = div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(radius))
        .bg(p.surface_2);
    match (url, initials) {
        (None, Some(initials)) => frame
            .flex()
            .items_center()
            .justify_center()
            .text_scale(theme::HEADING_1)
            .text_color(p.text_secondary)
            .child(initials),
        (url, _) => frame.shadow(theme::elev_2()).child(
            ImageBox::new(SharedString::from(format!("search-top-{id}")), url)
                .display_size(size(px(width), px(height)))
                .rounded(px(radius)),
        ),
    }
}

/// Le titre qu'une adresse ouvre.
fn title_of(path: &str) -> Option<&str> {
    let id = path.strip_prefix("/media/")?;
    Some(id.split_once('?').map_or(id, |(id, _)| id))
}

/// Le meilleur résultat : un titre, ou une personne.
pub fn top_hero(
    line: &OmniboxLine,
    backdrop: Option<String>,
    person: bool,
    card: Option<CardModel>,
    gap: Option<(usize, SeasonTarget)>,
) -> AnyElement {
    let p = theme::palette();
    let path = line.path.clone().unwrap_or_else(|| "/search".to_owned());
    let source_path = path.clone();
    if person {
        let open = path.clone();
        return panel()
            .children(bench::probe("search-top"))
            .flex()
            .items_center()
            .gap(px(24.0))
            .p(px(24.0))
            .child(picture(
                &line.title,
                line.image_url.clone(),
                line.initials.clone(),
                112.0,
                112.0,
                56.0,
            ))
            .child(
                div()
                    .min_w_0()
                    .child(eyebrow(i18n::tr("search:topResult")))
                    .child(
                        div()
                            .mt(px(6.0))
                            .truncate()
                            .text_scale(theme::DISPLAY_3)
                            .text_color(p.text_primary)
                            .child(line.title.clone()),
                    )
                    .child(
                        div()
                            .mt(px(6.0))
                            .text_size(px(14.0))
                            .text_color(p.text_tertiary)
                            .child(meta_of(line)),
                    )
                    .child(
                        div().mt(px(16.0)).flex().child(
                            Button::new("search.top.filmography", i18n::tr("search:filmography"))
                                .variant(ButtonVariant::Solid)
                                .on_click(move |_, _, cx| route::navigate(open.as_str(), cx)),
                        ),
                    ),
            )
            .into_any_element();
    }
    let ink = theme::palette_of(theme::ThemeMode::Dark);
    let veil = div().absolute().inset_0().bg(linear_gradient(
        90.0,
        linear_color_stop(theme::hex_alpha(0x000000, 0.92), 0.0),
        linear_color_stop(theme::hex_alpha(0x000000, 0.34), 1.0),
    ));
    let decor = backdrop.map(|url| {
        div().absolute().inset_0().child(
            ImageBox::new("search-top-backdrop", Some(url))
                .placeholder(Placeholder::None)
                .rounded(px(24.0)),
        )
    });
    let play = line.play_id.clone().map(|id| {
        let label = if line.progress.is_some() && !line.played {
            "search:resume"
        } else {
            "search:play"
        };
        Button::new("search.top.play", i18n::tr(label))
            .variant(ButtonVariant::Play)
            .icon(Icon::PlayFill)
            .on_click(move |_, _, cx| {
                // Le lecteur montre aussitôt le titre et le décor de la carte (`kit::arrival`).
                if let Some(card) = card.clone() {
                    arrival::hand_over(cx, &id, card);
                }
                route::navigate(format!("/watch/{id}").as_str(), cx)
            })
    });
    let details = Button::new("search.top.details", i18n::tr("search:details"))
        .variant(ButtonVariant::OnMedia)
        .icon(Icon::Info)
        .on_click(move |_, _, cx| route::navigate(path.as_str(), cx));
    // Une série de la bibliothèque à qui il manque des saisons : sa feuille, d'ici.
    let request = gap.map(|(count, target)| {
        let label = i18n::tr_with("requests:missingSeasons", &[("count", count.to_string())]);
        Button::new("search.top.request", label)
            .variant(ButtonVariant::OnMedia)
            .icon(Icon::PlusBold)
            .on_click(move |_, _, cx| crate::titles::seasons::open(target.clone(), cx))
    });
    div()
        .relative()
        .children(bench::probe("search-top"))
        .rounded(px(24.0))
        .bg(p.surface_1)
        .overflow_hidden()
        .children(decor)
        .child(veil.rounded(px(24.0)))
        .child(
            div()
                .relative()
                .flex()
                .items_end()
                .gap(px(24.0))
                .p(px(32.0))
                .child(
                    picture(&line.title, line.image_url.clone(), None, 120.0, 180.0, 12.0)
                        .relative()
                        // La fiche, ou le film, s'ouvre de cette affiche.
                        .children(title_of(&source_path).map(|id| arrival::source(id, px(12.0))))
                        .children((line.play_id.as_deref()).map(|id| arrival::source(id, px(12.0)))),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(eyebrow(i18n::tr("search:topResult")).text_color(ink.on_media_secondary))
                        .child(
                            div()
                                .mt(px(6.0))
                                .text_scale(theme::DISPLAY_2)
                                .text_color(ink.on_media_primary)
                                .child(line.title.clone()),
                        )
                        .child(
                            div()
                                .mt(px(8.0))
                                .text_size(px(14.0))
                                .text_color(ink.on_media_secondary)
                                .child(meta_of(line)),
                        )
                        .children(line.reason.as_ref().map(|reason| {
                            div()
                                .mt(px(4.0))
                                .text_size(px(14.0))
                                .font_weight(WEIGHT_MEDIUM)
                                .text_color(ink.on_media_primary)
                                .child(said(reason))
                        }))
                        .child(
                            div()
                                .mt(px(20.0))
                                .flex()
                                .flex_wrap()
                                .gap(px(10.0))
                                .children(play)
                                .child(details)
                                .children(request),
                        ),
                ),
        )
        .into_any_element()
}

/// `FacetChips` : une puce par genre et par studio (sa nature, son nom, son nombre).
pub fn facet_chips(facets: &[OmniboxLine]) -> Option<AnyElement> {
    if facets.is_empty() {
        return None;
    }
    let p = theme::palette();
    let chips = facets.iter().enumerate().map(|(index, facet)| {
        let path = facet.path.clone().unwrap_or_default();
        div()
            .id(("search.facet", index))
            .children(bench::probe(SharedString::from(format!("search.facet.{index}"))))
            // `btn btn-soft` : 40 de haut, 18 de côté, 14 demi-gras à l'encre primaire ; le type en 10
            // tertiaire espacé de 0,06 em, le nombre en 500 tertiaire.
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.0))
            .h(px(40.0))
            .px(px(18.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_soft)
            .hover(move |style| style.bg(p.fill_strong))
            .cursor_pointer()
            .text_size(px(14.0))
            .line_height(px(14.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(p.text_primary)
            .on_click(move |_, _, cx| route::navigate(path.as_str(), cx))
            .children(facet.meta.first().map(|kind| {
                div()
                    .text_size(px(10.0))
                    .line_height(px(10.0))
                    .text_color(p.text_tertiary)
                    .child(tentacle_gpui_kit::components::spaced(said(kind).to_uppercase(), 0.06))
            }))
            .child(div().child(facet.title.clone()))
            .children(facet.count.map(|count| {
                div()
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_tertiary)
                    .child((count as i64).to_string())
            }))
    });
    Some(
        div()
            .mt(px(24.0))
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .children(chips)
            .into_any_element(),
    )
}
