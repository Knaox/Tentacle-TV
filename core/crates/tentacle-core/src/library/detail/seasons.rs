//! La SAISON qu'une fiche de série ouvre. Portage à l'identique de
//! `packages/shared/src/utils/seasonSelection.ts`.
//!
//! Dans l'ordre : la saison DEMANDÉE (une carte des « Derniers ajouts »), puis
//! celle de l'épisode à reprendre, sinon la première saison régulière. Tant
//! que l'état de visionnage n'a pas répondu, une saison PROVISOIRE, devinée
//! d'après ce que les saisons disent d'elles-mêmes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::watch_state::NextEpisodeResult;
use crate::jellyfin::models::MediaItem;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SeasonSelection {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub season_id: Option<String>,
    /// La saison de l'épisode à reprendre, si elle est connue.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub current_season_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub provisional_season_id: Option<String>,
}

pub struct SeasonSelectionInput<'a> {
    pub seasons: Option<&'a [MediaItem]>,
    pub preferred_season_id: Option<&'a str>,
    pub watch_state: Option<&'a NextEpisodeResult>,
    pub watch_pending: bool,
    /// Tant que l'état de visionnage manque, montrer la saison provisoire.
    pub provisional: bool,
}

fn is_regular(season: &MediaItem) -> bool {
    season.index_number.unwrap_or(0) > 0
}

pub fn resolve_season_selection(input: &SeasonSelectionInput<'_>) -> SeasonSelection {
    let Some(seasons) = input.seasons.filter(|seasons| !seasons.is_empty()) else {
        return SeasonSelection::default();
    };
    let known = |id: Option<&str>| {
        id.filter(|id| !id.is_empty() && seasons.iter().any(|season| season.id == *id))
            .map(str::to_owned)
    };
    let resume_season_id = match input.watch_state {
        Some(
            NextEpisodeResult::Start { episode }
            | NextEpisodeResult::Continue { episode, .. }
            | NextEpisodeResult::Next { episode },
        ) => episode.season_id.as_deref(),
        _ => None,
    };
    let current_season_id = known(resume_season_id);
    let first_regular = seasons.iter().find(|season| is_regular(season)).unwrap_or(&seasons[0]);
    let provisional_season_id =
        Some(guess_resume_season(seasons, first_regular).unwrap_or_else(|| first_regular.id.clone()));
    let season_id = if let Some(preferred) = known(input.preferred_season_id) {
        Some(preferred)
    } else if input.watch_pending {
        input.provisional.then(|| provisional_season_id.clone()).flatten()
    } else if current_season_id.is_some() {
        current_season_id.clone()
    } else {
        Some(first_regular.id.clone())
    };
    SeasonSelection {
        season_id,
        current_season_id,
        provisional_season_id,
    }
}

/// Depuis la dernière saison régulière, la première « touchée » : entamée,
/// c'est elle ; vue en entier, c'est la suivante (ou la première).
fn guess_resume_season(seasons: &[MediaItem], first_regular: &MediaItem) -> Option<String> {
    let regular: Vec<&MediaItem> = seasons.iter().filter(|season| is_regular(season)).collect();
    let played = |season: &MediaItem| season.user_data.as_ref().and_then(|data| data.played) == Some(true);
    let touched = |season: &MediaItem| {
        played(season)
            || season
                .user_data
                .as_ref()
                .and_then(|data| data.played_percentage)
                .unwrap_or(0.0)
                > 0.0
    };
    let at = regular.iter().rposition(|season| touched(season))?;
    if !played(regular[at]) {
        return Some(regular[at].id.clone());
    }
    Some(regular.get(at + 1).copied().unwrap_or(first_regular).id.clone())
}

/// Les saisons voisines à préparer : la suivante, puis la précédente.
pub fn adjacent_season_ids(seasons: Option<&[MediaItem]>, season_id: Option<&str>) -> Vec<String> {
    let (Some(seasons), Some(season_id)) = (seasons, season_id.filter(|id| !id.is_empty())) else {
        return Vec::new();
    };
    let Some(index) = seasons.iter().position(|season| season.id == season_id) else {
        return Vec::new();
    };
    [
        seasons.get(index + 1),
        index.checked_sub(1).and_then(|before| seasons.get(before)),
    ]
    .into_iter()
    .flatten()
    .map(|season| season.id.clone())
    .filter(|id| !id.is_empty())
    .collect()
}
