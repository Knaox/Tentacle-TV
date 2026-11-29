//! « VOS ACTEURS » de « Pour vous » (`discovery.*`) — `LikedActorsPanel.tsx`, `usePersonSuggestions`,
//! `usePersonSearch` : les personnes aimées (portraits cerclés, retrait à la croix), puis des acteurs
//! CONNUS en suggestion, ou les résultats d'une recherche (deux lettres au moins) — jamais une personne
//! déjà aimée. Chaque « j'aime » régénère les rangées « Avec {acteur} » côté serveur ; aimer et ne plus
//! aimer passent par `likePerson` / `unlikePerson`. En connexion DIRECTE (F-22) : les personnes de la
//! bibliothèque Jellyfin, leurs portraits servis par Jellyfin (`reco_people_direct`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::features::FOR_YOU;
use super::reco_people::{LikedPerson, liked_people};
use super::reco_people_direct;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::Provider;

/// Les portraits de TMDB (`w185`).
const TMDB_PROFILE: &str = "https://image.tmdb.org/t/p/w185";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DiscoveryPeopleIntent {
    /// Le panneau : les aimées, puis les suggestions ou, avec une saisie, les résultats.
    RecoActorsPanel {
        #[serde(default)]
        #[ts(optional = nullable)]
        query: Option<String>,
    },
}

/// Un portrait du panneau.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActorBubble {
    pub person_id: f64,
    pub name: String,
    pub profile_url: Option<String>,
    /// Le premier titre connu (sous une suggestion).
    pub known_for: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActorsPanel {
    pub liked: Vec<ActorBubble>,
    pub shown: Vec<ActorBubble>,
    /// Une recherche (deux lettres au moins) plutôt que les suggestions.
    pub searching: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum DiscoveryPeopleAnswer {
    RecoActorsPanel(ActorsPanel),
}

fn profile_url(path: Option<&str>) -> Option<String> {
    path.filter(|path| !path.is_empty())
        .map(|path| format!("{TMDB_PROFILE}{path}"))
}

/// Une recherche se lance à deux lettres (`query.trim().length >= 2`).
pub fn is_search(query: Option<&str>) -> bool {
    query.is_some_and(|query| query.trim().chars().count() >= 2)
}

/// Les résultats d'une réponse `{ results: […] }`, sans les personnes déjà aimées.
pub fn people_shown(body: &Value, liked: &[LikedPerson]) -> Vec<ActorBubble> {
    let results = body.get("results").and_then(Value::as_array);
    results
        .into_iter()
        .flatten()
        .filter_map(|hit| {
            let person_id = hit.get("personId")?.as_f64()?;
            if liked.iter().any(|person| person.person_id == person_id) {
                return None;
            }
            Some(ActorBubble {
                person_id,
                name: hit.get("name")?.as_str()?.to_owned(),
                profile_url: profile_url(hit.get("profilePath").and_then(Value::as_str)),
                known_for: hit.pointer("/knownFor/0").and_then(Value::as_str).map(str::to_owned),
            })
        })
        .collect()
}

/// Ce que le panneau montre en connexion directe : la recherche de Jellyfin, sinon les acteurs
/// que le compte connaît le mieux — jamais une personne déjà aimée.
async fn direct_shown(context: &CoreContext, query: Option<&str>, liked: &[LikedPerson]) -> Vec<ActorBubble> {
    let Ok(jellyfin) = context.jellyfin() else {
        return Vec::new();
    };
    let base_url = jellyfin.access().base_url.clone();
    let (found, max) = match query {
        Some(query) => (reco_people_direct::search(context, query).await, usize::MAX),
        None => (
            reco_people_direct::suggestions(context).await,
            reco_people_direct::SUGGESTIONS_MAX,
        ),
    };
    found
        .unwrap_or_default()
        .into_iter()
        .filter(|person| !liked.iter().any(|known| known.person_id == person.key))
        .take(max)
        .map(|person| ActorBubble {
            profile_url: reco_people_direct::profile_url(&base_url, &person),
            person_id: person.key,
            name: person.name,
            known_for: None,
        })
        .collect()
}

pub async fn handle(context: &CoreContext, intent: DiscoveryPeopleIntent) -> Result<DiscoveryPeopleAnswer, Refusal> {
    let DiscoveryPeopleIntent::RecoActorsPanel { query } = intent;
    let liked = liked_people(context).await?;
    let searching = is_search(query.as_deref());
    let shown = if context.capabilities.provider_of(&FOR_YOU, context) == Some(Provider::Tentacle) {
        let server = context.tentacle()?;
        let body = if searching {
            let query = query.unwrap_or_default();
            server
                .get_with::<Value>("/api/reco/people/search", &[("query", query.as_str())])
                .await
        } else {
            server.get::<Value>("/api/reco/people/suggestions").await
        };
        // Les suggestions ou la recherche manquent : les aimées restent.
        body.map(|body| people_shown(&body, &liked)).unwrap_or_default()
    } else {
        direct_shown(context, query.as_deref().filter(|_| searching), &liked).await
    };
    let liked = liked
        .into_iter()
        .map(|person| ActorBubble {
            profile_url: person
                .profile_url
                .clone()
                .or_else(|| profile_url(person.profile_path.as_deref())),
            person_id: person.person_id,
            name: person.name,
            known_for: None,
        })
        .collect();
    Ok(DiscoveryPeopleAnswer::RecoActorsPanel(ActorsPanel {
        liked,
        shown,
        searching,
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_panel_never_suggests_a_liked_person() {
        let liked = vec![LikedPerson {
            person_id: 2.0,
            name: "Aimée".into(),
            profile_path: None,
            profile_url: None,
        }];
        let body = json!({ "results": [
            { "personId": 1, "name": "Une", "profilePath": "/a.jpg", "knownFor": ["Film"] },
            { "personId": 2, "name": "Aimée", "profilePath": null, "knownFor": [] },
            { "name": "sans identifiant" }
        ] });
        let shown = people_shown(&body, &liked);
        assert_eq!(shown.len(), 1);
        assert_eq!(
            shown[0].profile_url.as_deref(),
            Some("https://image.tmdb.org/t/p/w185/a.jpg")
        );
        assert_eq!(shown[0].known_for.as_deref(), Some("Film"));
        assert!(!is_search(Some(" a ")));
        assert!(is_search(Some("al")));
        assert!(!is_search(None));
    }
}
