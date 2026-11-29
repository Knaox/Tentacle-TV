//! LA MAQUETTE de banc de « À la une » (`TENTACLE_REF_RECO_SPOTLIGHT=1`) — la même que celle de la
//! référence (`REF_RECO_SPOTLIGHT=1`, `recette` : `parcourir/pour-vous-banniere`) : le banc n'a pas
//! de clé TMDB, donc pas de « Pour vous » ; la première rangée réelle tient lieu de « Pour vous »,
//! son premier titre est à la une. Hors de cette variable, rien : la une vient du moteur.
use tentacle_client::{RecoPageView, RecoSpotlight, RecoSpotlightItem};

/// Le fond Jellyfin d'un titre, d'après l'adresse de son affiche (même titre, image large).
fn backdrop_of(poster: &Option<String>) -> Option<String> {
    poster.as_ref().map(|url| {
        let base = url.split('?').next().unwrap_or(url);
        format!(
            "{}?maxWidth=1920&quality=85",
            base.replace("/Images/Primary", "/Images/Backdrop")
        )
    })
}

pub fn spotlight(view: &RecoPageView) -> Option<RecoSpotlight> {
    std::env::var_os("TENTACLE_REF_RECO_SPOTLIGHT")?;
    let row = view.rows.iter().find(|row| row.for_you && !row.items.is_empty())?;
    let choices = row
        .items
        .iter()
        .take(5)
        .map(|card| RecoSpotlightItem {
            key: card.key.clone(),
            title: card.title.clone(),
            media_type: "movie".to_owned(),
            year: card.year,
            jellyfin_item_id: card.jellyfin_item_id.clone(),
            vote_average: card.vote_average,
            backdrop_url: backdrop_of(&card.poster_url),
            halo_url: backdrop_of(&card.poster_url),
            thumb_url: backdrop_of(&card.poster_url),
            match_percent: None,
            reason: card.reason.clone(),
            why: card.why.clone(),
        })
        .collect();
    Some(RecoSpotlight { choices })
}
