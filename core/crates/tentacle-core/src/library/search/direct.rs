//! LA RECHERCHE de l'écran « Rechercher », dans les deux modes — ce que
//! `useTentacleSearch.ts` (api-client) faisait en TypeScript :
//!
//! - avec un serveur Tentacle : son moteur (`/api/search*` : index en mémoire,
//!   fautes de frappe, personnes, genres, studios), relayé TEL QUEL ;
//! - en direct : Jellyfin, avec le jeton du compte — titres par leur nom
//!   (repli sur le mot le plus long, reclassé sur la saisie entière), et, à la
//!   différence d'avant, les PERSONNES, GENRES et STUDIOS dont le nom répond
//!   (Jellyfin les cherche lui-même), les genres de la barre vide, le parcours
//!   d'une personne, d'un genre ou d'un studio.
//!
//! La forme est celle du serveur (`shape`) : l'écran ne voit pas la différence.

use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::shape::{Facets, direct_discover, direct_search_response, hits_of, person_hit, search_item_of};
use super::text::{fallback_term, rank_results};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::features::SEARCH;
use crate::library::remote::fetch::{Remote, join_all};
use crate::session::Provider;

/// Ce que la vignette d'un résultat lit d'un titre.
const CARD_FIELDS: &str = "PrimaryImageAspectRatio,Genres,ProviderIds,OriginalTitle";

/// Ce qu'on parcourt : une personne, un genre, un studio.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "LibrarySearchBrowseTarget")]
pub enum BrowseTarget {
    Person { id: String },
    Genre { name: String },
    Studio { name: String },
}

/// Le serveur (`true`) ou Jellyfin (`false`) répond-il ?
fn served_by_server(context: &CoreContext) -> Result<bool, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    match context.capabilities.provider_of(&SEARCH, context) {
        Some(Provider::Tentacle) => Ok(true),
        Some(_) => Ok(false),
        None => Err(Refusal("unavailable")),
    }
}

async fn relay(context: &CoreContext, path: &str, query: &[(&str, &str)]) -> Result<Value, Refusal> {
    Ok(context.tentacle()?.get_with::<Value>(path, query).await?)
}

/// Les titres de Jellyfin (`/Users/<id>/Items?Recursive=true…`), en JSON brut.
async fn items(remote: &Remote, filter: &[(&str, &str)]) -> Result<(Vec<Value>, Option<f64>), Refusal> {
    let mut query = vec![
        ("Recursive", "true"),
        ("Fields", CARD_FIELDS),
        ("EnableImageTypes", "Primary,Backdrop"),
        ("ImageTypeLimit", "1"),
        ("EnableUserData", "true"),
    ];
    query.extend_from_slice(filter);
    let page: Value = remote.get(&remote.user_path("Items"), &query).await?;
    let rows = page.get("Items").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok((rows, page.get("TotalRecordCount").and_then(Value::as_f64)))
}

/// Une liste `{ Items }` d'une route de facettes ; une panne ne coûte que la facette.
async fn facet_list(remote: &Remote, path: &str, term: &str, limit: &str) -> Vec<Value> {
    let query = [
        ("searchTerm", term),
        ("userId", remote.user_id.as_str()),
        ("Limit", limit),
        ("IncludeItemTypes", "Movie,Series"),
        ("Recursive", "true"),
        ("Fields", "ItemCounts"),
    ];
    let page: Result<Value, _> = remote.get(path, &query).await;
    page.ok()
        .and_then(|page| page.get("Items").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}

/// Reclassement du repli : la règle des titres, sur leur forme de Jellyfin.
fn ranked(rows: Vec<Value>, query: &str) -> Vec<Value> {
    let typed: Vec<MediaItem> = rows
        .iter()
        .filter_map(|row| serde_json::from_value(row.clone()).ok())
        .collect();
    let order: Vec<String> = rank_results(&typed, query).into_iter().map(|item| item.id).collect();
    let mut rows = rows;
    rows.sort_by_key(|row| {
        let id = row.get("Id").and_then(Value::as_str).unwrap_or("");
        order.iter().position(|known| known == id).unwrap_or(usize::MAX)
    });
    rows
}

async fn direct_search(context: &CoreContext, query: &str, limit: usize) -> Result<Value, Refusal> {
    let started = context.now_ms();
    let remote = Remote::open(context)?;
    let wide = (limit * 3).min(100).to_string();
    let facet_limit = limit.to_string();
    let titles = |term: String| {
        let (remote, wide) = (&remote, wide.clone());
        async move {
            let filter = [
                ("searchTerm", term.as_str()),
                ("IncludeItemTypes", "Movie,Series,BoxSet"),
                ("Limit", wide.as_str()),
            ];
            items(remote, &filter).await.map(|(rows, _)| rows)
        }
    };
    type Facet<'a> = Pin<Box<dyn std::future::Future<Output = Vec<Value>> + 'a>>;
    let facets: Vec<Facet> = vec![
        Box::pin(facet_list(&remote, "/Persons", query, &facet_limit)),
        Box::pin(super::direct_facets::facet_hits(&remote, "/Genres", query, limit)),
        Box::pin(super::direct_facets::facet_hits(&remote, "/Studios", query, limit)),
    ];
    let (found, mut facets) = futures_join(titles(query.to_owned()), join_all(facets)).await;
    let mut found = found?;
    if found.is_empty()
        && let Some(term) = fallback_term(query)
    {
        found = ranked(titles(term).await?, query);
    }
    // F-26 : après ce que Jellyfin trouve à la lettre, les titres qui répondent à une faute près.
    if found.len() < limit {
        let room = limit - found.len();
        let ids = super::title_index::tolerant_ids_for(context, &remote, query, &found, room).await;
        if !ids.is_empty() {
            let joined = ids.join(",");
            let rows = items(&remote, &[("Ids", joined.as_str())]).await;
            found.extend(super::title_index::in_order(
                rows.map(|(rows, _)| rows).unwrap_or_default(),
                &ids,
            ));
        }
    }
    let studios = facets.pop().unwrap_or_default();
    let genres = facets.pop().unwrap_or_default();
    let people = facets.pop().unwrap_or_default();
    let count = people.len() as f64;
    // Les titres de chaque personne trouvée, de front (F-22 : « 0 titre » pour toutes, avant).
    type Count<'a> = Pin<Box<dyn std::future::Future<Output = f64> + 'a>>;
    let counts: Vec<Count> = people
        .iter()
        .map(|person| Box::pin(super::direct_facets::person_title_count(&remote, person)) as Count)
        .collect();
    let titles_of = join_all(counts).await;
    let facets = Facets {
        people: people
            .iter()
            .zip(titles_of)
            .enumerate()
            .filter_map(|(index, (person, titles))| person_hit(person, titles, count - index as f64))
            .collect(),
        // Déjà comptés par la règle du serveur (`direct_facets`).
        genres,
        studios,
    };
    let took = (context.now_ms() - started) as f64;
    Ok(direct_search_response(query, &found, facets, limit, took))
}

/// `Promise.all` de deux demandes de types différents.
async fn futures_join<A, B>(
    a: impl std::future::Future<Output = A>,
    b: impl std::future::Future<Output = B>,
) -> (A, B) {
    let mut a = Box::pin(a);
    let mut b = Box::pin(b);
    let (mut left, mut right) = (None, None);
    std::future::poll_fn(|cx| {
        if left.is_none()
            && let std::task::Poll::Ready(value) = a.as_mut().poll(cx)
        {
            left = Some(value);
        }
        if right.is_none()
            && let std::task::Poll::Ready(value) = b.as_mut().poll(cx)
        {
            right = Some(value);
        }
        if left.is_some() && right.is_some() {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await;
    (left.expect("prêt"), right.expect("prêt"))
}

/// Titres, personnes, genres et studios d'une saisie (`SearchResponse`).
pub async fn search(context: &CoreContext, query: &str, limit: usize) -> Result<Value, Refusal> {
    let query = crate::text::js_trim(query);
    let limit_text = limit.to_string();
    if served_by_server(context)? {
        return relay(context, "/api/search", &[("q", query), ("limit", &limit_text)]).await;
    }
    direct_search(context, query, limit).await
}

/// Les épisodes d'une saisie (`SearchEpisodesResponse`).
pub async fn search_episodes(context: &CoreContext, query: &str, limit: usize) -> Result<Value, Refusal> {
    let query = crate::text::js_trim(query);
    let limit_text = limit.to_string();
    if served_by_server(context)? {
        return relay(context, "/api/search/episodes", &[("q", query), ("limit", &limit_text)]).await;
    }
    let remote = Remote::open(context)?;
    let filter = [
        ("searchTerm", query),
        ("IncludeItemTypes", "Episode"),
        ("Limit", limit_text.as_str()),
    ];
    let (rows, _) = items(&remote, &filter).await?;
    let episodes: Vec<Value> = rows.iter().filter_map(search_item_of).collect();
    Ok(serde_json::json!({ "query": query, "episodes": episodes }))
}

/// Une filmographie, un genre ou un studio (`SearchBrowseResponse`).
pub async fn search_browse(context: &CoreContext, target: &BrowseTarget, limit: usize) -> Result<Value, Refusal> {
    let limit_text = limit.to_string();
    if served_by_server(context)? {
        let (path, name) = match target {
            BrowseTarget::Person { id } => (
                format!("/api/search/person/{}", crate::text::encode_uri_component(id)),
                None,
            ),
            BrowseTarget::Genre { name } => ("/api/search/genre".to_owned(), Some(name.as_str())),
            BrowseTarget::Studio { name } => ("/api/search/studio".to_owned(), Some(name.as_str())),
        };
        let mut query = vec![("limit", limit_text.as_str())];
        if let Some(name) = name {
            query.insert(0, ("name", name));
        }
        return relay(context, &path, &query).await;
    }
    let remote = Remote::open(context)?;
    let (key, value) = match target {
        BrowseTarget::Person { id } => ("PersonIds", id.as_str()),
        BrowseTarget::Genre { name } => ("Genres", name.as_str()),
        BrowseTarget::Studio { name } => ("Studios", name.as_str()),
    };
    let filter = [
        (key, value),
        ("IncludeItemTypes", "Movie,Series"),
        ("SortBy", "ProductionYear,SortName"),
        ("SortOrder", "Descending"),
        ("Limit", limit_text.as_str()),
    ];
    let (rows, total) = items(&remote, &filter).await?;
    let hits = hits_of(&rows);
    let total = total.unwrap_or(hits.len() as f64);
    let person = match target {
        BrowseTarget::Person { id } => remote
            .get::<Value>(&remote.user_path(&format!("Items/{id}")), &[])
            .await
            .ok()
            .and_then(|person| person_hit(&person, total, 0.0)),
        _ => None,
    };
    let name_of = |wanted| match target {
        BrowseTarget::Genre { name } if wanted => Some(name.clone()),
        BrowseTarget::Studio { name } if !wanted => Some(name.clone()),
        _ => None,
    };
    Ok(serde_json::json!({
        "person": person,
        "genre": name_of(true),
        "studio": name_of(false),
        "items": hits,
        "total": total,
    }))
}

/// Les genres à proposer quand la barre est vide (`SearchDiscoverResponse`).
pub async fn search_discover(context: &CoreContext) -> Result<Value, Refusal> {
    if served_by_server(context)? {
        return relay(context, "/api/search/discover", &[]).await;
    }
    let remote = Remote::open(context)?;
    let query = [
        ("userId", remote.user_id.as_str()),
        ("IncludeItemTypes", "Movie,Series"),
        ("Recursive", "true"),
        ("Fields", "ItemCounts"),
    ];
    let page: Value = remote.get("/Genres", &query).await?;
    let genres = page.get("Items").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(direct_discover(&genres))
}
