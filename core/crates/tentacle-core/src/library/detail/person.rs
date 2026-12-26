//! LA PAGE D'UNE PERSONNE : sa fiche Jellyfin (photo, biographie, naissance)
//! et ses titres DANS la bibliothèque — `packages/api-client/src/hooks/usePerson.ts`.
//!
//! La filmographie se lit d'abord dans l'index du serveur Tentacle quand il y
//! en a un (`/api/search/person/:id` : le rôle de la personne sur chaque titre,
//! ce que le compte voit) ; s'il n'est pas prêt (une vingtaine de secondes après
//! le démarrage) ou ne connaît pas la personne, et en direct, Jellyfin répond
//! seul, sans les rôles. Hors bibliothèque, rien : Jellyfin ne rend pas les
//! crédits d'une personne (`Items/RemoteSearch/Person` ne les a pas).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::person_page::{
    FilmographyFacets, PersonFacets, PersonProfile, normalize_credit_role, person_facets, person_profile, today_of,
};
use super::view_images::{FicheCard, backdrop_url, fiche_cards};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::features::SEARCH;
use crate::library::remote::fetch::Remote;
use crate::library::search::shape::search_item_of;
use crate::session::Provider;
use crate::text::encode_uri_component;

const PERSON_FIELDS: &str = "Overview,ProviderIds,ProductionLocations,PremiereDate,EndDate,ExternalUrls";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryPersonFilmography")]
pub struct Filmography {
    /// `{ item, role }` : le titre (forme de l'index) et ce que la personne y a fait (`null` : inconnu).
    #[ts(type = "Array<{ item: unknown; role: string | null }>")]
    pub entries: Vec<Value>,
    pub total: f64,
    /// `index` (le serveur, avec les rôles) ou `jellyfin` (sans).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub source: crate::wire::FixedStr,
}

/// La personne telle que Jellyfin la connaît.
pub async fn person_details(context: &CoreContext, person_id: &str) -> Result<Value, Refusal> {
    let remote = Remote::open(context)?;
    let path = remote.user_path(&format!("Items/{person_id}"));
    let mut person: Value = remote.get(&path, &[("Fields", PERSON_FIELDS)]).await?;
    // L'adresse de sa photo, posée par le cœur (champ propre à Tentacle, jamais un jeton).
    let tag = person
        .pointer("/ImageTags/Primary")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if let Some(object) = person.as_object_mut() {
        let url = super::view_images::person_url(&remote, person_id, tag.as_deref());
        object.insert("imageUrl".to_owned(), url.map(Value::from).unwrap_or(Value::Null));
    }
    Ok(person)
}

/// Films, séries et collections seulement (la filmographie ne montre pas d'épisode).
fn titles_of(rows: &[Value]) -> Vec<Value> {
    rows.iter()
        .filter(|row| {
            matches!(
                row.get("Type").and_then(Value::as_str),
                Some("Movie" | "Series" | "BoxSet")
            )
        })
        .filter_map(search_item_of)
        .map(|item| json!({ "item": item, "role": null }))
        .collect()
}

async fn from_server(context: &CoreContext, person_id: &str, limit: &str) -> Option<Filmography> {
    let server = context.tentacle().ok()?;
    let path = format!("/api/search/person/{}", encode_uri_component(person_id));
    let page: Value = server.get_with(&path, &[("limit", limit)]).await.ok()?;
    let entries = page
        .get("items")?
        .as_array()?
        .iter()
        .map(|hit| json!({ "item": hit["item"], "role": hit.pointer("/match/role").cloned().unwrap_or(Value::Null) }))
        .collect();
    Some(Filmography {
        entries,
        total: page.get("total").and_then(Value::as_f64).unwrap_or(0.0),
        source: "index",
    })
}

async fn from_jellyfin(context: &CoreContext, person_id: &str, limit: &str) -> Result<Filmography, Refusal> {
    let remote = Remote::open(context)?;
    let query = [
        ("PersonIds", person_id),
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Series"),
        ("SortBy", "ProductionYear,SortName"),
        ("SortOrder", "Descending"),
        ("Limit", limit),
        ("Fields", "PrimaryImageAspectRatio,Genres"),
        ("EnableImageTypes", "Primary,Backdrop"),
        ("ImageTypeLimit", "1"),
        ("EnableUserData", "true"),
    ];
    let page: Value = remote.get(&remote.user_path("Items"), &query).await?;
    let rows = page.get("Items").and_then(Value::as_array).cloned().unwrap_or_default();
    let entries = titles_of(&rows);
    let total = page
        .get("TotalRecordCount")
        .and_then(Value::as_f64)
        .unwrap_or(entries.len() as f64);
    Ok(Filmography {
        entries,
        total,
        source: "jellyfin",
    })
}

/// Les titres de la bibliothèque où figure la personne, du plus récent au plus ancien.
pub async fn person_filmography(context: &CoreContext, person_id: &str, limit: usize) -> Result<Filmography, Refusal> {
    let limit = limit.to_string();
    if context.capabilities.provider_of(&SEARCH, context) == Some(Provider::Tentacle)
        && let Some(found) = from_server(context, person_id, &limit).await
    {
        return Ok(found);
    }
    from_jellyfin(context, person_id, &limit).await
}

/// LA PAGE d'une personne, prête à afficher : sa fiche Jellyfin, sa vie et sa biographie
/// (`person_page`), ce que sa filmographie contient, son décor et ses titres en cartes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryPersonView")]
pub struct PersonView {
    pub id: String,
    pub name: String,
    /// Son identifiant TMDB quand Jellyfin le connaît (`ProviderIds.Tmdb`) : ce que les extensions
    /// demandent pour sa filmographie hors bibliothèque (`usePersonPage`) ; `null` : inconnu.
    pub tmdb_id: Option<String>,
    pub image_url: Option<String>,
    pub profile: PersonProfile,
    pub facets: FilmographyFacets,
    /// Le décor de l'en-tête : celui de son titre le mieux noté ; `null` : aucun.
    pub backdrop_url: Option<String>,
    /// Ses titres dans la bibliothèque, du plus récent au plus ancien, chacun avec ce qu'elle y a fait.
    pub titles: Vec<PersonTitle>,
    /// Les mêmes racontés dans l'ordre d'une vie, par leur rang dans `titles` : du plus ancien au plus récent, ceux
    /// sans année à la fin.
    #[serde(default)]
    pub timeline: Vec<usize>,
    /// Combien la bibliothèque en compte (la page n'en montre que deux cents).
    pub total: f64,
}

/// Un titre de la filmographie : sa carte, et le rôle de la personne (`Actor`, `Director`… ;
/// `Other` : un rôle sans nom ; `null` : inconnu — Jellyfin seul ne le dit pas).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryPersonTitle")]
pub struct PersonTitle {
    pub card: FicheCard,
    pub role: Option<String>,
}

/// Du plus ancien au plus récent ; sans année, à la fin. PUR.
pub fn timeline(titles: &[PersonTitle]) -> Vec<usize> {
    let year = |rank: &usize| titles[*rank].card.year.unwrap_or(f64::MAX);
    let mut ranks: Vec<usize> = (0..titles.len()).collect();
    ranks.sort_by(|a, b| year(a).total_cmp(&year(b)));
    ranks
}

/// La page d'une personne. « Aujourd'hui » (l'âge d'un vivant) est le jour UTC de l'horloge du cœur.
pub async fn person_view(context: &CoreContext, person_id: &str) -> Result<PersonView, Refusal> {
    let details = person_details(context, person_id).await?;
    let film = person_filmography(context, person_id, 200).await?;
    let remote = Remote::open(context)?;
    let today = today_of(context.now_ms() as f64);
    let PersonFacets { facets, backdrop_id } = person_facets(&film.entries);
    let items: Vec<Value> = film.entries.iter().map(|entry| entry["item"].clone()).collect();
    let backdrop_url = backdrop_id.and_then(|id| {
        items
            .iter()
            .find(|item| item.get("Id").and_then(Value::as_str) == Some(id.as_str()))
            .and_then(|item| backdrop_url(&remote, item))
    });
    let text = |key: &str| details.get(key).and_then(Value::as_str).map(str::to_owned);
    let titles: Vec<PersonTitle> = film
        .entries
        .iter()
        .filter_map(|entry| {
            let card = fiche_cards(&remote, std::slice::from_ref(&entry["item"]), false).pop()?;
            let role = normalize_credit_role(entry.get("role")).map(str::to_owned);
            Some(PersonTitle { card, role })
        })
        .collect();
    Ok(PersonView {
        id: person_id.to_owned(),
        name: text("Name").unwrap_or_default(),
        tmdb_id: details
            .pointer("/ProviderIds/Tmdb")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(str::to_owned),
        image_url: text("imageUrl"),
        profile: person_profile(&details, today),
        facets,
        backdrop_url,
        timeline: timeline(&titles),
        titles,
        total: film.total,
    })
}
