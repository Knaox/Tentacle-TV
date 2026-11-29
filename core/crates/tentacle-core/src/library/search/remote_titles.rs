//! LES TITRES HORS BIBLIOTHÈQUE, en direct — ce que TMDB connaît d'une saisie
//! et que la bibliothèque n'a pas, demandé à JELLYFIN (`Items/RemoteSearch/
//! Movie` et `/Series`, ouverts au jeton du compte : vérifié dans le source de
//! Jellyfin et enregistré, `core/contract/jellyfin/discovery_probe_remote_search_movie.json`).
//! Jamais une clé TMDB dans un client : Jellyfin fait la demande.
//!
//! Avec un serveur Tentacle, ce sont ses extensions qui le disent (contrat
//! `search`) : la fonction n'existe qu'en direct (`library.remoteTitles`).
//! Un titre hors bibliothèque se montre ; il ne se demande pas (les extensions de demande sont au serveur).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;
use crate::library::features::REMOTE_TITLES;
use crate::library::remote::fetch::Remote;

/// Au plus autant de titres par type.
pub const REMOTE_TITLES_MAX: usize = 12;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryRemoteTitle")]
pub struct RemoteTitle {
    /// `movie:19`, `tv:1399` — la clé des titres hors bibliothèque.
    pub key: String,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub media_type: crate::wire::FixedStr,
    pub tmdb_id: String,
    pub name: String,
    pub year: Option<f64>,
    pub overview: Option<String>,
    /// L'affiche, telle que Jellyfin la donne (chez TMDB).
    pub image_url: Option<String>,
}

fn text(value: &Value, field: &str) -> Option<String> {
    value
        .get(field)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Les résultats d'une recherche distante, réduits ; ceux que la bibliothèque a déjà sont écartés.
pub fn remote_titles_of(results: &[Value], media_type: &'static str, owned: &[String]) -> Vec<RemoteTitle> {
    let prefix = if media_type == "movie" { "movie" } else { "tv" };
    let mut seen = Vec::new();
    results
        .iter()
        .filter_map(|result| {
            let tmdb_id = result.pointer("/ProviderIds/Tmdb").and_then(Value::as_str)?.to_owned();
            let name = text(result, "Name")?;
            if owned.contains(&tmdb_id) || seen.contains(&tmdb_id) {
                return None;
            }
            seen.push(tmdb_id.clone());
            Some(RemoteTitle {
                key: format!("{prefix}:{tmdb_id}"),
                media_type,
                name,
                year: result.get("ProductionYear").and_then(Value::as_f64),
                overview: text(result, "Overview"),
                image_url: text(result, "ImageUrl").filter(|url| url.starts_with("https://")),
                tmdb_id,
            })
        })
        .take(REMOTE_TITLES_MAX)
        .collect()
}

async fn remote_search(remote: &Remote, kind: &str, query: &str) -> Vec<Value> {
    let body = json!({ "SearchInfo": { "Name": query }, "IncludeDisabledProviders": false });
    let request = JellyfinRequest::post(format!("/Items/RemoteSearch/{kind}")).json(&body);
    match remote.jellyfin.send(request).await {
        Ok(response) => response.json::<Vec<Value>>().unwrap_or_default(),
        // Une recherche distante refusée ou en panne ne coûte que ces titres-là.
        Err(_) => Vec::new(),
    }
}

/// Les clés TMDB des titres de la bibliothèque qui répondent à la saisie.
async fn owned_tmdb_ids(remote: &Remote, query: &str) -> Vec<String> {
    let page: Result<Value, _> = remote
        .get(
            &remote.user_path("Items"),
            &[
                ("searchTerm", query),
                ("Recursive", "true"),
                ("IncludeItemTypes", "Movie,Series"),
                ("Fields", "ProviderIds"),
                ("Limit", "100"),
            ],
        )
        .await;
    page.ok()
        .and_then(|page| page.get("Items").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|item| {
            item.pointer("/ProviderIds/Tmdb")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect()
}

/// Les films puis les séries que TMDB connaît pour cette saisie, hors bibliothèque.
pub async fn remote_titles(context: &CoreContext, query: &str) -> Result<Vec<RemoteTitle>, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    context
        .capabilities
        .provider_of(&REMOTE_TITLES, context)
        .ok_or(Refusal("unavailable"))?;
    let query = crate::text::js_trim(query);
    if query.encode_utf16().count() < 2 {
        return Ok(Vec::new());
    }
    let remote = Remote::open(context)?;
    let owned = owned_tmdb_ids(&remote, query).await;
    let mut titles = remote_titles_of(&remote_search(&remote, "Movie", query).await, "movie", &owned);
    titles.extend(remote_titles_of(
        &remote_search(&remote, "Series", query).await,
        "series",
        &owned,
    ));
    Ok(titles)
}
