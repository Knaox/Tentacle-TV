//! LA RECHERCHE dans la bibliothèque, par Jellyfin — celle du mode direct, et
//! le repli d'aujourd'hui face à un serveur sans moteur de recherche. Requête
//! et déroulé de `packages/api-client/src/hooks/useSearchItems.ts` : Jellyfin
//! cherche la saisie ; s'il ne rend rien, on relance sur son mot le plus long
//! et on reclasse sur la saisie complète (`search::text`).

use super::fetch::Remote;
use crate::jellyfin::JellyfinError;
use crate::jellyfin::models::MediaItem;
use crate::library::search::text::{fallback_term, rank_results};

/// En dessous de deux caractères, on ne cherche pas.
pub const SEARCH_MIN_LENGTH: usize = 2;

async fn search_term(remote: &Remote, term: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &remote.user_path("Items"),
            &[
                ("searchTerm", term),
                ("Recursive", "true"),
                ("IncludeItemTypes", "Movie,Series"),
                ("Limit", "24"),
                ("Fields", "Overview,PrimaryImageAspectRatio,MediaSources"),
                ("EnableImageTypes", "Primary,Backdrop"),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
}

/// Les films et les séries qui répondent à la saisie.
pub async fn search_items(remote: &Remote, query: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    if query.encode_utf16().count() < SEARCH_MIN_LENGTH {
        return Ok(Vec::new());
    }
    let direct = search_term(remote, query).await?;
    if !direct.is_empty() {
        return Ok(direct);
    }
    match fallback_term(query) {
        Some(term) => Ok(rank_results(&search_term(remote, &term).await?, query)),
        None => Ok(direct),
    }
}
