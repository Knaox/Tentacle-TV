//! LES PERSONNES en connexion DIRECTE (F-22) — « Vos acteurs » sans serveur
//! Tentacle : tout passe par Jellyfin, avec le jeton du compte.
//! - AIMER une personne, c'est en faire un FAVORI chez Jellyfin (une personne y
//!   est un élément comme un autre) : le cœur suit le compte sur tous ses
//!   appareils, et les autres clients Jellyfin le voient ;
//! - la RECHERCHE est celle de Jellyfin (`/Persons?searchTerm=`) : les personnes
//!   que SA bibliothèque connaît — celles que TMDB lui a données ;
//! - les SUGGESTIONS : les acteurs qui reviennent le plus dans ce que le compte
//!   a aimé et vu (le générique des titres, `Fields=People`).
//!
//! Les écrans désignent une personne par un NOMBRE (avec un serveur : sa clé
//! TMDB). Ici : `person_key`, tiré de son identifiant Jellyfin — stable, et
//! jamais envoyé nulle part.

use serde_json::Value;

use super::trailer_preview::preview_item_id_of;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::text::encode_uri_component;

const LIKED_LIMIT: &str = "200";
const SEARCH_LIMIT: &str = "24";
/// Ce qu'on lit du goût pour suggérer, et combien on en propose.
const TASTE_LIMIT: &str = "30";
pub const SUGGESTIONS_MAX: usize = 12;
/// Les titres d'une rangée « Avec {acteur} ».
const TITLES_LIMIT: &str = "16";

/// Une personne de la bibliothèque Jellyfin.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectPerson {
    /// La clé que les écrans manient (`person_key`).
    pub key: f64,
    pub jellyfin_id: String,
    pub name: String,
    pub image_tag: Option<String>,
}

/// La clé numérique d'une personne : les 52 premiers bits de son identifiant Jellyfin (un
/// nombre exact pour JavaScript). `None` : identifiant illisible.
pub fn person_key(jellyfin_id: &str) -> Option<f64> {
    let short = preview_item_id_of(jellyfin_id)?;
    u64::from_str_radix(&short[..13], 16).ok().map(|key| key as f64)
}

fn text<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    value.get(field).and_then(Value::as_str).filter(|text| !text.is_empty())
}

/// Une personne telle que `/Persons` la rend.
fn person_of(item: &Value) -> Option<DirectPerson> {
    let jellyfin_id = preview_item_id_of(text(item, "Id")?)?;
    Some(DirectPerson {
        key: person_key(&jellyfin_id)?,
        name: text(item, "Name")?.to_owned(),
        image_tag: item
            .pointer("/ImageTags/Primary")
            .and_then(Value::as_str)
            .map(str::to_owned),
        jellyfin_id,
    })
}

/// Un ACTEUR du générique d'un titre (`People` : `Id`, `Name`, `Type`, `PrimaryImageTag`).
fn cast_member(person: &Value) -> Option<DirectPerson> {
    if text(person, "Type") != Some("Actor") {
        return None;
    }
    let jellyfin_id = preview_item_id_of(text(person, "Id")?)?;
    Some(DirectPerson {
        key: person_key(&jellyfin_id)?,
        name: text(person, "Name")?.to_owned(),
        image_tag: text(person, "PrimaryImageTag").map(str::to_owned),
        jellyfin_id,
    })
}

/// Le portrait d'une personne, servi par Jellyfin ; `None` sans image.
pub fn profile_url(base_url: &str, person: &DirectPerson) -> Option<String> {
    let tag = person.image_tag.as_deref()?;
    Some(format!(
        "{base_url}/Items/{}/Images/Primary?tag={}&fillWidth=185&fillHeight=278&quality=90",
        person.jellyfin_id,
        encode_uri_component(tag)
    ))
}

fn session(context: &CoreContext) -> Result<(JellyfinClient, String), Refusal> {
    let user_id = context.session.user_id().ok_or(Refusal("no_session"))?;
    Ok((context.jellyfin()?, user_id))
}

async fn persons(jellyfin: &JellyfinClient, query: &[(&str, &str)]) -> Result<Vec<DirectPerson>, Refusal> {
    let body: Value = jellyfin.get("/Persons", query).await?;
    let items = body.get("Items").and_then(Value::as_array);
    Ok(items.into_iter().flatten().filter_map(person_of).collect())
}

/// Les personnes aimées du compte : ses favoris parmi les personnes.
pub async fn liked(context: &CoreContext) -> Result<Vec<DirectPerson>, Refusal> {
    let (jellyfin, user_id) = session(context)?;
    let query = [
        ("userId", user_id.as_str()),
        ("isFavorite", "true"),
        ("limit", LIKED_LIMIT),
        ("enableUserData", "false"),
    ];
    persons(&jellyfin, &query).await
}

/// Les personnes de la bibliothèque dont le nom porte `query`.
pub async fn search(context: &CoreContext, query: &str) -> Result<Vec<DirectPerson>, Refusal> {
    let (jellyfin, user_id) = session(context)?;
    let query = [
        ("userId", user_id.as_str()),
        ("searchTerm", crate::text::js_trim(query)),
        ("limit", SEARCH_LIMIT),
        ("enableUserData", "false"),
    ];
    persons(&jellyfin, &query).await
}

/// Les acteurs du générique de ces titres, du plus présent au moins présent (à égalité :
/// l'ordre d'apparition), `max` au plus.
pub fn most_seen_actors(titles: &[Value], max: usize) -> Vec<DirectPerson> {
    let mut seen: Vec<(DirectPerson, usize)> = Vec::new();
    for title in titles {
        let people = title.get("People").and_then(Value::as_array);
        for person in people.into_iter().flatten().filter_map(cast_member) {
            match seen
                .iter_mut()
                .find(|(known, _)| known.jellyfin_id == person.jellyfin_id)
            {
                Some((_, count)) => *count += 1,
                None => seen.push((person, 1)),
            }
        }
    }
    // Tri stable : à présence égale, l'ordre d'apparition (les têtes d'affiche d'abord).
    seen.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    seen.into_iter().map(|(person, _)| person).take(max).collect()
}

async fn taste_titles(jellyfin: &JellyfinClient, user_id: &str, filter: &str) -> Vec<Value> {
    let query = [
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Series"),
        ("Filters", filter),
        ("SortBy", "DatePlayed,SortName"),
        ("SortOrder", "Descending"),
        ("Limit", TASTE_LIMIT),
        ("Fields", "People"),
        ("EnableImages", "false"),
        ("EnableTotalRecordCount", "false"),
    ];
    let body: Result<Value, _> = jellyfin.get(&format!("/Users/{user_id}/Items"), &query).await;
    body.ok()
        .and_then(|body| body.get("Items").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}

/// Des acteurs CONNUS du compte : ceux de ce qu'il a aimé, puis de ce qu'il a vu.
pub async fn suggestions(context: &CoreContext) -> Result<Vec<DirectPerson>, Refusal> {
    let (jellyfin, user_id) = session(context)?;
    let mut titles = taste_titles(&jellyfin, &user_id, "IsFavorite").await;
    titles.extend(taste_titles(&jellyfin, &user_id, "IsPlayed").await);
    Ok(most_seen_actors(&titles, SUGGESTIONS_MAX * 2))
}

async fn favorite(context: &CoreContext, jellyfin_id: &str, on: bool) -> Result<(), Refusal> {
    let (jellyfin, user_id) = session(context)?;
    let path = format!("/Users/{user_id}/FavoriteItems/{jellyfin_id}");
    let request = if on {
        JellyfinRequest::post(path)
    } else {
        JellyfinRequest::delete(path)
    };
    jellyfin.send(request).await?;
    Ok(())
}

/// Aimer la personne qui porte ce NOM (sans casse) dans la bibliothèque ; inconnue : refusé.
pub async fn like(context: &CoreContext, name: &str) -> Result<(), Refusal> {
    let wanted = name.to_lowercase();
    let found = search(context, name).await?;
    let person = found
        .iter()
        .find(|person| person.name.to_lowercase() == wanted)
        .ok_or(Refusal("not_found"))?;
    favorite(context, &person.jellyfin_id, true).await
}

/// Ne plus aimer la personne de cette clé (sans effet si elle ne l'était pas).
pub async fn unlike(context: &CoreContext, key: f64) -> Result<(), Refusal> {
    let liked = liked(context).await?;
    match liked.iter().find(|person| person.key == key) {
        Some(person) => favorite(context, &person.jellyfin_id, false).await,
        None => Ok(()),
    }
}

/// Les titres de la bibliothèque AVEC cette personne que le compte n'a pas vus, les mieux notés d'abord.
pub async fn titles_with(jellyfin: &JellyfinClient, user_id: &str, person: &DirectPerson) -> Vec<MediaItem> {
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Envelope {
        #[serde(rename = "Items", default)]
        items: Vec<MediaItem>,
    }
    let query = [
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Series"),
        ("PersonIds", person.jellyfin_id.as_str()),
        ("Filters", "IsUnplayed"),
        ("SortBy", "CommunityRating,SortName"),
        ("SortOrder", "Descending"),
        ("Limit", TITLES_LIMIT),
        ("Fields", "ProviderIds,Genres"),
        ("EnableImages", "false"),
        ("EnableTotalRecordCount", "false"),
    ];
    let read: Result<Envelope, _> = jellyfin.get(&format!("/Users/{user_id}/Items"), &query).await;
    read.map(|envelope| envelope.items).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const ID: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn a_person_has_a_stable_exact_number_for_a_key() {
        let number = person_key(ID).expect("une clé");
        // Ses treize premiers chiffres hexadécimaux, lus comme un nombre.
        assert_eq!(number, 20_015_998_343_868.0);
        // Exact pour JavaScript (sous 2^53), le même avec ou sans tirets, sans casse.
        assert!(number < 9_007_199_254_740_992.0 && number.fract() == 0.0);
        assert_eq!(person_key("01234567-89AB-cdef-0123-456789abcdef"), Some(number));
        assert_eq!(person_key("pas-un-identifiant"), None);
    }

    #[test]
    fn the_actors_seen_most_come_first_and_only_actors() {
        let cast = |id: char, name: &str, kind: &str| json!({ "Id": id.to_string().repeat(32), "Name": name, "Type": kind, "PrimaryImageTag": "t" });
        let titles = vec![
            json!({ "People": [cast('a', "Une", "Actor"), cast('b', "Deux", "Actor"), cast('c', "Réal", "Director")] }),
            json!({ "People": [cast('b', "Deux", "Actor"), cast('d', "Trois", "Actor")] }),
            json!({ "Name": "sans générique" }),
        ];
        let names: Vec<String> = most_seen_actors(&titles, 2)
            .into_iter()
            .map(|person| person.name)
            .collect();
        assert_eq!(names, ["Deux", "Une"]);
        let person = &most_seen_actors(&titles, 1)[0];
        assert_eq!(
            profile_url("https://jellyfin.test", person).as_deref(),
            Some(
                format!(
                    "https://jellyfin.test/Items/{}/Images/Primary?tag=t&fillWidth=185&fillHeight=278&quality=90",
                    "b".repeat(32)
                )
                .as_str()
            )
        );
    }
}
