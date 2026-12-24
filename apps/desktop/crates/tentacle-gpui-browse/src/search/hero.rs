//! LE PREMIER RÉSULTAT en grand, dans son panneau : l'affiche, le titre étroit, les faits, la raison, le
//! résumé, « Lire » au dégradé de son film et « Détails » ; une série à compléter offre aussi ses saisons.
//! Une personne : son portrait, et sa filmographie. Tout le panneau s'ouvre au clic.
use gpui::{AnyElement, div, prelude::*, px};
use tentacle_client::{CardModel, OmniboxLine};
use tentacle_gpui_kit::components::{Button, ButtonVariant, panel, title};
use tentacle_gpui_kit::theme::{self, TitleSize, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, arrival, bench, i18n, route};

use super::load::SearchFound;
use super::palette::rows::said;
use super::top::{POSTER, picture};
use crate::departure::Departure;
use crate::titles::seasons::SeasonTarget;

fn meta_of(line: &OmniboxLine) -> String {
    let mut meta: Vec<String> = line.meta.iter().map(said).filter(|part| !part.is_empty()).collect();
    meta.extend(line.meta_tail.as_ref().map(said));
    meta.join(" · ")
}

/// « 1959 · 2 h 16 · Thriller » : ce que la carte sait, sinon la ligne du moteur.
fn facts_of(line: &OmniboxLine, card: Option<&CardModel>) -> String {
    let Some(card) = card else { return meta_of(line) };
    let item = &card.item;
    let genre = item.genres.as_ref().and_then(|genres| genres.first().cloned());
    let parts: Vec<String> = [
        item.production_year.map(|year| year.to_string()),
        card.runtime_label.clone(),
        genre,
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        meta_of(line)
    } else {
        parts.join(" · ")
    }
}

/// Le premier résultat : un titre, ou une personne.
pub(super) fn hero(
    found: &SearchFound,
    line: &OmniboxLine,
    gap: Option<(usize, SeasonTarget)>,
    width: f32,
) -> AnyElement {
    let p = theme::palette();
    let person = found.top_is_person;
    let card = found.top_card.clone();
    let path = line.path.clone().unwrap_or_else(|| "/search".to_owned());
    let place = card
        .as_ref()
        .map(|card| Departure::new(&card.item.id, line.image_url.clone()));
    let open = {
        let (path, place) = (path.clone(), place.clone());
        std::rc::Rc::new(move |cx: &mut gpui::App| {
            if let Some(place) = &place {
                place.leave(cx);
            }
            route::navigate(path.as_str(), cx)
        })
    };
    let overview = card
        .as_ref()
        .and_then(|card| card.item.overview.clone())
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    let words = (width - POSTER.0 - 26.0 - 40.0).max(160.0);
    let play = line.play_id.clone().map(|id| {
        let label = if line.progress.is_some() && !line.played {
            "search:resume"
        } else {
            "search:play"
        };
        let card = card.clone();
        Button::new("search.top.play", i18n::tr(label))
            .variant(ButtonVariant::Play)
            .icon(Icon::PlayFill)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                // Le lecteur montre aussitôt le titre et le décor de la carte (`kit::arrival`).
                if let Some(card) = card.clone() {
                    arrival::hand_over(cx, &id, card);
                }
                route::navigate(format!("/watch/{id}").as_str(), cx)
            })
    });
    let (label, variant) = match (person, play.is_some()) {
        (true, _) => ("search:filmography", ButtonVariant::Solid),
        // Une série, une collection : sa fiche est le geste principal.
        (false, false) => ("search:details", ButtonVariant::Solid),
        (false, true) => ("search:details", ButtonVariant::Soft),
    };
    let details = {
        let open = open.clone();
        Button::new("search.top.details", i18n::tr(label))
            .variant(variant)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                open(cx)
            })
    };
    // Une série de la bibliothèque à qui il manque des saisons : sa feuille, d'ici.
    let request = gap.map(|(count, target)| {
        let label = i18n::tr_with("requests:missingSeasons", &[("count", count.to_string())]);
        Button::new("search.top.request", label)
            .variant(ButtonVariant::Soft)
            .icon(Icon::PlusBold)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                crate::titles::seasons::open(target.clone(), cx)
            })
    });
    let art = if person {
        picture(
            line.title.clone(),
            line.image_url.clone(),
            line.initials.clone(),
            (170.0, 170.0),
            85.0,
        )
    } else {
        picture(line.title.clone(), line.image_url.clone(), None, POSTER, 11.0)
    };
    let art = art.relative().children(place.as_ref().map(Departure::probe));
    panel()
        .id("search.top")
        .relative()
        .children(bench::probe("search-top"))
        .flex()
        .items_center()
        .gap(px(26.0))
        .p(px(20.0))
        .cursor_pointer()
        .hover(move |style| style.bg(p.surface_2))
        .on_click(move |_, _, cx| open(cx))
        .child(art)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    title(line.title.clone(), TitleSize::D2)
                        .max_width(px(words))
                        .lines(2)
                        .color(p.text_primary),
                )
                .child(
                    div()
                        .mt(px(9.0))
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .font_weight(WEIGHT_MEDIUM)
                        .text_color(p.text_secondary)
                        .child(facts_of(line, card.as_ref())),
                )
                .children(line.reason.as_ref().map(|reason| {
                    div()
                        .mt(px(4.0))
                        .text_size(px(14.5))
                        .line_height(px(22.0))
                        .font_weight(WEIGHT_650)
                        .text_color(p.accent)
                        .child(said(reason))
                }))
                .children(overview.map(|overview| {
                    div()
                        .mt(px(9.0))
                        .max_w(px(480.0))
                        .text_size(px(15.0))
                        .line_height(px(22.5))
                        .text_color(p.text_secondary)
                        .line_clamp(3)
                        .text_ellipsis()
                        .child(overview)
                }))
                .child(
                    div()
                        .mt(px(18.0))
                        .flex()
                        .flex_wrap()
                        .gap(px(10.0))
                        .children(play)
                        .child(details)
                        .children(request),
                ),
        )
        .into_any_element()
}
