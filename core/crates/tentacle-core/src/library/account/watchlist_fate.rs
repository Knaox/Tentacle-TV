//! CE QUE DEVIENT UN TITRE VU DE MA LISTE (D-50, décision de Damien du 23/11) — règle pure, la
//! même pour le bureau, le mobile et la TV, avec serveur comme en direct.
//!
//! - Un FILM vu (lecture menée au bout, ou « vu » posé à la main) sort de Ma liste.
//! - Une SÉRIE dont tous les épisodes DISPONIBLES (hors spéciaux, saison 0, et hors épisodes
//!   manquants) sont vus sort de Ma liste ; il faut au moins un épisode régulier pour en juger.
//! - Une série à qui il reste UN SEUL épisode se montre par CET épisode (rangée de l'accueil et
//!   page Ma liste) ; à plusieurs, la série reste, et sa fiche dit ce qui reste.
//!
//! L'ancien web ne retirait qu'après une lecture menée au bout, jamais sur un « vu » posé à la
//! main (`watchlistEffects.ts`) : écart voulu, demandé par Damien. Le reste de l'ancienne règle
//! tient : un titre déjà vu qu'on AJOUTE à Ma liste repart de zéro (`watched_on_add`), sans quoi
//! il en ressortirait aussitôt.

use crate::jellyfin::models::MediaItem;

/// Au-delà de ce nombre d'épisodes non vus (Jellyfin y compte les SPÉCIAUX), une série a
/// forcément plusieurs épisodes réguliers devant elle : on ne lit pas ses épisodes. En deçà, on
/// les lit pour trancher (mesuré au banc : `UnplayedItemCount` 4 pour 3 épisodes et un spécial).
pub const EPISODE_CHECK_MAX_UNPLAYED: i32 = 4;

/// Le sort d'un titre de Ma liste.
#[derive(Clone, Debug, PartialEq)]
pub enum WatchlistFate {
    /// Il reste dans Ma liste, tel quel.
    Keep,
    /// Vu : il sort de Ma liste.
    Retire,
    /// Une série à qui il ne reste que cet épisode : la carte le montre, lui.
    ShowEpisode(Box<MediaItem>),
}

fn played(item: &MediaItem) -> bool {
    item.user_data.as_ref().and_then(|data| data.played) == Some(true)
}

/// Le titre est-il dans Ma liste (`UserData.Likes`) ?
pub fn in_watchlist(item: &MediaItem) -> bool {
    item.user_data.as_ref().and_then(|data| data.likes) == Some(true)
}

/// Le sort d'un FILM (ou de tout titre qui n'est pas une série) : vu, il sort.
pub fn title_fate(item: &MediaItem) -> WatchlistFate {
    if played(item) {
        WatchlistFate::Retire
    } else {
        WatchlistFate::Keep
    }
}

/// Faut-il lire les épisodes d'une série de Ma liste pour connaître son sort ? Oui si Jellyfin
/// la dit vue, ou s'il lui reste peu d'épisodes non vus (spéciaux compris).
pub fn series_needs_episodes(series: &MediaItem) -> bool {
    let data = series.user_data.as_ref();
    played(series)
        || data
            .and_then(|data| data.unplayed_item_count)
            .is_some_and(|left| left <= EPISODE_CHECK_MAX_UNPLAYED)
}

/// Un épisode RÉGULIER : hors saison 0 (les spéciaux ne comptent pas, comme la fiche).
pub fn is_regular_episode(episode: &MediaItem) -> bool {
    episode.parent_index_number != Some(0)
}

/// Le sort d'une série d'après ses épisodes DISPONIBLES (manquants déjà écartés par la requête),
/// dans l'ordre de la série.
pub fn series_fate(episodes: &[MediaItem]) -> WatchlistFate {
    let regular: Vec<&MediaItem> = episodes.iter().filter(|episode| is_regular_episode(episode)).collect();
    if regular.is_empty() {
        return WatchlistFate::Keep;
    }
    let mut left = regular.into_iter().filter(|episode| !played(episode));
    match (left.next(), left.next()) {
        (None, _) => WatchlistFate::Retire,
        (Some(only), None) => WatchlistFate::ShowEpisode(Box::new(only.clone())),
        _ => WatchlistFate::Keep,
    }
}

/// À l'AJOUT dans Ma liste : un titre déjà vu en entier repart de zéro (« vu » retiré) — sinon la
/// règle l'en ferait ressortir aussitôt. Un film : son `Played` ; une série : ses épisodes.
pub fn watched_on_add(item: &MediaItem, episodes: Option<&[MediaItem]>) -> bool {
    match (item.r#type.as_str(), episodes) {
        ("Series", Some(episodes)) => series_fate(episodes) == WatchlistFate::Retire,
        ("Series", None) => false,
        _ => played(item),
    }
}

/// Une clé de ce que Jellyfin dit d'une série dans la liste : tant qu'elle ne change pas, le
/// sort déjà calculé tient (ni épisode vu, ni épisode arrivé).
pub fn series_signature(series: &MediaItem) -> String {
    let data = series.user_data.as_ref();
    format!(
        "{}|{:?}|{:?}|{}",
        series.id,
        data.and_then(|data| data.unplayed_item_count),
        data.and_then(|data| data.played),
        data.and_then(|data| data.last_played_date.clone()).unwrap_or_default(),
    )
}

#[cfg(test)]
#[path = "watchlist_fate_tests.rs"]
mod tests;
