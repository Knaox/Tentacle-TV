//! LA FEUILLE D'UN TITRE ABSENT (appui long) : où en est sa demande et ce que l'extension offre, ses marques, sa
//! note — UNE réponse. Rien ici ne connaît une extension : ses mots et son offre arrivent tout faits.
//!
//! Une question en panne n'emporte pas la feuille : elle dit ce qu'on sait, et tait le geste qu'on ne sait pas.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::read::root;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::remote::titles::{title_states, titles_gate};
use crate::extensions::text::ExtBadge;
use crate::extensions::title_state::TitleRequestOffer;
use crate::extensions::titles::{TitleMediaType, parse_title_key};
use crate::host::sync::both;
use crate::library::detail::personal::{PersonalIdentity, RatingMediaType};
use crate::library::detail::title_sheet::{TitleRating, score_of};
use crate::library::features::PERSONAL_RATING;
use crate::library::remote::account::UserList;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryAbsentSheet")]
pub struct AbsentSheet {
    pub key: String,
    /// Où il en est (« Demandé »), dans les mots de l'extension.
    pub badge: Option<ExtBadge>,
    /// Le geste « demander » ; `null` : rien à demander, ou personne pour le prendre.
    pub request: Option<TitleRequestOffer>,
    /// Une série dont les saisons se choisissent sur place, plutôt que chez l'extension.
    pub picks_seasons: bool,
    pub overview: Option<String>,
    /// Mis de côté pour son arrivée ; `null` : ce serveur ne sait pas.
    pub watchlist: Option<bool>,
    pub favorite: Option<bool>,
    pub rating: Option<TitleRating>,
    /// Sa page publique, à partager.
    pub share_url: String,
}

/// Ce titre est-il parmi ceux que le compte a mis de côté ? Un serveur qui n'a pas la route : on ne sait pas.
async fn marked(context: &CoreContext, list: UserList, key: &str) -> Option<bool> {
    let path = format!("{}/pending", root(list));
    let keys: Vec<String> = context.tentacle().ok()?.get(&path).await.ok()?;
    Some(keys.iter().any(|kept| kept == key))
}

pub async fn absent_sheet(context: &CoreContext, key: &str, lang: &str) -> Result<AbsentSheet, Refusal> {
    let parsed = parse_title_key(key).ok_or(Refusal("title_invalid"))?;
    let series = parsed.media_type == TitleMediaType::Tv;
    let identity = PersonalIdentity {
        media_type: if series {
            RatingMediaType::Series
        } else {
            RatingMediaType::Movie
        },
        // Un identifiant TMDB tient dans un flottant sans rien perdre.
        #[allow(clippy::cast_precision_loss)]
        tmdb_id: parsed.tmdb_id as f64,
        season_number: None,
        episode_number: None,
    };
    let rateable = context.capabilities.provider_of(&PERSONAL_RATING, context).is_some();
    let keys = [key.to_owned()];
    let extension = both(title_states(context, &keys, lang), titles_gate(context));
    let marks = both(
        marked(context, UserList::Watchlist, key),
        marked(context, UserList::Favorites, key),
    );
    let score = score_of(context, rateable.then_some(&identity));
    let (((mut states, gate), (watchlist, favorite)), score) = both(both(extension, marks), score).await;
    let state = states.remove(key);
    let (badge, request, overview) =
        state.map_or((None, None, None), |state| (state.badge, state.request, state.overview));
    Ok(AbsentSheet {
        key: key.to_owned(),
        badge,
        request: request.filter(|_| gate.can_request),
        picks_seasons: series && gate.seasons,
        overview,
        watchlist,
        favorite,
        rating: rateable.then_some(TitleRating {
            stars: crate::library::detail::personal::stars_of(score),
            identity,
            score,
        }),
        share_url: format!(
            "https://www.themoviedb.org/{}/{}",
            if series { "tv" } else { "movie" },
            parsed.tmdb_id
        ),
    })
}
