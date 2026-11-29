//! Les CARTES — le modèle unique de toutes les cartes d'un titre : au repos
//! (`markers`), au survol (`overlay`, et `external` hors bibliothèque), la
//! qualité au focus (`quality`), les clés et les arrivées d'une rangée
//! (`rows`). Chaque module est le portage à l'identique d'un fichier de
//! `packages/shared/src/utils/` ; ici, ce que la porte en rend.

pub mod door;
pub mod external;
pub mod held_row;
pub mod image_url;
pub mod markers;
pub mod meta;
pub mod overlay;
pub mod quality;
pub mod rows;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use external::{
    ExternalCardActionEntry, ExternalCardOverlay, ExternalCardOverlayInput, ExternalTitle, ExternalToggleState,
};
use markers::{CardMarkerInput, CardMarkerLabelPart, CardMarkers};
use overlay::{CardActionEntry, CardOverlay, CardOverlayInput, CardToggleStates};

/// Les marqueurs d'une carte, tels que la porte les rend : le modèle, s'il
/// est vide, et son libellé accessible.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardMarkersView {
    pub markers: CardMarkers,
    /// Rien à afficher — aucun rendu, aucun calque.
    pub empty: bool,
    pub label_parts: Vec<CardMarkerLabelPart>,
}

pub fn card_markers_view(input: &CardMarkerInput) -> CardMarkersView {
    let markers = markers::resolve_card_markers(input);
    CardMarkersView {
        empty: markers::is_empty_card_markers(&markers),
        label_parts: markers::card_marker_label_parts(&markers),
        markers,
    }
}

/// La pastille d'états d'une affiche : sa largeur, et le retrait qu'elle
/// impose à une étiquette du coin haut-gauche.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardStatusPill {
    pub width: f64,
    pub inset_right: f64,
}

pub fn card_status_pill(glyphs: f64, inset: f64) -> CardStatusPill {
    CardStatusPill {
        width: markers::status_pill_width(glyphs),
        inset_right: markers::top_label_inset_right(glyphs, inset),
    }
}

/// Le survol demandé pour une carte ; avec `states`, ses actions à plat aussi.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CardOverlayAsk {
    pub card: CardOverlayInput,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub states: Option<CardToggleStates>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CardOverlayView {
    pub overlay: CardOverlay,
    /// Les actions d'une FEUILLE, dans l'ordre ; `null` sans `states`.
    pub entries: Option<Vec<CardActionEntry>>,
}

pub fn card_overlay_view(ask: &CardOverlayAsk) -> CardOverlayView {
    let overlay = overlay::resolve_card_overlay(&ask.card);
    CardOverlayView {
        entries: ask.states.map(|states| overlay::card_action_entries(&overlay, states)),
        overlay,
    }
}

/// Le survol demandé pour une carte HORS bibliothèque ; avec `state`, ses
/// actions à plat ; avec `title`, son visage pour les marqueurs communs.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExternalCardAsk {
    pub card: ExternalCardOverlayInput,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub state: Option<ExternalToggleState>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub title: Option<ExternalTitle>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExternalCardView {
    pub overlay: ExternalCardOverlay,
    pub entries: Option<Vec<ExternalCardActionEntry>>,
    pub face: Option<MediaItem>,
}

pub fn external_card_view(ask: &ExternalCardAsk) -> ExternalCardView {
    let overlay = external::resolve_external_card_overlay(&ask.card);
    ExternalCardView {
        entries: ask
            .state
            .map(|state| external::external_card_action_entries(&overlay, state)),
        face: ask.title.as_ref().map(external::external_marker_face),
        overlay,
    }
}

/// Les badges qui tiennent dans `max_width`, d'après la largeur mesurée de
/// chaque rangée possible : `prefix_widths[n - 1]` est celle des `n` premiers.
pub fn fit_quality_badges_by_prefix(
    kinds: &[quality::QualityBadgeKind],
    max_width: f64,
    prefix_widths: &[f64],
) -> Vec<quality::QualityBadge> {
    let badges: Vec<_> = kinds.iter().copied().map(quality::QualityBadge::of).collect();
    let width_of = |kept: &[quality::QualityBadge]| {
        // Une largeur non mesurée ne tient jamais (`undefined <= max` est faux).
        kept.len()
            .checked_sub(1)
            .and_then(|at| prefix_widths.get(at))
            .copied()
            .unwrap_or(f64::NAN)
    };
    quality::fit_quality_badges(&badges, max_width, width_of).to_vec()
}
