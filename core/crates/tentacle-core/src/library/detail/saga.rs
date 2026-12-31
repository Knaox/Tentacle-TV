//! LA SAGA d'un film — `useSaga` (api-client), `sagaModel.ts` (shared) : le nom TMDB de la saga, ses volets
//! DE LA BIBLIOTHÈQUE dans l'ordre (rang, année, titre), « Cette fiche », « Reprendre » ou « À suivre », et le
//! résumé (« 8 films · 6 dans la bibliothèque · 2 vus »). `GET /api/sagas/:id` (serveur), puis les films relus
//! chez Jellyfin avec l'état « vu » du compte. Aucune rangée sous deux volets. Les volets ABSENTS viennent des
//! extensions qui savent les donner (`search.collection`, `saga_external.rs`), à leur rang (`saga_build.rs`).
#[path = "saga_build.rs"]
mod build;
#[path = "saga_external.rs"]
mod external;
#[path = "saga_parts.rs"]
mod parts;
#[cfg(test)]
#[path = "saga_tests.rs"]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::search_read::ExternalSearchItem;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::remote::fetch::Remote;
use crate::library::search::search_labels::SearchText;
use build::build_view;
pub use parts::SagaPart;

/// Ce que la fiche demande des films de la saga (`ITEM_FIELDS`).
const ITEM_FIELDS: &str = "Overview,PrimaryImageAspectRatio,ProviderIds,ParentId,MediaSources";

/// Ce que la petite ligne d'une carte dit de plus que l'année.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SagaCue")]
pub enum SagaCue {
    Current,
    Resume,
    UpNext,
}

/// Un volet de la bibliothèque, à son rang.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SagaEntryView")]
pub struct SagaEntry {
    pub item: MediaItem,
    /// Rang dans la saga (1 = le premier sorti) ; `null` sans TMDB.
    pub position: Option<u32>,
    pub cue: Option<SagaCue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SagaViewModel")]
pub struct SagaView {
    /// Nom TMDB localisé ; `null` : le titre générique (« De la même saga »).
    pub name: Option<String>,
    pub entries: Vec<SagaEntry>,
    /// Volets de la saga, sortis ou annoncés ; `null` sans TMDB.
    pub part_count: Option<u32>,
    pub in_library: u32,
    pub watched: u32,
    /// Les volets ABSENTS que les extensions savent donner, chacun à sa place dans l'ordre entier de
    /// la saga (`at`) ; vide sans extension qui les déclare (venu après).
    #[serde(default)]
    pub absent: Vec<SagaAbsentEntry>,
    /// Les mêmes et ceux de la bibliothèque, chacun à sa place, prêts à dessiner ; vide sans taille d'image demandée.
    #[serde(default)]
    pub parts: Vec<SagaPart>,
    /// « 8 films », « 2 vus » ; vide de même.
    #[serde(default)]
    pub count: Vec<SearchText>,
}

/// Un volet que la bibliothèque n'a pas, tel qu'une extension le rend (`SagaExternalEntry`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SagaAbsentEntryView")]
pub struct SagaAbsentEntry {
    /// `tmdb:<id>`, sinon `<extension>:<id>`.
    pub key: String,
    pub plugin_id: String,
    pub item: ExternalSearchItem,
    pub position: Option<u32>,
    /// « À suivre » : le prochain volet à voir est justement celui qui manque.
    pub cue: Option<SagaCue>,
    /// Sa place (à partir de 0) dans la saga entière, volets de la bibliothèque compris.
    pub at: u32,
}

/// Un volet selon TMDB.
#[derive(Clone)]
struct Part {
    tmdb_id: i64,
    release_date: Option<String>,
}

/// La réponse du serveur, relue champ par champ (`readSagaResponse`).
struct Response {
    name: Option<String>,
    parts: Option<Vec<Part>>,
    members: Vec<(String, Option<i64>)>,
}

fn is_item_id(id: &str) -> bool {
    (32..=36).contains(&id.len()) && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn read_response(body: &Value) -> Option<Response> {
    let members = body
        .get("members")?
        .as_array()?
        .iter()
        .filter_map(|member| {
            let id = member.get("itemId")?.as_str().filter(|id| is_item_id(id))?;
            let tmdb = member.get("tmdbId").and_then(Value::as_i64).filter(|id| *id > 0);
            Some((id.to_owned(), tmdb))
        })
        .collect();
    let saga = body
        .get("saga")
        .filter(|saga| saga.get("name").is_some_and(Value::is_string));
    let parts = saga.and_then(|saga| saga.get("parts")?.as_array()).map(|parts| {
        parts
            .iter()
            .filter(|part| part.get("title").is_some_and(Value::is_string))
            .filter_map(|part| {
                Some(Part {
                    tmdb_id: part.get("tmdbId")?.as_i64()?,
                    release_date: part.get("releaseDate").and_then(Value::as_str).map(str::to_owned),
                })
            })
            .collect()
    });
    Some(Response {
        name: saga.and_then(|saga| saga.get("name")?.as_str()).map(str::to_owned),
        parts,
        members,
    })
}

/// `sortSagaParts` : par date de sortie ; un volet sans date passe après, dans l'ordre de TMDB.
fn sorted_parts(mut parts: Vec<Part>) -> Vec<Part> {
    parts.sort_by(|a, b| match (&a.release_date, &b.release_date) {
        (Some(left), Some(right)) => left.cmp(right),
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    });
    parts
}

/// L'identifiant TMDB de la saga d'un FILM (`sagaCollectionIdOf`), clé sans casse, entier positif.
pub fn saga_collection_id(item: &Value) -> Option<i64> {
    if item.get("Type").and_then(Value::as_str) != Some("Movie") {
        return None;
    }
    provider_number(item.get("ProviderIds"), "TmdbCollection")
}

fn provider_number(ids: Option<&Value>, key: &str) -> Option<i64> {
    ids?.as_object()?.iter().find_map(|(name, value)| {
        let id: i64 = value.as_str()?.parse().ok()?;
        (name.eq_ignore_ascii_case(key) && id > 0).then_some(id)
    })
}

/// La saga d'un film de la fiche ; serveur d'avant, direct, saga illisible ou trop courte : `None`.
///
/// `lang` (deux lettres) : la langue des volets absents ; sans elle, aucune extension n'est interrogée.
pub async fn fiche_saga(
    context: &CoreContext,
    collection_id: i64,
    current_id: &str,
    lang: Option<&str>,
    sizes: Option<CardImageSizes>,
) -> Result<Option<SagaView>, Refusal> {
    // Sans serveur Tentacle (direct), pas de saga.
    let Ok(server) = context.tentacle() else {
        return Ok(None);
    };
    let Ok(body) = server.get::<Value>(&format!("/api/sagas/{collection_id}")).await else {
        return Ok(None);
    };
    let Some(response) = read_response(&body) else {
        return Ok(None);
    };
    // Un film seul de la saga dans la bibliothèque : la rangée n'existe que si une extension en donne d'autres.
    if response.members.is_empty() {
        return Ok(None);
    }
    let absent = match lang {
        Some(lang) => external::absent_parts(context, collection_id, lang).await,
        None => Vec::new(),
    };
    if response.members.len() < 2 && absent.is_empty() {
        return Ok(None);
    }
    let remote = Remote::open(context)?;
    let ids: Vec<&str> = response.members.iter().map(|(id, _)| id.as_str()).collect();
    let items = remote
        .items(
            &remote.user_path("Items"),
            &[
                ("Ids", &ids.join(",")),
                ("Fields", ITEM_FIELDS),
                ("EnableUserData", "true"),
            ],
        )
        .await
        .map_err(|error| Refusal(error.code()))?;
    let mut saga = build_view(&response, items, &absent, current_id);
    if let (Some(saga), Some(sizes)) = (saga.as_mut(), sizes) {
        parts::dress(context, &remote, saga, sizes).await;
    }
    Ok(saga)
}
