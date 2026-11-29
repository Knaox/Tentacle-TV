//! Le filtre « PLATEFORMES » d'une bibliothèque — `PlatformMenu` et `usePlatformFilter`
//! de l'ancien web : les familles de plateformes (`PLATFORMS` de shared `platforms.ts`, id
//! principal TMDB, nom de marque, studios Jellyfin associés), puis le filtre hybride :
//! un titre est gardé si l'un de ses STUDIOS est celui d'une plateforme choisie, ou si le
//! serveur Tentacle le dit disponible sur l'une d'elles (`POST /api/tmdb/check-platform`,
//! la même source que les extensions de demande). Sans serveur : les studios seuls.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::jellyfin::models::MediaItem;

/// Une plateforme proposée au menu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlatformOption {
    pub id: i64,
    pub name: String,
}

/// `(id principal, nom de marque, studios Jellyfin)` — l'ordre de `PLATFORM_FAMILIES`.
const PLATFORMS: [(i64, &str, &[&str]); 11] = [
    (8, "Netflix", &["Netflix"]),
    (337, "Disney+", &["Disney+", "Disney Plus", "Disney Television Studios"]),
    (119, "Amazon Prime Video", &["Amazon Studios", "Amazon Prime Video"]),
    (283, "Crunchyroll", &["Crunchyroll"]),
    (350, "Apple TV", &["Apple TV+", "Apple Studios", "Apple"]),
    (531, "Paramount+", &["Paramount+", "Paramount Plus"]),
    (1899, "HBO Max", &["Max", "HBO Max", "HBO"]),
    (415, "ADN", &["ADN"]),
    (685, "OCS", &["OCS"]),
    (381, "Canal+", &["Canal+", "Canal Plus"]),
    (234, "Arte", &["Arte", "ARTE"]),
];

/// Les plateformes du menu, dans leur ordre.
pub fn platform_options() -> Vec<PlatformOption> {
    PLATFORMS
        .iter()
        .map(|(id, name, _)| PlatformOption {
            id: *id,
            name: (*name).to_owned(),
        })
        .collect()
}

/// Les studios (en minuscules) des plateformes choisies.
fn chosen_studios(ids: &[i64]) -> Vec<String> {
    PLATFORMS
        .iter()
        .filter(|(id, ..)| ids.contains(id))
        .flat_map(|(_, _, studios)| studios.iter().map(|studio| studio.to_lowercase()))
        .collect()
}

/// Un de ses studios CONTIENT le nom d'un studio choisi (`includes`, comme l'ancien web).
pub fn studio_matches(item: &MediaItem, studios: &[String]) -> bool {
    item.studios.iter().flatten().any(|studio| {
        let name = studio.name.as_deref().unwrap_or("").to_lowercase();
        studios.iter().any(|wanted| name.contains(wanted.as_str()))
    })
}

fn tmdb_id_of(item: &MediaItem) -> Option<i64> {
    let ids = item.provider_ids.as_ref()?;
    ids.get("Tmdb")
        .and_then(|id| id.parse::<i64>().ok())
        .filter(|id| *id > 0)
}

/// Les titres TMDB que le serveur dit disponibles sur ces plateformes ; vide sans serveur.
async fn tmdb_matches(context: &CoreContext, items: &[MediaItem], ids: &[i64]) -> BTreeSet<i64> {
    let mut found = BTreeSet::new();
    let Ok(server) = context.tentacle() else {
        return found;
    };
    let titles: Vec<Value> = items
        .iter()
        .filter_map(|item| {
            let media_type = if item.r#type == "Movie" { "movie" } else { "tv" };
            tmdb_id_of(item).map(|id| json!({ "tmdbId": id, "mediaType": media_type }))
        })
        .collect();
    if titles.is_empty() {
        return found;
    }
    for id in ids {
        let body = json!({ "tmdbIds": titles, "platformId": id });
        let request = server
            .request(HttpMethod::Post, "/api/tmdb/check-platform", &[])
            .json(&body);
        let Ok(response) = context.host.http.send(request).await else {
            continue;
        };
        let read: Value = response.json().unwrap_or(Value::Null);
        let matching = read.get("matchingIds").and_then(Value::as_array).into_iter().flatten();
        found.extend(matching.filter_map(Value::as_i64));
    }
    found
}

/// Les titres d'une plateforme choisie (studio, ou disponibilité dite par le serveur).
pub async fn filter_by_platforms(context: &CoreContext, items: Vec<MediaItem>, ids: &[i64]) -> Vec<MediaItem> {
    if ids.is_empty() {
        return items;
    }
    let studios = chosen_studios(ids);
    let tmdb = tmdb_matches(context, &items, ids).await;
    items
        .into_iter()
        .filter(|item| studio_matches(item, &studios) || tmdb_id_of(item).is_some_and(|id| tmdb.contains(&id)))
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn un_studio_de_la_plateforme_suffit() {
        let item: MediaItem = serde_json::from_value(json!({ "Id": "a", "Name": "A", "Type": "Series",
            "Studios": [{ "Name": "Netflix Studios" }] }))
        .expect("titre");
        assert!(studio_matches(&item, &chosen_studios(&[8])));
        assert!(!studio_matches(&item, &chosen_studios(&[337])));
        assert_eq!(platform_options().first().map(|option| option.id), Some(8));
        assert_eq!(platform_options().len(), 11);
    }
}
