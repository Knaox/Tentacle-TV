//! Ce que LANCE le bouton « Bande-annonce » d'une fiche, d'après le catalogue
//! du serveur — portage à l'identique de
//! `packages/shared/src/extras/trailerTarget.ts` (`catalogTrailerTarget`,
//! `catalogRemoteTrailers`) : la première entrée que la plateforme sait lire.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::trailer_catalog::{TrailerEntry, TrailerPlayback};

/// Ce qu'une plateforme sait LIRE d'un catalogue : `local` (une bande-annonce
/// de Jellyfin, dans son lecteur), `youtube`, `dailymotion`. Lire Dailymotion,
/// c'est avoir le lecteur complet (relais du serveur) : ses vidéos en ligne,
/// YouTube compris, y passent toutes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerPlayable")]
pub enum TrailerPlayable {
    Local,
    Youtube,
    Dailymotion,
}

/// Une vidéo YouTube telle que la lisent les écrans d'avant le lecteur complet
/// (`RichTrailer` : les champs de Jellyfin, tels quels).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryRichTrailer")]
pub struct RichTrailer {
    #[serde(rename = "Url")]
    pub url: String,
    #[serde(rename = "Name")]
    pub name: String,
    /// `Teaser` ou `Trailer`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub r#type: crate::wire::FixedStr,
}

/// Ce que lance le bouton : un fichier du serveur (lecteur de l'app, par son
/// identifiant), une vidéo YouTube (lecteur officiel), ou une entrée du
/// catalogue lue par le relais du serveur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerTarget")]
pub enum TrailerTarget {
    Local { item_id: String },
    Remote { trailer: RichTrailer },
    Relay { entry: TrailerEntry },
}

/// Une entrée YouTube du catalogue, en `RichTrailer` ; `None` pour le reste.
fn rich_trailer_of(entry: &TrailerEntry) -> Option<RichTrailer> {
    let TrailerPlayback::Youtube { yt_id } = &entry.playback else {
        return None;
    };
    Some(RichTrailer {
        url: format!("https://www.youtube.com/watch?v={yt_id}"),
        name: entry.name.clone(),
        r#type: if entry.r#type == "teaser" { "Teaser" } else { "Trailer" },
    })
}

/// Ce que lance le bouton d'après le CATALOGUE (déjà ordonné par le serveur) :
/// la première entrée que la plateforme sait lire. `None` : aucun bouton.
pub fn catalog_trailer_target(entries: &[TrailerEntry], playable: &[TrailerPlayable]) -> Option<TrailerTarget> {
    let relay = playable.contains(&TrailerPlayable::Dailymotion);
    for entry in entries {
        let kind = match &entry.playback {
            TrailerPlayback::Jellyfin { item_id } => {
                if playable.contains(&TrailerPlayable::Local) {
                    return Some(TrailerTarget::Local {
                        item_id: item_id.clone(),
                    });
                }
                continue;
            }
            TrailerPlayback::Youtube { .. } => TrailerPlayable::Youtube,
            TrailerPlayback::Dailymotion { .. } => TrailerPlayable::Dailymotion,
        };
        if !playable.contains(&kind) {
            continue;
        }
        if relay {
            return Some(TrailerTarget::Relay { entry: entry.clone() });
        }
        if let Some(trailer) = rich_trailer_of(entry) {
            return Some(TrailerTarget::Remote { trailer });
        }
    }
    None
}

/// Les entrées YouTube du catalogue, dans son ordre, pour les écrans qui
/// enchaînent des vidéos YouTube.
pub fn catalog_remote_trailers(entries: &[TrailerEntry]) -> Vec<RichTrailer> {
    entries.iter().filter_map(rich_trailer_of).collect()
}
