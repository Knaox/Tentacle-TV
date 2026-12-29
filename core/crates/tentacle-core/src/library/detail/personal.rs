//! LA NOTE PERSONNELLE d'un compte — dans les deux modes (décision 16,
//! tranchée le 13/11 : en direct, gardée CHEZ JELLYFIN).
//!
//! - Avec un serveur Tentacle : ses routes `/api/ratings` (`GET` la liste,
//!   `PUT` une note, `DELETE /item?…` un retrait), comme aujourd'hui
//!   (`packages/api-client/src/hooks/useRatings.ts`). Le serveur la recopie
//!   chez TMDB.
//! - En direct : un document des PRÉFÉRENCES DU COMPTE
//!   (`accounts::write_pref_document`, rangé chez Jellyfin sous
//!   `tentacle.personal-ratings`) : la note suit le compte sur ses appareils
//!   directs. Rien ne part chez TMDB (aucune clé dans un client) : l'entrée dit
//!   `syncStatus: "disabled"`.
//!
//! La forme d'une entrée est celle du serveur (`UserRatingEntry`) : un client
//! ne voit pas la différence. Relié ensuite à un serveur, le serveur l'emporte
//! et rien n'est recopié (N5).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::accounts::prefs::{PrefDocument, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::iso_date::js_to_iso_string;
use crate::host::HttpMethod;
use crate::library::features::PERSONAL_RATING;
use crate::session::{Provider, TentacleError};

/// Le document des notes, en direct seulement (le serveur garde les siennes).
pub const RATINGS_DOCUMENT: PrefDocument = PrefDocument {
    name: "personal-ratings",
    server_path: "/api/ratings",
};

/// Au plus autant de notes gardées en direct (les plus anciennes s'en vont d'abord).
pub const RATINGS_MAX: usize = 2_000;

/// Une note hors de 1..=10, une clé TMDB qui n'en est pas une.
pub const REFUSAL_RATING_INVALID: &str = "library_rating_invalid";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PersonalRatingMediaType")]
pub enum RatingMediaType {
    Movie,
    Series,
    Episode,
}

/// L'identité d'un titre notable — la clé canonique (mediaType, tmdbId).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PersonalRatingIdentity")]
pub struct PersonalIdentity {
    pub media_type: RatingMediaType,
    pub tmdb_id: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub season_number: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub episode_number: Option<f64>,
}

/// Une note du compte, à la forme du serveur.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PersonalRatingEntry")]
pub struct RatingEntry {
    pub id: String,
    pub media_type: RatingMediaType,
    pub tmdb_id: f64,
    pub jellyfin_item_id: Option<String>,
    pub season_number: f64,
    pub episode_number: f64,
    /// 1..10 (1 = une demi-étoile).
    pub score: f64,
    /// `pending`, `synced`, `failed`, `disabled`, `delete_pending` (serveur) ; en direct, `disabled`.
    pub sync_status: String,
    pub updated_at: String,
}

fn whole(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0
}

/// La clé d'une note : « movie:603:0:0 » (saison et épisode normalisés à 0).
pub fn personal_key(identity: &PersonalIdentity) -> String {
    let wire = match identity.media_type {
        RatingMediaType::Movie => "movie",
        RatingMediaType::Series => "series",
        RatingMediaType::Episode => "episode",
    };
    format!(
        "{wire}:{}:{}:{}",
        identity.tmdb_id,
        identity.season_number.unwrap_or(0.0),
        identity.episode_number.unwrap_or(0.0)
    )
}

fn entry_key(entry: &RatingEntry) -> String {
    personal_key(&PersonalIdentity {
        media_type: entry.media_type,
        tmdb_id: entry.tmdb_id,
        season_number: Some(entry.season_number),
        episode_number: Some(entry.episode_number),
    })
}

/// Les règles du serveur (`identitySchema`, `score` de 1 à 10, entiers).
pub fn check_identity(identity: &PersonalIdentity) -> Result<(), Refusal> {
    let positive = whole(identity.tmdb_id) && identity.tmdb_id > 0.0;
    let index_ok = |value: Option<f64>| value.is_none_or(|value| whole(value) && value >= 0.0);
    if positive && index_ok(identity.season_number) && index_ok(identity.episode_number) {
        Ok(())
    } else {
        Err(Refusal(REFUSAL_RATING_INVALID))
    }
}

fn check_score(score: f64) -> Result<(), Refusal> {
    if whole(score) && (1.0..=10.0).contains(&score) {
        Ok(())
    } else {
        Err(Refusal(REFUSAL_RATING_INVALID))
    }
}

/// Les notes lues dans le document (`{ "ratings": [...] }`) ; une entrée illisible est sautée.
pub fn read_entries(document: Option<&Value>) -> Vec<RatingEntry> {
    document
        .and_then(|value| value.get("ratings"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| serde_json::from_value(row.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Le document après la pose d'une note : la plus récente EN TÊTE (l'ordre du
/// serveur, `updatedAt` décroissant), sans doublon, borné.
pub fn with_entry(entries: &[RatingEntry], entry: &RatingEntry) -> Value {
    let key = entry_key(entry);
    let mut next = vec![entry.clone()];
    next.extend(entries.iter().filter(|row| entry_key(row) != key).cloned());
    next.truncate(RATINGS_MAX);
    json!({ "ratings": next })
}

/// Le document après le retrait d'une note.
pub fn without_entry(entries: &[RatingEntry], identity: &PersonalIdentity) -> Value {
    let key = personal_key(identity);
    let rest: Vec<&RatingEntry> = entries.iter().filter(|row| entry_key(row) != key).collect();
    json!({ "ratings": rest })
}

fn provider(context: &CoreContext) -> Result<Provider, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    context
        .capabilities
        .provider_of(&PERSONAL_RATING, context)
        .ok_or(Refusal("unavailable"))
}

async fn direct_entries(context: &CoreContext) -> Result<Vec<RatingEntry>, Refusal> {
    Ok(read_entries(
        read_pref_document(context, &RATINGS_DOCUMENT).await?.as_ref(),
    ))
}

/// Toutes les notes du compte (au plus un millier côté serveur).
pub async fn my_ratings(context: &CoreContext) -> Result<Vec<RatingEntry>, Refusal> {
    match provider(context)? {
        Provider::Tentacle => Ok(context.tentacle()?.get::<Vec<RatingEntry>>("/api/ratings").await?),
        _ => direct_entries(context).await,
    }
}

/// Une note sur dix, en étoiles entières : une étoile vaut deux points. PUR.
pub fn stars_of(score: Option<f64>) -> u32 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let stars = (score.unwrap_or(0.0).clamp(0.0, 10.0) / 2.0).ceil() as u32;
    stars
}

/// Note en étoiles (1 à 5) ; aucune retire la note. Rend les étoiles posées.
pub async fn rate_stars(
    context: &CoreContext,
    identity: &PersonalIdentity,
    stars: u32,
    jellyfin_item_id: Option<String>,
) -> Result<u32, Refusal> {
    let stars = stars.min(5);
    if stars == 0 {
        delete_rating(context, identity).await?;
    } else {
        rate_item(context, identity, f64::from(stars * 2), jellyfin_item_id).await?;
    }
    Ok(stars)
}

/// Pose ou remplace une note ; rend la note gardée.
pub async fn rate_item(
    context: &CoreContext,
    identity: &PersonalIdentity,
    score: f64,
    jellyfin_item_id: Option<String>,
) -> Result<RatingEntry, Refusal> {
    check_identity(identity)?;
    check_score(score)?;
    let item_id = jellyfin_item_id.filter(|id| !id.is_empty() && id.len() <= 64);
    match provider(context)? {
        Provider::Tentacle => {
            let server = context.tentacle()?;
            let mut body = serde_json::to_value(identity).map_err(|_| Refusal("invalid_intent"))?;
            body["score"] = json!(score);
            body["jellyfinItemId"] = json!(item_id);
            let request = server.request(HttpMethod::Put, "/api/ratings", &[]).json(&body);
            let response = server.send(request, "/api/ratings").await?;
            let value = response.json().ok_or(TentacleError::Unreadable)?;
            Ok(serde_json::from_value(value).map_err(|_| TentacleError::Unreadable)?)
        }
        _ => {
            let entries = direct_entries(context).await?;
            let key = personal_key(identity);
            let entry = RatingEntry {
                id: format!("local-{key}"),
                media_type: identity.media_type,
                tmdb_id: identity.tmdb_id,
                jellyfin_item_id: item_id,
                season_number: identity.season_number.unwrap_or(0.0),
                episode_number: identity.episode_number.unwrap_or(0.0),
                score,
                sync_status: "disabled".to_owned(),
                updated_at: js_to_iso_string(context.now_ms()).unwrap_or_default(),
            };
            write_pref_document(context, &RATINGS_DOCUMENT, &with_entry(&entries, &entry)).await?;
            Ok(entry)
        }
    }
}

/// Retire une note (rien à retirer n'est pas une erreur).
pub async fn delete_rating(context: &CoreContext, identity: &PersonalIdentity) -> Result<(), Refusal> {
    check_identity(identity)?;
    match provider(context)? {
        Provider::Tentacle => {
            let server = context.tentacle()?;
            let (tmdb, season, episode) = (
                identity.tmdb_id.to_string(),
                identity.season_number.unwrap_or(0.0).to_string(),
                identity.episode_number.unwrap_or(0.0).to_string(),
            );
            let media = personal_key(identity);
            let media = media.split(':').next().unwrap_or("movie");
            let query = [
                ("mediaType", media),
                ("tmdbId", tmdb.as_str()),
                ("seasonNumber", season.as_str()),
                ("episodeNumber", episode.as_str()),
            ];
            let request = server.request(HttpMethod::Delete, "/api/ratings/item", &query);
            server.send(request, "/api/ratings/item").await?;
            Ok(())
        }
        _ => {
            let entries = direct_entries(context).await?;
            if entries.iter().any(|row| entry_key(row) == personal_key(identity)) {
                write_pref_document(context, &RATINGS_DOCUMENT, &without_entry(&entries, identity)).await?;
            }
            Ok(())
        }
    }
}
