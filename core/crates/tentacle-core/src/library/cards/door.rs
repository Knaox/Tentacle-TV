//! Ce que la porte rend des cartes (`library.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::held_row::{HeldEntry, held_row};
use super::markers::CardMarkerInput;
use super::quality::{self, QualityBadge, QualityBadgeKind};
use super::rows::{self, RowShift};
use super::{
    CardMarkersView, CardOverlayAsk, CardOverlayView, CardStatusPill, ExternalCardAsk, ExternalCardView,
    card_markers_view, card_overlay_view, card_status_pill, external_card_view, fit_quality_badges_by_prefix,
};
use crate::jellyfin::models::MediaItem;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum CardsIntent {
    /// Les marqueurs au repos d'une ou de plusieurs cartes.
    #[serde(rename = "cardMarkers")]
    CardMarkers { cards: Vec<CardMarkerInput> },
    /// La pastille d'états d'une affiche (largeur, retrait d'une étiquette).
    #[serde(rename = "cardStatusPill")]
    CardStatusPill { glyphs: f64, inset: f64 },
    /// Le survol d'une ou de plusieurs cartes de la bibliothèque.
    #[serde(rename = "cardOverlay")]
    CardOverlay { cards: Vec<CardOverlayAsk> },
    /// Le survol d'une ou de plusieurs cartes HORS bibliothèque.
    #[serde(rename = "externalCardOverlay")]
    ExternalCardOverlay { cards: Vec<ExternalCardAsk> },
    /// Les badges de qualité de titres, s'ils portent leurs flux.
    #[serde(rename = "qualityBadges")]
    QualityBadges { items: Vec<MediaItem> },
    /// Les puces du survol de titres (`CardMetaOverlay`) : `compact` pour une affiche.
    #[serde(rename = "cardMeta")]
    CardMeta { items: Vec<MediaItem>, compact: bool },
    /// Les badges qui tiennent dans une largeur, d'après des largeurs mesurées.
    #[serde(rename = "fitQualityBadges", rename_all = "camelCase")]
    FitQualityBadges {
        badges: Vec<QualityBadgeKind>,
        max_width: f64,
        prefix_widths: Vec<f64>,
    },
    /// Les clés des cartes d'une rangée, d'après les identifiants de ses titres.
    #[serde(rename = "rowKeys")]
    RowKeys { ids: Vec<String> },
    /// Ce qui a bougé d'une version d'une rangée à la suivante.
    #[serde(rename = "rowShift")]
    RowShift {
        #[ts(optional = nullable)]
        previous: Option<Vec<String>>,
        next: Vec<String>,
    },
    /// Les cartes d'une rangée TENUE (rien ne bouge sous le curseur), par leurs clés.
    #[serde(rename = "heldRow", rename_all = "camelCase")]
    HeldRow {
        items: Vec<String>,
        #[ts(optional = nullable)]
        frozen: Option<Vec<String>>,
        held: bool,
        #[serde(default)]
        dropped: Vec<String>,
        #[serde(default)]
        last_seen: Vec<String>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum CardsAnswer {
    #[serde(rename = "cardMarkers")]
    CardMarkers(Vec<CardMarkersView>),
    #[serde(rename = "cardStatusPill")]
    CardStatusPill(CardStatusPill),
    #[serde(rename = "cardOverlay")]
    CardOverlay(Vec<CardOverlayView>),
    #[serde(rename = "externalCardOverlay")]
    ExternalCardOverlay(Vec<ExternalCardView>),
    /// Un titre sans ses flux (une grille, une série) : `null`.
    #[serde(rename = "qualityBadges")]
    QualityBadges(Vec<Option<Vec<QualityBadge>>>),
    /// Un titre sans ses flux, ou qui ne dit rien : `null`.
    #[serde(rename = "cardMeta")]
    CardMeta(Vec<Option<super::meta::CardMeta>>),
    #[serde(rename = "fitQualityBadges")]
    FitQualityBadges(Vec<QualityBadge>),
    #[serde(rename = "rowKeys")]
    RowKeys(Vec<String>),
    #[serde(rename = "rowShift")]
    RowShift(RowShift),
    #[serde(rename = "heldRow")]
    HeldRow(Vec<HeldEntry>),
}

pub fn handle(intent: CardsIntent) -> CardsAnswer {
    match intent {
        CardsIntent::CardMarkers { cards } => CardsAnswer::CardMarkers(cards.iter().map(card_markers_view).collect()),
        CardsIntent::CardStatusPill { glyphs, inset } => CardsAnswer::CardStatusPill(card_status_pill(glyphs, inset)),
        CardsIntent::CardOverlay { cards } => CardsAnswer::CardOverlay(cards.iter().map(card_overlay_view).collect()),
        CardsIntent::ExternalCardOverlay { cards } => {
            CardsAnswer::ExternalCardOverlay(cards.iter().map(external_card_view).collect())
        }
        CardsIntent::QualityBadges { items } => {
            CardsAnswer::QualityBadges(items.iter().map(quality::quality_badges_of).collect())
        }
        CardsIntent::CardMeta { items, compact } => {
            CardsAnswer::CardMeta(items.iter().map(|item| super::meta::card_meta(item, compact)).collect())
        }
        CardsIntent::FitQualityBadges {
            badges,
            max_width,
            prefix_widths,
        } => CardsAnswer::FitQualityBadges(fit_quality_badges_by_prefix(&badges, max_width, &prefix_widths)),
        CardsIntent::RowKeys { ids } => CardsAnswer::RowKeys(rows::row_item_keys(&ids)),
        CardsIntent::RowShift { previous, next } => CardsAnswer::RowShift(rows::row_shift(previous.as_deref(), &next)),
        CardsIntent::HeldRow {
            items,
            frozen,
            held,
            dropped,
            last_seen,
        } => CardsAnswer::HeldRow(held_row(&items, frozen.as_deref(), held, &dropped, &last_seen)),
    }
}
