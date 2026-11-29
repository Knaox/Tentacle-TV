//! Les MARQUEURS d'une carte média — le modèle UNIQUE que toutes les
//! plateformes rendent au repos. Portage à l'identique de
//! `packages/shared/src/utils/cardMarkers.ts`, dans le même ordre.
//!
//! Quatre informations, deux emplacements : la NOTE en bas à gauche (globale,
//! et celle de l'utilisateur), les ÉTATS en haut à droite (Ma liste, favori,
//! vu), puis « sur cet appareil » au bout de la pastille. Ce module ne décide
//! que du FOND : quoi afficher, dans quel ordre, sous quel libellé.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::library::js_num::{js_round, js_to_fixed_1};

/// La largeur, en px, de la pastille d'états qui porte `glyphs` glyphes.
pub fn status_pill_width(glyphs: f64) -> f64 {
    if glyphs > 0.0 { 16.0 * glyphs + 10.0 } else { 0.0 }
}

/// Le retrait à droite d'une étiquette du coin haut-gauche.
pub fn top_label_inset_right(glyphs: f64, inset: f64) -> f64 {
    if glyphs > 0.0 {
        inset + status_pill_width(glyphs) + 4.0
    } else {
        inset
    }
}

/// Un état binaire affiché dans la pastille d'états.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CardStatusKind {
    Watchlist,
    Favorite,
    Watched,
}

impl CardStatusKind {
    /// Le nom qui traverse (« watchlist », « favorite », « watched »).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Watchlist => "watchlist",
            Self::Favorite => "favorite",
            Self::Watched => "watched",
        }
    }
}

/// Ordre d'affichage, de gauche à droite : le signet, le cœur, la coche.
pub const CARD_STATUS_ORDER: [CardStatusKind; 3] = [
    CardStatusKind::Watchlist,
    CardStatusKind::Favorite,
    CardStatusKind::Watched,
];

/// « Sur cet appareil » : le titre entier (`all`), ou quelques épisodes (`some`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CardDeviceState {
    All,
    Some,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct CardMarkerInput {
    pub item: MediaItem,
    /// Note globale /10 (`null` : aucune).
    pub community_rating: Option<f64>,
    /// Note de l'utilisateur, 1..10 ; absente s'il n'a pas noté.
    #[ts(optional = nullable)]
    pub user_score: Option<f64>,
    /// Ma liste lue au niveau SÉRIE ; absent : la carte répond d'elle-même (`UserData.Likes`).
    #[ts(optional = nullable)]
    pub in_watchlist: Option<bool>,
    /// Idem pour les favoris (sinon `UserData.IsFavorite`).
    #[ts(optional = nullable)]
    pub is_favorite: Option<bool>,
    /// Ce que CET appareil garde du titre.
    #[ts(optional = nullable)]
    pub device: Option<CardDeviceState>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardMarkers {
    pub community_rating: Option<f64>,
    pub user_score: Option<u8>,
    /// États vrais, dans l'ordre d'affichage. Vide : pas de pastille.
    pub statuses: Vec<CardStatusKind>,
    pub device: Option<CardDeviceState>,
}

fn positive(value: Option<f64>) -> Option<f64> {
    value.filter(|number| number.is_finite() && *number > 0.0)
}

/// La note utilisateur n'a de sens qu'entre 1 et 10 — tout le reste est ignoré.
fn valid_score(score: Option<f64>) -> Option<u8> {
    let rounded = js_round(score.filter(|number| number.is_finite())?);
    (1.0..=10.0).contains(&rounded).then_some(rounded as u8)
}

/// Les marqueurs d'une carte. « Vu » se lit sur `UserData.Played` et rien
/// d'autre : un titre entamé porte sa barre de progression, pas de coche.
pub fn resolve_card_markers(input: &CardMarkerInput) -> CardMarkers {
    let data = input.item.user_data.as_ref();
    let flag = |kind: CardStatusKind| match kind {
        CardStatusKind::Watchlist => input
            .in_watchlist
            .unwrap_or_else(|| data.and_then(|d| d.likes) == Some(true)),
        CardStatusKind::Favorite => input
            .is_favorite
            .unwrap_or_else(|| data.and_then(|d| d.is_favorite) == Some(true)),
        CardStatusKind::Watched => data.and_then(|d| d.played) == Some(true),
    };
    CardMarkers {
        community_rating: positive(input.community_rating),
        user_score: valid_score(input.user_score),
        statuses: CARD_STATUS_ORDER.into_iter().filter(|kind| flag(*kind)).collect(),
        device: input.device,
    }
}

/// Vrai quand la carte n'a rien à afficher — aucun rendu, aucun calque.
pub fn is_empty_card_markers(markers: &CardMarkers) -> bool {
    markers.community_rating.is_none()
        && markers.user_score.is_none()
        && markers.statuses.is_empty()
        && markers.device.is_none()
}

/// Clé (espace `cards`) du libellé de « sur cet appareil ».
pub fn card_device_label_key(device: CardDeviceState) -> &'static str {
    match device {
        CardDeviceState::All => "status.onDevice",
        CardDeviceState::Some => "status.onDeviceSome",
    }
}

/// « 8.2 » — une décimale, point décimal (le format de toutes les cartes).
pub fn format_community_rating(rating: f64) -> String {
    js_to_fixed_1(rating)
}

/// La note utilisateur telle qu'elle s'affiche : sur 10, comme la note globale.
pub fn format_user_score(score: u8) -> String {
    score.to_string()
}

/// Clé i18n (espace `cards`) et paramètres d'un morceau du libellé accessible.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CardMarkerLabelPart {
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub params: Option<BTreeMap<String, String>>,
}

impl CardMarkerLabelPart {
    fn bare(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            params: None,
        }
    }

    fn scored(key: &str, score: String) -> Self {
        Self {
            key: key.to_owned(),
            params: Some(BTreeMap::from([("score".to_owned(), score)])),
        }
    }
}

/// Le libellé lu par un lecteur d'écran, morceau par morceau, dans l'ordre visuel.
pub fn card_marker_label_parts(markers: &CardMarkers) -> Vec<CardMarkerLabelPart> {
    let mut parts = Vec::new();
    if let Some(rating) = markers.community_rating {
        parts.push(CardMarkerLabelPart::scored(
            "communityRating",
            format_community_rating(rating),
        ));
    }
    if let Some(score) = markers.user_score {
        parts.push(CardMarkerLabelPart::scored("userRating", format_user_score(score)));
    }
    for kind in &markers.statuses {
        parts.push(CardMarkerLabelPart::bare(format!("status.{}", kind.as_str())));
    }
    if let Some(device) = markers.device {
        parts.push(CardMarkerLabelPart::bare(card_device_label_key(device)));
    }
    parts
}
