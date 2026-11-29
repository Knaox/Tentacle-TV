//! « Pour vous », servi par qui le peut : le serveur Tentacle quand il y en a
//! un (sa page, relayée telle quelle), sinon le calcul du cœur à partir de
//! Jellyfin, avec le jeton du compte (`reco_direct`).
//!
//! En direct, cinq sortes de requêtes, toutes permises à un compte ordinaire
//! (relevées sur un Jellyfin 10.11.11 : `core/contract/jellyfin/
//! discovery_*.json`) : ce qu'il a aimé, les films qu'il a vus, ses séries
//! (`Filters=IsPlayed` ne rend PAS une série vue : le cœur lit
//! `UserData.Played`), les titres proches de chaque graine, les mieux notés
//! qu'il n'a pas vus. Ma liste (`Likes`) n'est jamais demandée : elle n'est
//! pas un goût.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::reco_compose::{PEOPLE_ROWS_MAX, compose_page};
use super::reco_direct::{
    BEST_LIMIT, DirectInputs, PersonTitles, SEED_MAX, SIMILAR_LIMIT, TASTE_LIMIT, is_played, seeds,
};
use super::reco_page::RecoPage;
use super::reco_people_direct;
use super::reco_query::reco_page_query;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::jellyfin::{JellyfinClient, JellyfinError};
use crate::watch_together::syncplay::time::format_utc_ms;

/// Les champs demandés pour chaque titre : son identité TMDB, ses genres.
const FIELDS: &str = "ProviderIds,Genres";
const TITLE_TYPES: &str = "Movie,Series";
/// Ce que les rangées « Avec {acteur} » peuvent coûter à la page, au plus.
const PEOPLE_BUDGET_MS: u64 = 1_500;

#[derive(Serialize, Deserialize)]
struct ItemsEnvelope {
    #[serde(rename = "Items", default)]
    items: Vec<MediaItem>,
}

/// Une liste de titres du compte : des types, un filtre (ou aucun), un tri, une borne.
struct AccountList<'a> {
    types: &'a str,
    filter: Option<&'a str>,
    sort_by: &'a str,
    limit: usize,
}

async fn account_titles(
    jellyfin: &JellyfinClient,
    user_id: &str,
    list: AccountList<'_>,
) -> Result<Vec<MediaItem>, JellyfinError> {
    let limit = list.limit.to_string();
    let mut query = vec![("Recursive", "true"), ("IncludeItemTypes", list.types)];
    if let Some(filter) = list.filter {
        query.push(("Filters", filter));
    }
    query.extend([
        ("SortBy", list.sort_by),
        ("SortOrder", "Descending"),
        ("Limit", limit.as_str()),
        ("Fields", FIELDS),
        ("EnableImages", "false"),
        ("EnableTotalRecordCount", "false"),
    ]);
    let envelope: ItemsEnvelope = jellyfin.get(&format!("/Users/{user_id}/Items"), &query).await?;
    Ok(envelope.items)
}

/// Les titres que Jellyfin juge proches d'un titre, le plus proche d'abord.
async fn similar_titles(
    jellyfin: &JellyfinClient,
    user_id: &str,
    item_id: &str,
) -> Result<Vec<MediaItem>, JellyfinError> {
    let limit = SIMILAR_LIMIT.to_string();
    let query = [("userId", user_id), ("limit", limit.as_str()), ("fields", FIELDS)];
    let envelope: ItemsEnvelope = jellyfin.get(&format!("/Items/{item_id}/Similar"), &query).await?;
    Ok(envelope.items)
}

/// Lit chez Jellyfin de quoi composer la page. Une graine qui n'existe plus
/// (404) est passée ; toute autre panne arrête la page — elle se redemande.
///
/// En DEUX vagues (D-32) : les quatre listes du compte de front (aucune ne dépend d'une autre),
/// puis les titres proches de chaque graine, de front eux aussi. En série, c'étaient dix
/// allers-retours (six `Similar` l'un après l'autre) avant la bannière d'un accueil en direct :
/// 1,1 s de plus au banc à 60 ms d'aller-retour. Les pannes se disent dans l'ordre d'avant.
pub async fn read_direct_inputs(context: &CoreContext) -> Result<DirectInputs, Refusal> {
    use super::reco_gate::join2;
    let jellyfin = context.jellyfin()?;
    let user_id = context.session.user_id().ok_or(Refusal("no_session"))?;
    let taste = |filter: &'static str, sort_by: &'static str| AccountList {
        types: TITLE_TYPES,
        filter: Some(filter),
        sort_by,
        limit: TASTE_LIMIT,
    };
    // Une série vue n'est pas rendue par `IsPlayed` : ses séries, et ce que `UserData.Played` en dit.
    let all_series = AccountList {
        types: "Series",
        filter: None,
        sort_by: "DatePlayed,SortName",
        limit: TASTE_LIMIT,
    };
    let unseen = AccountList {
        types: TITLE_TYPES,
        filter: Some("IsUnplayed"),
        sort_by: "CommunityRating,SortName",
        limit: BEST_LIMIT,
    };
    // Sur le tas : quatre lectures imbriquées sur la pile la débordaient (essais en debug).
    let ((loved, watched), (series, best)) = join2(
        Box::pin(join2(
            Box::pin(account_titles(
                &jellyfin,
                &user_id,
                taste("IsFavorite", "DatePlayed,SortName"),
            )),
            Box::pin(account_titles(&jellyfin, &user_id, taste("IsPlayed", "DatePlayed"))),
        )),
        Box::pin(join2(
            Box::pin(account_titles(&jellyfin, &user_id, all_series)),
            Box::pin(account_titles(&jellyfin, &user_id, unseen)),
        )),
    )
    .await;
    let (loved, mut watched, series) = (loved?, watched?, series?);
    watched.extend(series.into_iter().filter(is_played));

    let seeds: Vec<_> = seeds(&loved, &watched).into_iter().take(SEED_MAX).collect();
    let reads = seeds
        .iter()
        .map(|seed| {
            Box::pin(similar_titles(&jellyfin, &user_id, &seed.item_id))
                as std::pin::Pin<Box<dyn Future<Output = Result<Vec<MediaItem>, JellyfinError>> + '_>>
        })
        .collect();
    let mut similar = Vec::new();
    for (seed, answer) in seeds.iter().zip(crate::library::remote::fetch::join_all(reads).await) {
        match answer {
            Ok(list) => similar.push((seed.item_id.clone(), list)),
            Err(JellyfinError::NotFound) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(DirectInputs {
        loved,
        watched,
        similar,
        best: best?,
        dismissed: Vec::new(),
        people: Vec::new(),
    })
}

/// Les personnes aimées du compte (ses favoris parmi les personnes, chez Jellyfin) et, pour les
/// premières, leurs titres jamais vus — de front. Une panne : aucune rangée « Avec {acteur} ».
async fn people_titles(context: &CoreContext) -> Vec<PersonTitles> {
    let (Ok(jellyfin), Some(user_id)) = (context.jellyfin(), context.session.user_id()) else {
        return Vec::new();
    };
    let liked = reco_people_direct::liked(context).await.unwrap_or_default();
    let liked: Vec<_> = liked.into_iter().take(PEOPLE_ROWS_MAX).collect();
    let reads = liked
        .iter()
        .map(|person| {
            Box::pin(reco_people_direct::titles_with(&jellyfin, &user_id, person))
                as std::pin::Pin<Box<dyn Future<Output = Vec<MediaItem>> + '_>>
        })
        .collect();
    let titles = crate::library::remote::fetch::join_all(reads).await;
    liked
        .iter()
        .zip(titles)
        .map(|(person, titles)| PersonTitles {
            key: person.key,
            name: person.name.clone(),
            titles,
        })
        .collect()
}

/// La page calculée en direct. Les titres écartés et les personnes aimées se lisent de front avec le reste.
pub async fn direct_page(context: &CoreContext) -> Result<RecoPage, Refusal> {
    let ((inputs, dismissed), people) = super::reco_gate::join2(
        Box::pin(super::reco_gate::join2(
            Box::pin(read_direct_inputs(context)),
            // « Ne plus me proposer » en direct : les titres écartés par le compte ne reviennent pas.
            Box::pin(super::reco_dismiss::dismissed_keys(context)),
        )),
        // Bornée : une bibliothèque où Jellyfin tarde à lister ses personnes ne retient pas la page.
        Box::pin(async {
            let read = context.timers.timeout(PEOPLE_BUDGET_MS, people_titles(context));
            read.await.unwrap_or_default()
        }),
    )
    .await;
    let mut inputs = inputs?;
    inputs.dismissed = dismissed;
    inputs.people = people;
    Ok(compose_page(&inputs, format_utc_ms(context.now_ms() as f64)))
}

/// La page du serveur Tentacle, telle qu'il la sert (`GET /api/reco/page`).
pub async fn server_page(
    context: &CoreContext,
    providers: Option<&[f64]>,
    trending_now: bool,
    themed_rows: bool,
) -> Result<Value, Refusal> {
    let path = format!(
        "/api/reco/page{}",
        reco_page_query(providers, trending_now, themed_rows)
    );
    Ok(context.tentacle()?.get::<Value>(&path).await?)
}

/// `trendingHeadRequest.ts` : le bureau sait rendre la tête « Tendances actuelles » ; il la demande
/// quand le serveur déclare `reco.trending` et que la préférence du COMPTE `trendingNow` (document
/// `reco`, absente = allumée) n'est pas coupée. Sans la capacité, aucune lecture.
pub async fn trending_head_wanted(context: &CoreContext) -> bool {
    if context.capabilities.provider_of(&super::features::FOR_YOU, context) != Some(crate::session::Provider::Tentacle)
        || !context.capabilities.server_has("reco.trending")
    {
        return false;
    }
    let Some(document) = crate::accounts::prefs::account_pref_document("reco") else {
        return true;
    };
    let settings = crate::accounts::prefs::read_pref_document(context, document)
        .await
        .ok()
        .flatten()
        .unwrap_or(Value::Null);
    // Le serveur rend `{ stored, vigieAvailable, settings: { trendingNow, … } }`.
    let settings = settings
        .get("settings")
        .filter(|inner| inner.is_object())
        .unwrap_or(&settings);
    settings.get("trendingNow").and_then(Value::as_bool) != Some(false)
}
