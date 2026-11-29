//! LA RECHERCHE prête à afficher (N1) : la réponse de `searchQuery` (serveur
//! ou Jellyfin, même forme), chaque titre avec l'adresse de son affiche
//! (`imageUrl`) et chaque personne avec celle de sa photo, le meilleur résultat
//! avec son décor (`backdropUrl`) — par les règles d'images de la fiche
//! (`detail::view_images`), sans jeton dans une adresse.

use serde_json::Value;

use super::direct::{search, search_episodes};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::detail::view_images::{backdrop_url, person_url, poster_url};
use crate::library::remote::fetch::Remote;

fn with_poster(remote: &Remote, hit: &mut Value) {
    let url = hit.get("item").and_then(|item| poster_url(remote, item));
    if let (Some(item), Some(url)) = (hit.get_mut("item").and_then(Value::as_object_mut), url) {
        item.insert("imageUrl".to_owned(), Value::from(url));
    }
}

/// Le décor du meilleur résultat (`backdropUrl`) — seulement s'il a un décor À LUI.
fn with_backdrop(remote: &Remote, hit: &mut Value) {
    let own = |item: &Value| {
        item.get("BackdropImageTags")
            .and_then(Value::as_array)
            .is_some_and(|tags| !tags.is_empty())
    };
    let url = hit
        .get("item")
        .filter(|item| own(item))
        .and_then(|item| backdrop_url(remote, item));
    if let (Some(item), Some(url)) = (hit.get_mut("item").and_then(Value::as_object_mut), url) {
        item.insert("backdropUrl".to_owned(), Value::from(url));
    }
}

pub(super) fn with_photo(remote: &Remote, person: &mut Value) {
    let id = person.get("id").and_then(Value::as_str).map(str::to_owned);
    let tag = person.get("imageTag").and_then(Value::as_str).map(str::to_owned);
    if let (Some(id), Some(object)) = (id, person.as_object_mut()) {
        let url = person_url(remote, &id, tag.as_deref());
        object.insert("imageUrl".to_owned(), url.map(Value::from).unwrap_or(Value::Null));
    }
}

/// Pose les adresses d'images sur une réponse de recherche (`SearchResponse`).
pub fn with_images(remote: &Remote, mut page: Value) -> Value {
    for group in ["movies", "series", "collections"] {
        if let Some(hits) = page.get_mut(group).and_then(Value::as_array_mut) {
            hits.iter_mut().for_each(|hit| with_poster(remote, hit));
        }
    }
    if let Some(people) = page.get_mut("people").and_then(Value::as_array_mut) {
        people.iter_mut().for_each(|person| with_photo(remote, person));
    }
    if let Some(top) = page.get_mut("top").filter(|top| !top.is_null()) {
        let person = top.get("kind").and_then(Value::as_str) == Some("person");
        if let Some(hit) = top.get_mut("hit") {
            if person {
                with_photo(remote, hit)
            } else {
                with_poster(remote, hit);
                with_backdrop(remote, hit);
            }
        }
    }
    page
}

pub async fn search_view(context: &CoreContext, query: &str, limit: usize) -> Result<Value, Refusal> {
    let page = search(context, query, limit).await?;
    Ok(with_images(&Remote::open(context)?, page))
}

/// Les épisodes d'une réponse `searchEpisodes`, chacun avec l'adresse de SA vignette 16:9
/// (`imageUrl`, la règle de l'affiche : un épisode porte sa propre image).
pub fn episodes_with_images(remote: &Remote, mut answer: Value) -> Value {
    if let Some(episodes) = answer.get_mut("episodes").and_then(Value::as_array_mut) {
        for episode in episodes.iter_mut() {
            let url = poster_url(remote, episode);
            if let (Some(object), Some(url)) = (episode.as_object_mut(), url) {
                object.insert("imageUrl".to_owned(), Value::from(url));
            }
        }
    }
    answer
}

pub async fn search_episodes_view(context: &CoreContext, query: &str, limit: usize) -> Result<Value, Refusal> {
    let answer = search_episodes(context, query, limit).await?;
    Ok(episodes_with_images(&Remote::open(context)?, answer))
}
