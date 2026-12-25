//! Les MARQUES du compte sur un titre TMDB qu'une vue montre — les gestes d'app `title` qui
//! écrivent : NOTER, MA LISTE, J'AIME. Aucune route d'extension : ce sont celles du serveur
//! Tentacle, les mêmes que toute carte de l'app.
//!
//! - **Noter** : le moteur de notes (`/api/ratings`, par clé TMDB — `library::detail::personal`).
//! - **Ma liste** et **j'aime** : un titre DÉJÀ dans la bibliothèque du compte y entre tout de
//!   suite (le geste de la carte, `UserData`) ; un titre absent est mis de côté et le sera « à son
//!   arrivée » (`/api/watchlist/tmdb`, `/api/likes/tmdb` : `listed` / `favorited` / `pending`).
//!
//! Un geste BASCULE : ce qu'il doit faire se lit au moment du clic — la liste des titres mis de
//! côté, puis, pour un titre présent, ce que Jellyfin dit de lui — jamais sur un état que la vue
//! aurait gardé. Une vue peut dire le sens elle-même (`on`) quand elle le connaît.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::title::resolve_title;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::titles::{ParsedTitleKey, TitleMediaType, parse_title_key};
use crate::host::HttpMethod;
use crate::library::account::watchlist_fate::in_watchlist;
use crate::library::detail::personal::{PersonalIdentity, RatingMediaType, delete_rating, my_ratings, rate_item};
use crate::library::live::gesture::tell_list;
use crate::library::remote::account::UserList;
use crate::library::remote::fetch::Remote;

/// Ce qu'un geste de marque bascule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewMarkKind")]
pub enum MarkKind {
    Watchlist,
    Like,
}

impl MarkKind {
    /// La liste du compte où cette marque range un titre.
    fn list(self) -> UserList {
        match self {
            Self::Watchlist => UserList::Watchlist,
            Self::Like => UserList::Favorites,
        }
    }

    /// La racine des routes du serveur pour cette marque.
    fn root(self) -> &'static str {
        match self {
            Self::Watchlist => "/api/watchlist",
            Self::Like => "/api/likes",
        }
    }
}

/// Ce qu'un geste de marque a fait.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewMarkOutcome")]
pub struct MarkOutcome {
    /// La marque est posée (vrai) ou retirée (faux).
    pub on: bool,
    /// Posée « à l'arrivée » : le titre n'est pas (encore) dans la bibliothèque.
    pub pending: bool,
}

/// La note du compte sur un titre (1 à 10), s'il en a une.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewTitleScore")]
pub struct TitleScore {
    pub score: Option<f64>,
}

fn key_of(title: &str) -> Result<ParsedTitleKey, Refusal> {
    parse_title_key(title).ok_or(Refusal("title_invalid"))
}

fn rating_identity(key: &ParsedTitleKey) -> PersonalIdentity {
    PersonalIdentity {
        media_type: match key.media_type {
            TitleMediaType::Movie => RatingMediaType::Movie,
            TitleMediaType::Tv => RatingMediaType::Series,
        },
        // Un identifiant TMDB tient dans un flottant sans rien perdre.
        #[allow(clippy::cast_precision_loss)]
        tmdb_id: key.tmdb_id as f64,
        season_number: None,
        episode_number: None,
    }
}

/// La note du compte sur ce titre (la note du TITRE : ni saison, ni épisode).
pub async fn score_of(context: &CoreContext, title: &str) -> Result<TitleScore, Refusal> {
    let key = key_of(title)?;
    let identity = rating_identity(&key);
    let score = my_ratings(context)
        .await?
        .into_iter()
        .find(|entry| {
            entry.media_type == identity.media_type
                && entry.tmdb_id == identity.tmdb_id
                && entry.season_number == 0.0
                && entry.episode_number == 0.0
        })
        .map(|entry| entry.score);
    Ok(TitleScore { score })
}

/// Pose la note du compte (1 à 10), ou la retire (`None`).
pub async fn rate(context: &CoreContext, title: &str, score: Option<f64>) -> Result<TitleScore, Refusal> {
    let key = key_of(title)?;
    let identity = rating_identity(&key);
    match score {
        Some(score) => {
            // La fiche du titre s'il est en bibliothèque : la note y paraît aussitôt.
            let item_id = resolve_title(context, title)
                .await
                .ok()
                .and_then(|target| target.item_id);
            let entry = rate_item(context, &identity, score, item_id).await?;
            Ok(TitleScore {
                score: Some(entry.score),
            })
        }
        None => {
            delete_rating(context, &identity).await?;
            Ok(TitleScore { score: None })
        }
    }
}

/// Les titres mis de côté pour cette marque (« tv:1399 », « movie:603 »).
async fn pending(context: &CoreContext, kind: MarkKind) -> Result<Vec<String>, Refusal> {
    let list: Value = context.tentacle()?.get(&format!("{}/pending", kind.root())).await?;
    Ok(list
        .as_array()
        .map(|keys| keys.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default())
}

/// La marque est-elle posée MAINTENANT ? Mise de côté, ou posée sur le titre de la bibliothèque.
async fn is_on(context: &CoreContext, title: &str, kind: MarkKind) -> Result<bool, Refusal> {
    if pending(context, kind).await?.iter().any(|key| key == title) {
        return Ok(true);
    }
    let Some(item_id) = resolve_title(context, title).await?.item_id else {
        return Ok(false);
    };
    let remote = Remote::open(context)?;
    let item = crate::library::remote::detail::item(&remote, &item_id).await?;
    Ok(match kind {
        MarkKind::Watchlist => in_watchlist(&item),
        MarkKind::Like => item.user_data.as_ref().and_then(|data| data.is_favorite) == Some(true),
    })
}

/// Bascule Ma liste ou « j'aime » d'un titre TMDB ; `on` : le sens voulu quand l'appelant le
/// connaît, sinon il est lu (ce que le compte a posé à cet instant).
pub async fn toggle(
    context: &CoreContext,
    title: &str,
    kind: MarkKind,
    on: Option<bool>,
) -> Result<MarkOutcome, Refusal> {
    let key = key_of(title)?;
    let on = match on {
        Some(on) => on,
        None => !is_on(context, title, kind).await?,
    };
    let server = context.tentacle()?;
    let media_type = key.media_type.as_str();
    if !on {
        let path = format!("{}/tmdb/{media_type}/{}", kind.root(), key.tmdb_id);
        let request = server.request(HttpMethod::Delete, &path, &[]);
        server.send(request, &format!("{}/tmdb", kind.root())).await?;
        tell_list(context, kind.list());
        return Ok(MarkOutcome {
            on: false,
            pending: false,
        });
    }
    let path = format!("{}/tmdb", kind.root());
    let body = json!({ "mediaType": media_type, "tmdbId": key.tmdb_id });
    let request = server.request(HttpMethod::Put, &path, &[]).json(&body);
    let response = server.send(request, &path).await?;
    let state = response
        .json()
        .and_then(|value: Value| value.get("state").and_then(Value::as_str).map(str::to_owned));
    // Un titre mis de côté ne passe pas par Jellyfin : personne d'autre ne dirait aux écrans que la liste a changé.
    tell_list(context, kind.list());
    Ok(MarkOutcome {
        on: true,
        pending: state.as_deref() == Some("pending"),
    })
}
