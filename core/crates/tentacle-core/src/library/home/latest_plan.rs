//! « Derniers ajouts » d'une bibliothèque — le REGROUPEMENT qui fait d'une
//! liste d'ajouts des cartes : les épisodes et les saisons récents d'une même
//! série en UNE carte, la série, qui dit ce qu'elle apporte. Portage à
//! l'identique de `apps/backend/src/latestAdditions/latestGrouping.ts` et
//! `latestAssembly.ts`.
//!
//! Avec un serveur Tentacle, c'est LUI qui regroupe (il joint `LatestAdditions`
//! à la série). En direct, le cœur lit les ajouts chez Jellyfin et applique la
//! même règle : les cartes sont les mêmes dans les deux modes.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::{LatestAdditions, MediaItem};
use crate::library::detail::iso_date::parse_iso_ms;

/// Une carte de la rangée : un titre tel quel, ou une série regroupée.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum LatestCard {
    Item {
        id: String,
    },
    #[serde(rename_all = "camelCase")]
    Series {
        series_id: String,
        additions: LatestAdditions,
    },
}

/// Un dossier arrivé dans les 24 h qui précèdent le dernier ajout du groupe
/// est « nouveau » lui-même.
pub const FRESH_FOLDER_WINDOW_MS: i64 = 24 * 60 * 60 * 1000;

enum Slot<'a> {
    Item(&'a str),
    Series {
        series_id: &'a str,
        members: Vec<&'a MediaItem>,
    },
}

impl Slot<'_> {
    /// Un groupe sans épisode : seul un dossier (saison, série) est arrivé.
    fn is_empty_folder(&self) -> bool {
        match self {
            Self::Item(_) => false,
            Self::Series { members, .. } => !members.iter().any(|member| member.r#type == "Episode"),
        }
    }
}

fn filled(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|text| !text.is_empty())
}

fn series_of(addition: &MediaItem) -> Option<&str> {
    match addition.r#type.as_str() {
        "Series" => Some(addition.id.as_str()),
        "Episode" | "Season" => filled(addition.series_id.as_ref()),
        _ => None,
    }
}

/// Les cartes de la rangée, d'après les ajouts du plus récent au plus ancien :
/// `cards` au plus. Un groupe ouvert continue de recevoir ses épisodes ; une
/// fois la rangée pleine, seuls les dossiers encore vides en reçoivent.
pub fn plan_latest_cards(scanned: &[MediaItem], cards: usize, keep_empty_folders: bool) -> Vec<LatestCard> {
    let mut slots: Vec<Slot<'_>> = Vec::new();
    let mut full = false;
    for addition in scanned {
        if addition.id.is_empty() {
            continue;
        }
        let series_id = series_of(addition);
        let open = series_id.and_then(|id| {
            slots
                .iter_mut()
                .find(|slot| matches!(slot, Slot::Series { series_id, .. } if *series_id == id))
        });
        if let Some(open) = open {
            if (!full || open.is_empty_folder())
                && let Slot::Series { members, .. } = open
            {
                members.push(addition);
            }
            continue;
        }
        let counted = if keep_empty_folders {
            slots.len()
        } else {
            slots.iter().filter(|slot| !slot.is_empty_folder()).count()
        };
        if full || counted >= cards {
            full = true;
            if keep_empty_folders {
                break;
            }
            continue;
        }
        slots.push(match series_id {
            Some(series_id) => Slot::Series {
                series_id,
                members: vec![addition],
            },
            None => Slot::Item(&addition.id),
        });
    }
    slots
        .iter()
        .filter(|slot| keep_empty_folders || !slot.is_empty_folder())
        .take(cards)
        .map(to_card)
        .collect()
}

fn created_at(member: &MediaItem) -> Option<i64> {
    member.date_created.as_deref().and_then(parse_iso_ms)
}

/// Les dossiers (série, saison) arrivés avec le dernier ajout du groupe.
fn fresh_folders<'a>(members: &[&'a MediaItem]) -> Vec<&'a MediaItem> {
    let Some(latest) = members.first().and_then(|member| created_at(member)) else {
        return Vec::new();
    };
    members
        .iter()
        .copied()
        .filter(|member| matches!(member.r#type.as_str(), "Series" | "Season"))
        .filter(|member| created_at(member).is_some_and(|at| latest - at <= FRESH_FOLDER_WINDOW_MS))
        .collect()
}

fn to_card(slot: &Slot<'_>) -> LatestCard {
    let (series_id, members) = match slot {
        Slot::Item(id) => return LatestCard::Item { id: (*id).to_owned() },
        Slot::Series { series_id, members } => (*series_id, members),
    };
    let episodes: Vec<&MediaItem> = members.iter().copied().filter(|m| m.r#type == "Episode").collect();
    let fresh = fresh_folders(members);
    // Un seul épisode, aucun dossier nouveau : il garde sa propre carte.
    if episodes.len() == 1 && fresh.is_empty() {
        return LatestCard::Item {
            id: episodes[0].id.clone(),
        };
    }
    LatestCard::Series {
        series_id: series_id.to_owned(),
        additions: describe(members, &episodes, &fresh),
    }
}

fn describe(members: &[&MediaItem], episodes: &[&MediaItem], fresh: &[&MediaItem]) -> LatestAdditions {
    let seasons = members.iter().filter(|member| member.r#type == "Season");
    let anchor = members
        .iter()
        .find(|m| matches!(m.r#type.as_str(), "Episode" | "Season"));
    let (anchor_season_id, anchor_season_number) = match anchor {
        Some(season) if season.r#type == "Season" => (Some(season.id.clone()), season.index_number),
        Some(episode) => (episode.season_id.clone(), episode.parent_index_number),
        None => (None, None),
    };
    let season_numbers: BTreeSet<i32> = episodes
        .iter()
        .filter_map(|episode| episode.parent_index_number)
        .chain(seasons.filter_map(|season| season.index_number))
        .collect();
    let new_season_numbers: BTreeSet<i32> = fresh
        .iter()
        .filter(|member| member.r#type == "Season")
        .filter_map(|season| season.index_number)
        .filter(|number| *number > 0)
        .collect();
    LatestAdditions {
        episode_count: episodes.len() as i32,
        season_numbers: season_numbers.into_iter().collect(),
        new_season_numbers: new_season_numbers.into_iter().collect(),
        new_series: fresh.iter().any(|member| member.r#type == "Series"),
        latest_date: members.first().and_then(|member| member.date_created.clone()),
        latest_season_id: anchor_season_id,
        latest_season_number: anchor_season_number,
    }
}

/// Les identifiants à lire en détail pour dessiner les cartes, dans l'ordre.
pub fn latest_card_ids(plan: &[LatestCard]) -> Vec<String> {
    plan.iter()
        .map(|card| match card {
            LatestCard::Item { id } => id.clone(),
            LatestCard::Series { series_id, .. } => series_id.clone(),
        })
        .collect()
}

/// Les cartes, une fois leurs titres lus : une série regroupée porte ce
/// qu'elle apporte (`LatestAdditions`, et `RecentlyAddedCount` s'il y a des
/// épisodes). Un titre que Jellyfin n'a pas rendu n'a pas de carte.
pub fn assemble_latest_items(plan: &[LatestCard], details: &[MediaItem]) -> Vec<MediaItem> {
    // Un identifiant en double garde le DERNIER titre rendu (`Map.set`).
    let detail_of = |id: &str| details.iter().rev().find(|item| !item.id.is_empty() && item.id == id);
    plan.iter()
        .filter_map(|card| match card {
            LatestCard::Item { id } => detail_of(id).cloned(),
            LatestCard::Series { series_id, additions } => detail_of(series_id).map(|series| MediaItem {
                recently_added_count: if additions.episode_count > 0 {
                    Some(additions.episode_count)
                } else {
                    series.recently_added_count
                },
                latest_additions: Some(additions.clone()),
                ..series.clone()
            }),
        })
        .collect()
}
