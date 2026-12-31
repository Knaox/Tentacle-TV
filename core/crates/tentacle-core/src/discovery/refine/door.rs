//! Ce que la porte rend d'« Affiner » (`discovery.*`) : l'état de la séance
//! après des actions (`deck`), et ses échanges avec le serveur Tentacle — le
//! lot suivant, un verdict, une annulation, le verso d'une carte —, ses routes
//! `/api/swipe*` telles qu'aujourd'hui. Sans serveur, la pile du cœur, tirée de la
//! bibliothèque Jellyfin (`direct_door`) : `discovery.refine` a les deux fournisseurs.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::deck::{SwipeAction, SwipeDeck, SwipeVerdict, exclude_keys, reduce_deck, wants_more};
use crate::context::CoreContext;
use crate::discovery::features::REFINE;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::Provider;

/// Taille d'un lot.
pub const REFINE_BATCH: f64 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoverySwipeMediaType")]
pub enum SwipeMediaType {
    Movie,
    Tv,
}

impl SwipeMediaType {
    fn wire(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Tv => "tv",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRefineIntent")]
pub enum RefineIntent {
    /// L'état de la séance après ces actions, pas à pas.
    RefineReduce {
        #[serde(default)]
        #[ts(optional = nullable)]
        state: Option<SwipeDeck>,
        actions: Vec<SwipeAction>,
    },
    /// Le lot suivant (`SwipeDeckResponse`), sans ce que la séance connaît déjà.
    RefineDeck {
        lang: String,
        #[serde(default)]
        exclude: Vec<String>,
    },
    /// Un verdict sur une carte.
    RefineJudge {
        #[serde(rename = "mediaType")]
        media_type: SwipeMediaType,
        #[serde(rename = "tmdbId")]
        tmdb_id: f64,
        verdict: SwipeVerdict,
        /// Le titre de la bibliothèque (`jellyfinItemId`) : son cœur, en direct.
        #[serde(default, rename = "itemId")]
        #[ts(optional = nullable)]
        item_id: Option<String>,
    },
    /// Annule le verdict d'une carte.
    RefineUndo {
        #[serde(rename = "mediaType")]
        media_type: SwipeMediaType,
        #[serde(rename = "tmdbId")]
        tmdb_id: f64,
        #[serde(default, rename = "itemId")]
        #[ts(optional = nullable)]
        item_id: Option<String>,
    },
    /// Le verso d'une carte (`SwipeCardDetails`).
    RefineDetails {
        #[serde(rename = "mediaType")]
        media_type: SwipeMediaType,
        #[serde(rename = "tmdbId")]
        tmdb_id: f64,
        lang: String,
        #[serde(default, rename = "itemId")]
        #[ts(optional = nullable)]
        item_id: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoverySwipeStep")]
pub struct SwipeStep {
    pub state: SwipeDeck,
    /// Les clés à exclure du lot suivant.
    pub exclude: Vec<String>,
    /// La pile s'amenuise : le lot suivant se demande maintenant, elle ne s'arrête pas sous le doigt.
    pub refill: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRefineAnswer")]
pub enum RefineAnswer {
    RefineReduce(Vec<SwipeStep>),
    RefineDeck(#[ts(type = "unknown")] Value),
    RefineJudge(bool),
    RefineUndo(bool),
    RefineDetails(#[ts(type = "unknown")] Value),
}

fn server(context: &CoreContext) -> Result<crate::session::TentacleClient, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    match context.capabilities.provider_of(&REFINE, context) {
        Some(Provider::Tentacle) => Ok(context.tentacle()?),
        _ => Err(Refusal("unavailable")),
    }
}

/// Sans serveur Tentacle : la pile du cœur, tirée de la bibliothèque (`direct_door`).
fn direct(context: &CoreContext) -> bool {
    context.session.current().is_some()
        && context.capabilities.provider_of(&REFINE, context) == Some(Provider::Jellyfin)
}

/// La clé d'une carte (« movie:603 ») d'après sa nature et son identité TMDB.
fn card_key(media_type: SwipeMediaType, tmdb_id: f64) -> String {
    format!("{}:{tmdb_id}", media_type.wire())
}

/// La langue de la pile : `fr` ou `en` (le serveur n'en connaît pas d'autre).
fn lang_of(lang: &str) -> &'static str {
    if lang.starts_with("fr") { "fr" } else { "en" }
}

/// L'adresse de l'affiche de chaque carte (`posterUrl`, champ propre à Tentacle) :
/// la règle de « Pour vous » (`recoPosterUrl`) en `w500`, comme la pile de l'ancien web.
fn with_posters(context: &CoreContext, deck: &mut Value) {
    let Ok(jellyfin) = context.jellyfin() else { return };
    let image = |id: &str| {
        jellyfin.url(
            &format!("/Items/{id}/Images/Primary"),
            &[("maxHeight", "900"), ("quality", "85")],
        )
    };
    if let Some(cards) = deck.get_mut("cards").and_then(Value::as_array_mut) {
        for card in cards {
            let url = crate::discovery::reco_view::reco_poster_url_sized(card, image, "w500");
            if let (Some(object), Some(url)) = (card.as_object_mut(), url) {
                object.insert("posterUrl".to_owned(), Value::from(url));
            }
        }
    }
}

pub async fn handle(context: &CoreContext, intent: RefineIntent) -> Result<RefineAnswer, Refusal> {
    Ok(match intent {
        RefineIntent::RefineReduce { state, actions } => {
            let mut state = state.unwrap_or_default();
            RefineAnswer::RefineReduce(
                actions
                    .iter()
                    .map(|action| {
                        state = reduce_deck(&state, action);
                        SwipeStep {
                            exclude: exclude_keys(&state),
                            refill: wants_more(&state),
                            state: state.clone(),
                        }
                    })
                    .collect(),
            )
        }
        RefineIntent::RefineDeck { exclude, .. } if direct(context) => {
            let mut deck = super::direct_door::deck(context, &exclude, REFINE_BATCH as usize).await?;
            with_posters(context, &mut deck);
            RefineAnswer::RefineDeck(deck)
        }
        RefineIntent::RefineJudge {
            media_type,
            tmdb_id,
            verdict,
            item_id,
        } if direct(context) => {
            let key = card_key(media_type, tmdb_id);
            super::direct_door::judge(context, &key, item_id.as_deref(), verdict).await?;
            RefineAnswer::RefineJudge(true)
        }
        RefineIntent::RefineUndo {
            media_type,
            tmdb_id,
            item_id,
        } if direct(context) => {
            let key = card_key(media_type, tmdb_id);
            super::direct_door::undo(context, &key, item_id.as_deref()).await?;
            RefineAnswer::RefineUndo(true)
        }
        RefineIntent::RefineDetails { item_id, .. } if direct(context) => {
            RefineAnswer::RefineDetails(super::direct_door::details(context, item_id.as_deref()).await?)
        }
        RefineIntent::RefineDeck { lang, exclude } => {
            let (limit, exclude) = (REFINE_BATCH.to_string(), exclude.join(","));
            let query = [
                ("lang", lang_of(&lang)),
                ("limit", limit.as_str()),
                ("exclude", exclude.as_str()),
            ];
            let mut deck = server(context)?.get_with::<Value>("/api/swipe/deck", &query).await?;
            with_posters(context, &mut deck);
            RefineAnswer::RefineDeck(deck)
        }
        RefineIntent::RefineJudge {
            media_type,
            tmdb_id,
            verdict,
            ..
        } => {
            let server = server(context)?;
            let body = json!({ "mediaType": media_type.wire(), "tmdbId": tmdb_id, "verdict": verdict });
            let request = server.request(HttpMethod::Post, "/api/swipe", &[]).json(&body);
            server.send(request, "/api/swipe").await?;
            RefineAnswer::RefineJudge(true)
        }
        RefineIntent::RefineUndo {
            media_type, tmdb_id, ..
        } => {
            let server = server(context)?;
            let path = format!("/api/swipe/{}/{tmdb_id}", media_type.wire());
            let request = server.request(HttpMethod::Delete, &path, &[]);
            server.send(request, &path).await?;
            RefineAnswer::RefineUndo(true)
        }
        RefineIntent::RefineDetails {
            media_type,
            tmdb_id,
            lang,
            item_id,
        } => {
            let path = format!("/api/swipe/details/{}/{tmdb_id}", media_type.wire());
            let mut query = vec![("lang", lang_of(&lang).to_owned())];
            if let Some(item) = item_id.filter(|id| !id.is_empty()) {
                query.push(("itemId", item));
            }
            let query: Vec<(&str, &str)> = query.iter().map(|(k, v)| (*k, v.as_str())).collect();
            RefineAnswer::RefineDetails(server(context)?.get_with::<Value>(&path, &query).await?)
        }
    })
}
