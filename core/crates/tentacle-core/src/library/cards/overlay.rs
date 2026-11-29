//! Le SURVOL d'une carte média — le modèle UNIQUE que toutes les plateformes
//! rendent, comme `markers` l'est pour le repos. Portage à l'identique de
//! `packages/shared/src/utils/cardOverlay.ts`.
//!
//! Trois variantes, UNE grammaire : `poster` (le clic ouvre la fiche),
//! `landscape` (le clic LANCE la lecture), `reco` (l'affiche, plus « Ne plus
//! me proposer »). Aucun gros bouton de lecture sur l'image : la lecture est
//! un geste du plateau, là seulement où le clic ne la lance pas. Ce module ne
//! décide que de CE QUI est offert, dans quel ordre, sous quel libellé.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::markers::{CARD_STATUS_ORDER, CardStatusKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CardOverlayVariant {
    Poster,
    Landscape,
    Reco,
}

/// Où le survol se rend : sur la carte, ou dans la mini-carte d'aperçu (web, bureau).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CardOverlaySurface {
    Card,
    Preview,
}

/// Une bascule du survol — exactement un état de la pastille du repos.
pub type CardToggleKind = CardStatusKind;

/// L'ordre du plateau : celui de la pastille d'états (signet, cœur, coche).
pub const CARD_TOGGLE_ORDER: [CardToggleKind; 3] = CARD_STATUS_ORDER;

/// Ce qui suit les bascules, au bout du plateau, dans cet ordre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CardTrayExtra {
    Offline,
    Details,
    Dismiss,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardOverlayInput {
    pub variant: CardOverlayVariant,
    /// La carte porte un item de la bibliothèque.
    pub in_library: bool,
    /// Quelque chose se lance depuis la carte — film, épisode, série.
    pub playable: bool,
    /// Lecture entamée ou épisode à suivre : « Reprendre ».
    #[serde(default)]
    #[ts(optional = nullable)]
    pub resume: Option<bool>,
    /// Le titre a une identité de notation.
    pub rateable: bool,
    /// La plateforme garde hors ligne, et ce titre s'y prête.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub offline: Option<bool>,
    /// Une extension de demandes offre de compléter le titre.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub request: Option<bool>,
    /// Titre lu sur le DISQUE, sans le serveur.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub local: Option<bool>,
    /// `preview` : la mini-carte d'aperçu de bande-annonce.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub surface: Option<CardOverlaySurface>,
}

/// La lecture offerte — « Lire » ou « Reprendre ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardPlay {
    /// « play » ou « resume ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label_key: crate::wire::FixedStr,
}

/// Ce que fait le clic (le tap, la validation) sur la carte, hors boutons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CardOpen {
    Details,
    Play,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardOverlay {
    pub variant: CardOverlayVariant,
    /// La lecture, `null` quand rien ne se lance.
    pub play: Option<CardPlay>,
    /// La lecture a sa place EN TÊTE DU PLATEAU : seulement quand le clic ne la lance pas.
    pub play_in_tray: bool,
    pub open: CardOpen,
    /// « Demander » ce qui manque au titre, juste après la lecture.
    pub request: bool,
    /// Les étoiles de notation.
    pub rate: bool,
    /// Les bascules, dans l'ordre du plateau. Vides hors bibliothèque.
    pub toggles: Vec<CardToggleKind>,
    /// Ce qui suit les bascules, dans l'ordre.
    pub extras: Vec<CardTrayExtra>,
}

/// Le survol d'une carte. Hors bibliothèque, ni lecture ni bascule — mais la
/// note reste (elle vit sur le tmdb), et le refus d'une recommandation aussi.
pub fn resolve_card_overlay(input: &CardOverlayInput) -> CardOverlay {
    let variant = input.variant;
    let local = input.local == Some(true);
    // Un titre gardé sur l'appareil vient de la bibliothèque, même lu sans elle.
    let in_library = input.in_library || local;
    let playable = in_library && input.playable;
    // La vignette 16:9 se LANCE au clic ; sans rien à lire, elle retombe sur la fiche.
    let open = if variant == CardOverlayVariant::Landscape && playable {
        CardOpen::Play
    } else {
        CardOpen::Details
    };
    // Compléter le titre : une carte de la bibliothèque, servie par le serveur.
    let request = in_library && !local && input.request == Some(true);
    let preview = input.surface == Some(CardOverlaySurface::Preview);
    let mut extras = Vec::new();
    // Cinq boutons au plus sur une affiche : « Demander » prend la place du hors ligne.
    if in_library && !local && input.offline == Some(true) && variant != CardOverlayVariant::Reco && !request {
        extras.push(CardTrayExtra::Offline);
    }
    if open == CardOpen::Play && !preview {
        extras.push(CardTrayExtra::Details);
    }
    if variant == CardOverlayVariant::Reco {
        extras.push(CardTrayExtra::Dismiss);
    }
    if preview {
        extras.push(CardTrayExtra::Details);
    }
    CardOverlay {
        variant,
        play: playable.then(|| CardPlay {
            label_key: if input.resume == Some(true) { "resume" } else { "play" },
        }),
        play_in_tray: playable && (open != CardOpen::Play || preview),
        open,
        request,
        rate: input.rateable && !local,
        toggles: if local {
            vec![CardStatusKind::Watched]
        } else if in_library {
            CARD_TOGGLE_ORDER.to_vec()
        } else {
            Vec::new()
        },
        extras,
    }
}

/// L'état des trois bascules d'une carte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct CardToggleStates {
    pub watchlist: bool,
    pub favorite: bool,
    pub watched: bool,
}

impl CardToggleStates {
    pub fn is_active(self, kind: CardToggleKind) -> bool {
        match kind {
            CardStatusKind::Watchlist => self.watchlist,
            CardStatusKind::Favorite => self.favorite,
            CardStatusKind::Watched => self.watched,
        }
    }
}

/// Clé (espace `cards`) du libellé d'une bascule : il dit ce que FERA le geste.
pub fn card_toggle_label_key(kind: CardToggleKind, active: bool) -> &'static str {
    match (kind, active) {
        (CardStatusKind::Watchlist, false) => "addToWatchlist",
        (CardStatusKind::Watchlist, true) => "removeFromWatchlist",
        (CardStatusKind::Favorite, false) => "addToFavorites",
        (CardStatusKind::Favorite, true) => "removeFromFavorites",
        (CardStatusKind::Watched, false) => "markWatched",
        (CardStatusKind::Watched, true) => "markUnwatched",
    }
}

/// Clé (espace `cards`) du libellé d'un extra du plateau.
pub fn card_extra_label_key(extra: CardTrayExtra) -> &'static str {
    match extra {
        CardTrayExtra::Offline => "keepOffline",
        CardTrayExtra::Details => "moreInfo",
        CardTrayExtra::Dismiss => "dismiss",
    }
}

/// Une action de carte, telle qu'une feuille ou un menu la présente.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardActionEntry {
    /// « play », une bascule (« watchlist »…) ou un extra (« offline »…).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    /// Clé du libellé, espace `cards`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label_key: crate::wire::FixedStr,
    /// L'état courant — bascules seulement.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub active: Option<bool>,
}

/// Le nom qui traverse d'un extra (« offline », « details », « dismiss »).
pub fn card_extra_name(extra: CardTrayExtra) -> &'static str {
    match extra {
        CardTrayExtra::Offline => "offline",
        CardTrayExtra::Details => "details",
        CardTrayExtra::Dismiss => "dismiss",
    }
}

/// Les actions du survol, à plat, dans l'ordre où une FEUILLE les présente :
/// la lecture d'abord, puis les bascules, puis les extras. La note n'y figure
/// pas : elle se rend en étoiles, à part (`overlay.rate`).
pub fn card_action_entries(overlay: &CardOverlay, states: CardToggleStates) -> Vec<CardActionEntry> {
    let mut entries = Vec::new();
    if let Some(play) = &overlay.play {
        entries.push(CardActionEntry {
            kind: "play",
            label_key: play.label_key,
            active: None,
        });
    }
    for kind in &overlay.toggles {
        let active = states.is_active(*kind);
        entries.push(CardActionEntry {
            kind: kind.as_str(),
            label_key: card_toggle_label_key(*kind, active),
            active: Some(active),
        });
    }
    for extra in &overlay.extras {
        entries.push(CardActionEntry {
            kind: card_extra_name(*extra),
            label_key: card_extra_label_key(*extra),
            active: None,
        });
    }
    entries
}
