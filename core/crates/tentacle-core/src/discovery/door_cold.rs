//! LE DÉMARRAGE À FROID de « Pour vous » (`discovery.*`) — `ColdStart.tsx`, `useColdStartTitles`,
//! `useRecoWarmup`, `coldStartAck.ts` : sous cinq signaux, une grille de titres de la bibliothèque à
//! aimer en un clic (le serveur la répartit par genre), puis la bascule VOLONTAIRE vers les rangées
//! (le profil se reconstruit derrière). La grille ne s'IMPOSE qu'une fois par compte et par appareil :
//! l'accusé (`tentacle_coldstart_ack`, les huit derniers comptes) se pose dès qu'elle est vue.
//! Les « j'aime » passent par les notes du compte (`library.rateItem`, 8/10).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HostError, HttpMethod};
use crate::library::cards::image_url::{ImageBox, image_url_boxed};
use crate::library::detail::personal::{
    PersonalIdentity, RatingEntry, RatingMediaType, delete_rating, my_ratings, personal_key, rate_item,
};
use crate::library::remote::fetch::Remote;

/// La clé de l'accusé (celle du web : une liste JSON d'identifiants de compte).
pub const COLD_START_ACK_KEY: &str = "tentacle_coldstart_ack";
const KEEP_MAX: usize = 8;
/// Un « j'aime » de la grille vaut 8/10 : signal franc, qui laisse 9 et 10 aux coups de cœur.
pub const COLD_START_LIKE_SCORE: f64 = 8.0;
/// Les signaux qu'il faut pour des recommandations personnalisées.
pub const COLD_START_TARGET: u32 = 5;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DiscoveryColdIntent {
    /// La grille du démarrage à froid (`GET /api/reco/coldstart`), chaque titre dit s'il est aimé
    /// (une note du compte le vise).
    RecoColdStart {},
    /// Aimer (8/10) ou ne plus aimer un titre de la grille.
    ColdStartLike { title: ColdStartTitle, liked: bool },
    /// La bascule : le profil se reconstruit en fond (`POST /api/reco/profile/rebuild`, 202).
    RecoWarmup {},
    /// La grille s'est-elle déjà imposée à ce compte, sur cet appareil ?
    ColdStartAcked {},
    /// Elle vient d'être VUE (« Plus tard » compte aussi).
    MarkColdStartAck {},
}

/// Un titre de la grille (`ColdStartTitle`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ColdStartTitle {
    pub jellyfin_item_id: String,
    pub name: String,
    #[serde(default)]
    pub year: Option<i64>,
    /// `movie` ou `tv`.
    pub media_type: String,
    pub tmdb_id: f64,
}

/// Un titre de la grille et s'il est déjà aimé.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ColdStartCard {
    pub title: ColdStartTitle,
    pub liked: bool,
    /// L'affiche, 540 de haut (`getImageUrl(…, "Primary", { height: 360 })` à l'échelle 1,5).
    pub poster_url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum DiscoveryColdAnswer {
    RecoColdStart(Vec<ColdStartCard>),
    ColdStartLike(bool),
    RecoWarmup(bool),
    ColdStartAcked(bool),
    MarkColdStartAck(bool),
}

/// Les comptes déjà passés par la grille ; une valeur illisible : aucun.
pub fn parse_acks(raw: Option<&str>) -> Vec<String> {
    raw.and_then(|raw| serde_json::from_str::<Value>(raw).ok())
        .and_then(|value| value.as_array().cloned())
        .map(|list| list.iter().filter_map(|id| id.as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

/// Le compte passe en tête, sans doublon ; on n'en garde que les huit derniers.
pub fn with_ack(acks: &[String], user_id: &str) -> Vec<String> {
    std::iter::once(user_id.to_owned())
        .chain(acks.iter().filter(|id| *id != user_id).cloned())
        .take(KEEP_MAX)
        .collect()
}

/// Les titres d'une réponse `{ items: […] }` ; un titre illisible est sauté.
pub fn cold_start_titles(body: &Value) -> Vec<ColdStartTitle> {
    body.get("items")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| serde_json::from_value(item.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// L'identité de note d'un titre de la grille (`identityOf` : `tv` → série).
pub fn identity_of(title: &ColdStartTitle) -> PersonalIdentity {
    PersonalIdentity {
        media_type: if title.media_type == "tv" {
            RatingMediaType::Series
        } else {
            RatingMediaType::Movie
        },
        tmdb_id: title.tmdb_id,
        season_number: None,
        episode_number: None,
    }
}

/// Chaque titre et s'il est aimé : une note du compte vise son identité.
pub fn cold_start_cards(titles: Vec<ColdStartTitle>, ratings: &[RatingEntry]) -> Vec<ColdStartCard> {
    let rated: std::collections::HashSet<String> = ratings
        .iter()
        .map(|entry| {
            personal_key(&PersonalIdentity {
                media_type: entry.media_type,
                tmdb_id: entry.tmdb_id,
                season_number: Some(entry.season_number),
                episode_number: Some(entry.episode_number),
            })
        })
        .collect();
    titles
        .into_iter()
        .map(|title| {
            let liked = rated.contains(&personal_key(&identity_of(&title)));
            ColdStartCard {
                title,
                liked,
                poster_url: None,
            }
        })
        .collect()
}

pub async fn handle(context: &CoreContext, intent: DiscoveryColdIntent) -> Result<DiscoveryColdAnswer, Refusal> {
    use DiscoveryColdAnswer as A;
    use DiscoveryColdIntent as I;
    let kept = &context.services.store;
    let host = |error: HostError| Refusal(error.code());
    Ok(match intent {
        I::RecoColdStart {} => {
            let body = context.tentacle()?.get::<Value>("/api/reco/coldstart").await?;
            // Les notes manquent : la grille reste, rien n'y paraît aimé.
            let ratings = my_ratings(context).await.unwrap_or_default();
            let mut cards = cold_start_cards(cold_start_titles(&body), &ratings);
            if let Ok(remote) = Remote::open(context) {
                for card in &mut cards {
                    let id = &card.title.jellyfin_item_id;
                    card.poster_url = Some(image_url_boxed(
                        &remote.jellyfin,
                        id,
                        "Primary",
                        ImageBox::height(540),
                        Some(85),
                        None,
                    ));
                }
            }
            A::RecoColdStart(cards)
        }
        I::ColdStartLike { title, liked } => {
            let identity = identity_of(&title);
            if liked {
                rate_item(context, &identity, COLD_START_LIKE_SCORE, Some(title.jellyfin_item_id)).await?;
            } else {
                delete_rating(context, &identity).await?;
            }
            A::ColdStartLike(liked)
        }
        // Sans corps, comme le web ; le serveur répond 202 et reconstruit en fond.
        I::RecoWarmup {} => {
            context
                .tentacle()?
                .write(HttpMethod::Post, "/api/reco/profile/rebuild", None::<&Value>)
                .await?;
            A::RecoWarmup(true)
        }
        I::ColdStartAcked {} => {
            let user_id = context.session.user_id().ok_or(Refusal("no_session"))?;
            let acks = parse_acks(kept.get(COLD_START_ACK_KEY).await.map_err(host)?.as_deref());
            A::ColdStartAcked(acks.contains(&user_id))
        }
        I::MarkColdStartAck {} => {
            let user_id = context.session.user_id().ok_or(Refusal("no_session"))?;
            let acks = parse_acks(kept.get(COLD_START_ACK_KEY).await.map_err(host)?.as_deref());
            let next = with_ack(&acks, &user_id);
            kept.set(COLD_START_ACK_KEY, &Value::from(next).to_string())
                .await
                .map_err(host)?;
            A::MarkColdStartAck(true)
        }
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_ack_keeps_the_last_eight_accounts_newest_first() {
        let acks: Vec<String> = (0..8).map(|n| format!("u{n}")).collect();
        let next = with_ack(&acks, "u5");
        assert_eq!(next[0], "u5");
        assert_eq!(next.len(), 8, "pas de doublon");
        let next = with_ack(&acks, "neuf");
        assert_eq!(next.first().map(String::as_str), Some("neuf"));
        assert!(!next.contains(&"u7".to_owned()), "le plus ancien part");
        assert_eq!(parse_acks(Some("pas du json")), Vec::<String>::new());
        assert_eq!(parse_acks(Some(r#"["a", 3, "b"]"#)), ["a", "b"]);
    }

    #[test]
    fn a_title_is_liked_when_a_rating_aims_at_it() {
        let titles = cold_start_titles(&json!({ "items": [
            { "jellyfinItemId": "j1", "name": "Film", "mediaType": "movie", "tmdbId": 10 },
            { "jellyfinItemId": "j2", "name": "Série", "mediaType": "tv", "tmdbId": 10 }
        ] }));
        let ratings: Vec<RatingEntry> = serde_json::from_value(json!([{
            "id": "r1", "mediaType": "series", "tmdbId": 10, "seasonNumber": 0, "episodeNumber": 0,
            "score": 8, "syncStatus": "synced", "updatedAt": "t"
        }]))
        .unwrap();
        let liked: Vec<bool> = cold_start_cards(titles, &ratings)
            .iter()
            .map(|card| card.liked)
            .collect();
        assert_eq!(
            liked,
            [false, true],
            "la note d'une série ne vaut pas pour le film du même numéro"
        );
    }

    #[test]
    fn the_grid_skips_an_unreadable_title() {
        let body = json!({ "items": [
            { "jellyfinItemId": "j1", "name": "Film", "year": 2001, "mediaType": "movie", "tmdbId": 10 },
            { "name": "sans identifiant" },
            { "jellyfinItemId": "j2", "name": "Série", "year": null, "mediaType": "tv", "tmdbId": 20 }
        ] });
        let titles = cold_start_titles(&body);
        let ids: Vec<&str> = titles.iter().map(|title| title.jellyfin_item_id.as_str()).collect();
        assert_eq!(ids, ["j1", "j2"]);
        assert_eq!(titles[1].year, None);
        assert!(cold_start_titles(&json!({})).is_empty());
    }
}
