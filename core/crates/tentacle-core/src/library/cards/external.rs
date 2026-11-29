//! Le SURVOL d'une carte HORS bibliothèque — un titre qu'une extension de
//! demandes sait obtenir. Le pendant de `overlay`, dans la MÊME grammaire.
//! Portage à l'identique de `packages/shared/src/utils/externalCardOverlay.ts`.
//!
//! Ce module ne décide que de CE QUI est offert, dans quel ordre, sous quel
//! libellé. Ce que « demander » veut dire appartient à l'extension : son offre
//! arrive toute faite, mots compris — le cœur n'en connaît que la forme
//! générique, aucune extension par son nom.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::overlay::{CardOverlaySurface, CardTrayExtra, card_extra_label_key, card_extra_name};
use crate::jellyfin::models::MediaItem;

/// Une carte hors bibliothèque est une affiche : d'une recherche, ou d'une recommandation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ExternalCardVariant {
    Poster,
    Reco,
}

/// Le geste qu'offre l'extension (`TitleRequestOffer` du contrat générique des
/// titres) : `direct`, sur place ; `open`, la page de l'extension, à `href`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CardRequestOffer {
    pub mode: String,
    /// Les mots de l'extension (« Demander », « Choisir les saisons »).
    pub label: String,
    pub href: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExternalCardOverlayInput {
    pub variant: ExternalCardVariant,
    /// `null` : rien à demander (déjà fait, déjà là, pas d'extension).
    pub request: Option<CardRequestOffer>,
    /// Le titre a une identité TMDB. Faux : ni note, ni Ma liste, ni cœur à l'arrivée.
    pub identified: bool,
    /// Le serveur sait aimer un titre absent. Faux : pas de cœur. Absent : vrai.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub likes: Option<bool>,
    /// `preview` : la mini-carte d'aperçu — « Plus d'infos » s'y ajoute, en dernier.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub surface: Option<CardOverlaySurface>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExternalCardOverlay {
    pub variant: ExternalCardVariant,
    /// L'action primaire, en tête du plateau.
    pub request: Option<CardRequestOffer>,
    /// Le clic sur la carte ouvre toujours la page du titre : « details ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub open: crate::wire::FixedStr,
    pub rate: bool,
    /// « Ma liste à l'arrivée » — la première bascule d'un titre absent.
    pub watchlist: bool,
    /// « J'aime » — le cœur, posé à l'arrivée.
    pub favorite: bool,
    /// Ce qui suit, au bout du plateau.
    pub extras: Vec<CardTrayExtra>,
}

pub fn resolve_external_card_overlay(input: &ExternalCardOverlayInput) -> ExternalCardOverlay {
    let reco = input.variant == ExternalCardVariant::Reco;
    let preview = input.surface == Some(CardOverlaySurface::Preview);
    let mut extras = Vec::new();
    if reco {
        extras.push(CardTrayExtra::Dismiss);
    }
    if preview {
        extras.push(CardTrayExtra::Details);
    }
    ExternalCardOverlay {
        variant: input.variant,
        request: input.request.clone(),
        open: "details",
        rate: input.identified,
        watchlist: input.identified,
        favorite: input.identified && input.likes != Some(false),
        extras,
    }
}

/// Clé (espace `cards`) du libellé de « Ma liste à l'arrivée » — ce que FERA le geste.
pub fn external_watchlist_label_key(active: bool) -> &'static str {
    if active {
        "removeFromWatchlistOnArrival"
    } else {
        "addToWatchlistOnArrival"
    }
}

/// Clé (espace `cards`) du libellé du cœur d'un titre absent.
pub fn external_favorite_label_key(active: bool) -> &'static str {
    if active {
        "removeFromFavoritesOnArrival"
    } else {
        "addToFavoritesOnArrival"
    }
}

/// L'état des bascules d'un titre absent ; `favorite` absent : pas aimé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExternalToggleState {
    pub watchlist: bool,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub favorite: Option<bool>,
}

/// Une action de carte hors bibliothèque, telle que le plateau ou une feuille la présente.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExternalCardActionEntry {
    /// « request », « watchlist », « favorite », ou un extra.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    /// Les mots de l'extension — l'action `request` seulement.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
    /// Clé du libellé, espace `cards` — les autres actions.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub label_key: Option<crate::wire::FixedStr>,
    /// L'état courant — les bascules seulement.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub active: Option<bool>,
}

/// Les actions, à plat, dans l'ordre UNIQUE du plateau comme de la feuille :
/// l'action primaire, les bascules (Ma liste, puis le cœur), puis les extras.
pub fn external_card_action_entries(
    overlay: &ExternalCardOverlay,
    state: ExternalToggleState,
) -> Vec<ExternalCardActionEntry> {
    let keyed = |kind, label_key, active| ExternalCardActionEntry {
        kind,
        label: None,
        label_key: Some(label_key),
        active,
    };
    let mut entries = Vec::new();
    if let Some(request) = &overlay.request {
        entries.push(ExternalCardActionEntry {
            kind: "request",
            label: Some(request.label.clone()),
            label_key: None,
            active: None,
        });
    }
    if overlay.watchlist {
        let listed = state.watchlist;
        entries.push(keyed("watchlist", external_watchlist_label_key(listed), Some(listed)));
    }
    if overlay.favorite {
        let liked = state.favorite == Some(true);
        entries.push(keyed("favorite", external_favorite_label_key(liked), Some(liked)));
    }
    for extra in &overlay.extras {
        entries.push(keyed(card_extra_name(*extra), card_extra_label_key(*extra), None));
    }
    entries
}

/// Le titre d'une carte hors bibliothèque : son type TMDB (« movie », « tv »),
/// sa clé TMDB et son nom.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExternalTitle {
    pub media_type: String,
    #[ts(type = "number")]
    pub tmdb_id: i64,
    pub name: String,
}

/// Le visage `MediaItem` des marqueurs communs d'une carte hors bibliothèque :
/// un id qui ne désigne aucun item, le type, et le tmdb — c'est par lui que la
/// note posée se retrouve.
pub fn external_marker_face(title: &ExternalTitle) -> MediaItem {
    MediaItem {
        id: format!("ext:{}:{}", title.media_type, title.tmdb_id),
        name: title.name.clone(),
        r#type: if title.media_type == "tv" { "Series" } else { "Movie" }.to_owned(),
        provider_ids: Some(BTreeMap::from([("Tmdb".to_owned(), title.tmdb_id.to_string())])),
        ..MediaItem::default()
    }
}
