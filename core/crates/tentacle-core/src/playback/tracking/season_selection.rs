//! Quelle saison afficher à l'ouverture d'une liste d'épisodes, et laquelle
//! marquer comme « en cours » — la même règle sur toutes les plateformes.
//!
//! Portage à l'identique de `utils/seasonSelection.ts` (shared). Le défaut
//! qu'elle corrige : la saison se choisissait UNE fois, dès l'arrivée des
//! saisons. L'état de visionnage, qui lit toute la série, arrive après sur une
//! longue série ; la liste restait sur la première saison du serveur — souvent
//! « Spéciaux ». Pendant cette attente, la saison PRESSENTIE sert de réponse :
//! le meilleur pari d'après les compteurs que Jellyfin sert avec les saisons,
//! calqué sur la règle de l'épisode suivant (le successeur de la dernière
//! lecture, pas le premier trou). Avec `provisional: false`, l'attente ne
//! montre rien (téléviseur : une liste qui changerait sous le focus le perdrait).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::items::TrackingItem;
use super::watch_state::TrackingNextEpisodeResult;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct SeasonSelectionInput {
    pub seasons: Option<Vec<TrackingItem>>,
    /// Saison imposée par l'appelant : celle de l'épisode ouvert, ou du lecteur.
    pub preferred_season_id: Option<String>,
    /// L'état de visionnage de la série, quand la liste le suit (fiche série).
    pub watch_state: Option<TrackingNextEpisodeResult>,
    /// L'état de visionnage est attendu et pas encore arrivé.
    pub watch_pending: Option<bool>,
    /// Pendant l'attente, montrer la saison pressentie (vrai par défaut).
    pub provisional: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct TrackingSeasonSelection {
    /// La saison à afficher — absente pendant l'attente si `provisional` est faux.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season_id: Option<String>,
    /// La saison de l'épisode à reprendre ou à commencer : sa pastille est marquée.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_season_id: Option<String>,
    /// Le meilleur pari pendant l'attente — à afficher, ou au moins à précharger.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provisional_season_id: Option<String>,
}

/// Les spéciaux (saison 0) ne sont pas un début de série.
fn is_regular(season: &TrackingItem) -> bool {
    season.index_number.unwrap_or(0.0) > 0.0
}

fn owned_id(season: &TrackingItem) -> Option<String> {
    season.id_or_none().map(str::to_owned)
}

pub fn resolve_season_selection(input: &SeasonSelectionInput) -> TrackingSeasonSelection {
    let seasons = input.seasons.as_deref().unwrap_or_default();
    let Some(first) = seasons.first() else {
        return TrackingSeasonSelection::default();
    };
    // `!!id && seasons.some(…)` : une saison connue, d'identifiant non vide.
    let known = |id: Option<&str>| -> Option<String> {
        id.filter(|id| !id.is_empty() && seasons.iter().any(|season| season.id == *id))
            .map(str::to_owned)
    };

    let resume_season_id = match input.watch_state.as_ref() {
        Some(
            TrackingNextEpisodeResult::Start { episode }
            | TrackingNextEpisodeResult::Continue { episode, .. }
            | TrackingNextEpisodeResult::Next { episode },
        ) => episode.season_id.as_deref(),
        _ => None,
    };
    let current_season_id = known(resume_season_id);
    let first_regular = seasons.iter().find(|season| is_regular(season)).unwrap_or(first);
    let provisional_season_id = guess_resume_season(seasons, first_regular).or_else(|| owned_id(first_regular));
    let selection = |season_id: Option<String>| TrackingSeasonSelection {
        season_id,
        current_season_id: current_season_id.clone(),
        provisional_season_id: provisional_season_id.clone(),
    };

    if let Some(preferred) = known(input.preferred_season_id.as_deref()) {
        return selection(Some(preferred));
    }
    if input.watch_pending.unwrap_or(false) {
        let shown = input.provisional.unwrap_or(true);
        return selection(provisional_season_id.clone().filter(|_| shown));
    }
    if current_season_id.is_some() {
        return selection(current_season_id.clone());
    }
    // Série terminée, jamais ouverte ou état indisponible : la première VRAIE saison.
    selection(owned_id(first_regular))
}

/// La dernière saison entamée, ou la suivante si elle est finie — et la
/// première si c'était la dernière (série vue : même réponse que l'état
/// « terminée »). Rien si rien n'a été vu.
fn guess_resume_season(seasons: &[TrackingItem], first_regular: &TrackingItem) -> Option<String> {
    let regular: Vec<&TrackingItem> = seasons.iter().filter(|season| is_regular(season)).collect();
    let touched = |season: &TrackingItem| {
        let percentage = season.user_data.as_ref().and_then(|data| data.played_percentage);
        season.is_played() || percentage.unwrap_or(0.0) > 0.0
    };
    let index = regular.iter().rposition(|season| touched(season))?;
    if !regular[index].is_played() {
        return owned_id(regular[index]);
    }
    owned_id(regular.get(index + 1).copied().unwrap_or(first_regular))
}

/// Les saisons voisines d'une saison, dans l'ordre du serveur : ce qu'on
/// précharge pour qu'un changement de saison soit immédiat. La suivante
/// d'abord — c'est le sens où l'on avance dans une série.
pub fn adjacent_season_ids(seasons: Option<&[TrackingItem]>, season_id: Option<&str>) -> Vec<String> {
    let (Some(seasons), Some(season_id)) = (seasons, season_id.filter(|id| !id.is_empty())) else {
        return Vec::new();
    };
    let Some(index) = seasons.iter().position(|season| season.id == season_id) else {
        return Vec::new();
    };
    let before = index.checked_sub(1).and_then(|before| seasons.get(before));
    [seasons.get(index + 1), before]
        .into_iter()
        .flatten()
        .filter_map(owned_id)
        .collect()
}
