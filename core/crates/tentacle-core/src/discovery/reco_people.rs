//! LES PERSONNES AIMÉES (`useLikedPeople`, `useLikePerson`, `useUnlikePerson` de l'ancien web) : la
//! matière des rangées « Avec {acteur} » de « Pour vous », que le serveur Tentacle garde
//! (`/api/reco/people`). La page d'une personne y pose son cœur (`usePersonPage` : une personne
//! est aimée quand la liste porte son NOM, sans casse ; aimer se fait par le nom, le serveur résout
//! la clé TMDB). Sans serveur (session directe) : le FAVORI de la personne chez Jellyfin
//! (`reco_people_direct`, F-22) — mêmes intentions, la clé est alors celle du cœur.

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::features::FOR_YOU;
use super::reco_people_direct;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::{Provider, TentacleError};

const PATH: &str = "/api/reco/people";

/// Une personne aimée, à la forme du serveur.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryLikedPerson")]
pub struct LikedPerson {
    pub person_id: f64,
    pub name: String,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub profile_path: Option<String>,
    /// Le portrait quand ce n'est pas un chemin de TMDB : l'image que Jellyfin sert (connexion directe).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub profile_url: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct PeopleBody {
    #[serde(default)]
    people: Vec<LikedPerson>,
}

/// La clé de la personne aimée qui porte ce nom (sans casse) ; `None` : pas aimée.
pub fn liked_id(people: &[LikedPerson], name: &str) -> Option<f64> {
    if name.is_empty() {
        return None;
    }
    let wanted = name.to_lowercase();
    people
        .iter()
        .find(|person| person.name.to_lowercase() == wanted)
        .map(|person| person.person_id)
}

/// `liked_id` pour chaque nom, dans l'ordre (un générique entier, une seule lecture).
pub fn liked_ids(people: &[LikedPerson], names: &[String]) -> Vec<Option<f64>> {
    names.iter().map(|name| liked_id(people, name)).collect()
}

/// Qui garde les personnes aimées : le serveur Tentacle, sinon Jellyfin (leur favori).
fn keeper(context: &CoreContext) -> Result<Provider, Refusal> {
    context
        .capabilities
        .provider_of(&FOR_YOU, context)
        .ok_or(Refusal("no_session"))
}

/// Les personnes aimées du compte.
pub async fn liked_people(context: &CoreContext) -> Result<Vec<LikedPerson>, Refusal> {
    if keeper(context)? == Provider::Tentacle {
        return Ok(context.tentacle()?.get::<PeopleBody>(PATH).await?.people);
    }
    let jellyfin = context.jellyfin()?;
    let base_url = jellyfin.access().base_url.clone();
    let liked = reco_people_direct::liked(context).await?;
    Ok(liked
        .into_iter()
        .map(|person| LikedPerson {
            profile_url: reco_people_direct::profile_url(&base_url, &person),
            person_id: person.key,
            name: person.name,
            profile_path: None,
        })
        .collect())
}

/// Aimer une personne (par son nom ; sa clé TMDB si on la connaît).
pub async fn like_person(context: &CoreContext, name: &str, person_id: Option<f64>) -> Result<(), Refusal> {
    let keeper = keeper(context)?;
    if name.trim().is_empty() {
        return Err(Refusal("invalid_intent"));
    }
    if keeper != Provider::Tentacle {
        return reco_people_direct::like(context, name).await;
    }
    let mut body = json!({ "name": name });
    if let Some(id) = person_id.filter(|id| id.fract() == 0.0 && *id > 0.0) {
        body["personId"] = json!(id as i64);
    }
    let server = context.tentacle()?;
    let request = server.request(HttpMethod::Post, PATH, &[]).json(&body);
    server
        .send(request, PATH)
        .await
        .map_err(|error: TentacleError| Refusal::from(error))?;
    Ok(())
}

/// Ne plus aimer.
pub async fn unlike_person(context: &CoreContext, person_id: f64) -> Result<(), Refusal> {
    if keeper(context)? != Provider::Tentacle {
        return reco_people_direct::unlike(context, person_id).await;
    }
    let path = format!("{PATH}/{}", person_id as i64);
    let server = context.tentacle()?;
    let request = server.request(HttpMethod::Delete, &path, &[]);
    server
        .send(request, &path)
        .await
        .map_err(|error: TentacleError| Refusal::from(error))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: f64, name: &str) -> LikedPerson {
        LikedPerson {
            person_id: id,
            name: name.to_owned(),
            profile_path: None,
            profile_url: None,
        }
    }

    #[test]
    fn a_person_is_liked_by_name_whatever_the_case() {
        let people = [person(17419.0, "Bryan Cranston"), person(84497.0, "Aaron Paul")];
        assert_eq!(liked_id(&people, "bryan cranston"), Some(17419.0));
        assert_eq!(liked_id(&people, "Anna Gunn"), None);
        assert_eq!(liked_id(&people, ""), None);
    }

    #[test]
    fn the_server_list_reads_with_or_without_portrait() {
        let body: PeopleBody = serde_json::from_str(
            r#"{"people":[{"personId":17419,"name":"Bryan Cranston","profilePath":null},{"personId":1,"name":"X"}]}"#,
        )
        .unwrap();
        assert_eq!(body.people.len(), 2);
        assert_eq!(body.people[1].profile_path, None);
    }
}
