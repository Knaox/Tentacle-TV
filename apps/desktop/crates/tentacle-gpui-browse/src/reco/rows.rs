//! Les RANGÉES de « Pour vous » — `RecoRow.tsx` : le titre de la rangée (la clé du moteur), puis
//! ses affiches sur une piste qui défile.
//!
//! Sous chaque carte, la correspondance et la raison (`RecoReasonText`). Un titre HORS bibliothèque
//! est la carte des titres absents (`absent.rs` : « À la demande », le survol des cartes de
//! l'extension) — le moteur ne les rend que si une extension de demande est active (D-45). Reste à
//! porter : les flèches de rangée.
use std::collections::HashMap;

use gpui::{AnyElement, App, Div, Entity, SharedString, Stateful, Window, div, prelude::*, px, size};
use tentacle_client::{RecoCard, RecoRowView};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::cards::frame::Scale;
use tentacle_gpui_kit::cards::markers::{RatingPlace, rating_badge};
use tentacle_gpui_kit::cards::sizes::ROW_GAP;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::rail::row_header;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{arrival, bench, i18n, route};

use super::absent::{Dismiss, absent_card};
use crate::titles::store;

/// Le titre d'une rangée : la clé du moteur (espace `reco`), avec son nom ou son titre.
pub(crate) fn row_title(row: &RecoRowView) -> String {
    // Une rangée à THÈME se titre par son `why` (`recoRowTitleText`).
    if let Some(heading) = &row.heading {
        return super::reason::phrase_words(heading);
    }
    let key = format!("reco:{}", row.title.key);
    match (row.title.param_name, &row.title.param_value) {
        (Some(name), Some(value)) => super::reason::in_locale(i18n::tr_with(&key, &[(name, value.clone())])),
        _ => i18n::tr(&key),
    }
}

/// Une affiche de recommandation : l'image, la note, le titre, l'année ; dans la bibliothèque,
/// le clic ouvre sa fiche.
pub(crate) fn reco_card(row: &str, card: &RecoCard, width: f32) -> Stateful<Div> {
    let p = theme::palette();
    let name = SharedString::from(format!("reco.{row}.{}", card.key));
    let height = width * 1.5;
    let markers = tentacle_client::CardMarkers {
        community_rating: card.vote_average,
        user_score: None,
        statuses: Vec::new(),
        device: None,
    };
    let caption_ink = match theme::mode() {
        theme::ThemeMode::Dark => p.text_tertiary,
        theme::ThemeMode::Light => p.text_secondary,
    };
    let tile = div()
        .id(name.clone())
        .relative()
        .children(bench::probe(name.clone()))
        .w(px(width))
        .flex_none()
        .child(
            div()
                .relative()
                .w(px(width))
                .h(px(height))
                .rounded(theme::RADIUS_LG)
                .shadow(theme::elev_1())
                .child(
                    ImageBox::new(
                        SharedString::from(format!("reco-image-{row}-{}", card.key)),
                        card.poster_url.clone(),
                    )
                    .display_size(size(px(width), px(height)))
                    .rounded(theme::RADIUS_LG),
                )
                .children(rating_badge(
                    format!("reco-rating-{row}-{}", card.key),
                    Scale(1.0),
                    &markers,
                    RatingPlace::BottomLeft,
                    1.0,
                ))
                .children((card.jellyfin_item_id.as_ref()).map(|id| arrival::source(id, theme::RADIUS_LG))),
        )
        .child(
            div()
                .mt(px(10.0))
                .px(px(2.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .truncate()
                        .child(card.title.clone()),
                )
                .children(card.year.map(|year| {
                    div()
                        .mt(px(2.0))
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(caption_ink)
                        .child(format!("{}", year as i64))
                }))
                .children(super::reason::reason_line(card)),
        );
    match card.jellyfin_item_id.clone() {
        Some(id) => tile
            .cursor_pointer()
            .on_click(move |_, _, cx| route::navigate(format!("/media/{id}").as_str(), cx)),
        None => tile,
    }
}

/// Les titres absents de ces rangées : leur état se demande à l'extension, une fois.
fn want_absent(row: &RecoRowView, cx: &mut App) {
    let keys = row.items.iter().filter(|card| card.jellyfin_item_id.is_none());
    store::want(keys.map(|card| card.key.clone()), cx);
}

/// Une rangée de « Pour vous » : un titre de la bibliothèque est la CARTE DU KIT (survol, plateau,
/// étoiles, aperçu de la bande-annonce — `RecoCard` sur un titre du serveur) ; les autres, l'affiche
/// simple. Un titre écarté (« Ne plus me proposer ») sort tout de suite, avant que la page se relise.
pub(crate) fn reco_row_with(
    row: &RecoRowView,
    width: f32,
    (known, dismissed, dismiss): (&HashMap<String, Entity<TitleCard>>, &[String], &Dismiss),
    window: &mut Window,
    cx: &mut App,
) -> Div {
    want_absent(row, cx);
    let cards = row
        .items
        .iter()
        .filter(|card| !dismissed.contains(&card.key))
        .map(
            |card| match card.jellyfin_item_id.as_ref().and_then(|id| known.get(id)) {
                // Hors bibliothèque : la carte des titres absents, avec « Ne plus me proposer ».
                None if card.jellyfin_item_id.is_none() => {
                    let tile = absent_card(&row.key, card, width, Some(dismiss), window, cx);
                    div()
                        .flex_none()
                        .w(px(width))
                        .child(tile)
                        .children(super::reason::reason_line(card).map(|line| line.px(px(2.0))))
                        .into_any_element()
                }
                Some(entity) => {
                    entity.update(cx, |title, cx| title.set_width(px(width), cx));
                    // La carte du kit, puis la raison sous sa légende (`RecoReasonText`).
                    div()
                        .flex_none()
                        .w(px(width))
                        .child(entity.clone())
                        .children(super::reason::reason_line(card).map(|line| line.px(px(2.0))))
                        .into_any_element()
                }
                None => reco_card(&row.key, card, width).into_any_element(),
            },
        )
        .collect();
    row_frame(row, cards)
}

fn row_frame(row: &RecoRowView, cards: Vec<AnyElement>) -> Div {
    div()
        .w_full()
        .mb(px(40.0))
        .child(row_header(&row.key, SharedString::from(row_title(row)), None))
        .child(
            div()
                .id(SharedString::from(format!("reco-track-{}", row.key)))
                .flex()
                .gap(px(ROW_GAP))
                .pt(px(32.0))
                .pb(px(24.0))
                .px(theme::ROW_GUTTER_DESKTOP)
                .horizontal_track()
                .children(cards),
        )
}
