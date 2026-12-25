//! LES RANGÉES de « Pour vous » : le titre de la rangée (la clé du moteur), puis ses affiches sur une piste
//! aux flèches de l'accueil. Un titre de la bibliothèque est la carte du kit : elle s'ouvre en 16:9 dans sa
//! rangée, ses voisines s'écartent.
//!
//! Sous chaque carte, la correspondance et la raison. Un titre HORS bibliothèque est la carte des titres
//! absents (`absent.rs`) — le moteur ne les rend que si une extension de demande est active.
use std::collections::HashMap;

use gpui::{AnyElement, App, Div, Entity, ScrollHandle, SharedString, Stateful, Window, div, prelude::*, px, size};
use tentacle_client::{RecoCard, RecoRowView};
use tentacle_gpui_kit::cards::frame::Scale;
use tentacle_gpui_kit::cards::markers::{RatingPlace, rating_badge};
use tentacle_gpui_kit::cards::sizes::ROW_GAP;
use tentacle_gpui_kit::cards::{TitleCard, out_of_sight};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::rail::{self, follow::Follower};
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
fn reco_card(row: &str, card: &RecoCard, width: f32) -> Stateful<Div> {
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

/// Le défilement d'une rangée, et la piste qui glisse pour montrer entière la carte qui s'ouvre.
#[derive(Default)]
pub(super) struct Track {
    scroll: ScrollHandle,
    follow: Follower,
}

/// Les pistes de la page, par clé de rangée.
pub(super) type Tracks = HashMap<String, Track>;

/// Les cartes d'une rangée, et celle qui est ouverte (son rang, sa largeur ouverte) — ici comme sur l'accueil. Un
/// titre de la bibliothèque et un titre absent ont la même carte ; tant que la première n'est pas là, l'affiche
/// simple tient sa place. Hors de l'écran sur le côté, une carte ne tient que la sienne, comme dans une rangée du kit ;
/// `scroll` : le défilement de la piste.
pub(crate) fn cells(
    row: &RecoRowView,
    (width, scroll): (f32, &ScrollHandle),
    known: &HashMap<String, Entity<TitleCard>>,
    dismissed: &[String],
    dismiss: &Dismiss,
    window: &mut Window,
    cx: &mut App,
) -> (Vec<AnyElement>, Option<(usize, f32)>) {
    let (mut cells, mut opened) = (Vec::new(), None);
    let view = f32::from(rail::page_width(window));
    let start = f32::from(rail::GUTTER_LEFT + scroll.offset().x);
    for card in row.items.iter().filter(|card| !dismissed.contains(&card.key)) {
        let left = start + cells.len() as f32 * (width + ROW_GAP);
        if out_of_sight((left, left + width), view) {
            let known = card.jellyfin_item_id.as_ref().and_then(|id| known.get(id));
            let place = known.and_then(|card| card.read(cx).away(cx));
            cells.push(place.unwrap_or_else(|| div().flex_none().w(px(width)).into_any_element()));
            continue;
        }
        let entity = match &card.jellyfin_item_id {
            Some(id) => known.get(id).cloned(),
            None => Some(absent_card(&row.key, card, width, Some(dismiss), window, cx)),
        };
        let cell = match entity {
            Some(entity) => {
                let open = entity.update(cx, |title, cx| {
                    title.set_width(px(width), cx);
                    title.is_open().then(|| f32::from(title.open_width()))
                });
                opened = open.map(|wide| (cells.len(), wide)).or(opened);
                TitleCard::element(&entity, cx)
            }
            None => reco_card(&row.key, card, width).into_any_element(),
        };
        let reason = super::reason::reason_line(card).map(|line| div().w(px(width)).child(line));
        cells.push(div().flex_none().child(cell).children(reason).into_any_element());
    }
    (cells, opened)
}

/// Une rangée de « Pour vous ». Un titre écarté (« Ne plus me proposer ») sort tout de suite, avant que la
/// page se relise ; tant que la carte du kit n'est pas là, l'affiche simple tient sa place.
pub(super) fn reco_row(
    row: &RecoRowView,
    width: f32,
    track: &mut Track,
    (known, dismissed, dismiss): (&HashMap<String, Entity<TitleCard>>, &[String], &Dismiss),
    window: &mut Window,
    cx: &mut App,
) -> Div {
    want_absent(row, cx);
    let (cards, opened) = cells(row, (width, &track.scroll), known, dismissed, dismiss, window, cx);
    track.follow.step(&track.scroll, opened, width + ROW_GAP, window);
    let piste = div()
        .id(SharedString::from(format!("reco-track-{}", row.key)))
        .flex()
        .gap(px(ROW_GAP))
        .pt(px(rail::TRACK_TOP))
        .pb(px(rail::TRACK_FOOT))
        .pl(rail::GUTTER_LEFT)
        .pr(rail::GUTTER_RIGHT)
        .horizontal_track()
        .track_scroll(&track.scroll)
        .children(cards);
    div()
        .w_full()
        .mb(px(rail::ROW_FOOT))
        .child(rail::row_header_animated(
            &row.key,
            SharedString::from(row_title(row)),
            None,
            None,
            window,
            cx,
        ))
        .child(rail::arrows::with_arrows(
            format!("reco-arrows-{}", row.key),
            &track.scroll,
            piste,
            window,
            cx,
        ))
}
