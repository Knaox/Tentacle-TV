//! NOTER UNE LISTE DONNÉE pour ce compte (`POST /api/reco/titles`, capacité `reco.titles`) : Ma liste se trie par
//! recommandation, sur l'échelle de « Pour vous ». Le serveur seul sait le faire : sans lui, ou s'il est plus ancien, la
//! réponse le dit (`available`) et l'écran n'offre pas ce tri.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::features::TITLE_MATCHES;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::Provider;

const PATH: &str = "/api/reco/titles";
/// `RECO_TITLES_MAX` (`recoPageTypes.ts`) : au-delà, la liste se demande en plusieurs fois.
const TITLES_MAX: usize = 500;

/// La note d'un titre demandé.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoTitleMatch")]
pub struct RecoTitleMatch {
    /// La référence, telle que demandée : un identifiant Jellyfin ou une clé TMDB (« movie:603 »).
    pub title: String,
    /// La correspondance, 0..100 ; `null` : le moteur ne connaît pas encore ce titre.
    pub match_percent: Option<f64>,
    /// Pourquoi ce titre, comme sur une carte de « Pour vous ».
    pub why: Option<super::reco_why::Phrase>,
}

/// Une liste notée. Un titre que le compte n'a pas le droit de voir en est absent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoTitles")]
pub struct RecoTitles {
    /// `false` : ce serveur, ou ce compte (recommandations coupées, goûts encore inconnus), ne note rien.
    pub available: bool,
    pub titles: Vec<RecoTitleMatch>,
}

/// Ce que le serveur a répondu, ajouté à ce qu'on a déjà.
fn read(answer: &Value, into: &mut RecoTitles) {
    into.available |= matches!(answer.get("state").and_then(Value::as_str), Some("warming" | "ready"));
    let titles = answer.get("titles").and_then(Value::as_array);
    into.titles.extend(titles.into_iter().flatten().filter_map(|title| {
        Some(RecoTitleMatch {
            title: title.get("title")?.as_str()?.to_owned(),
            match_percent: super::reco_spotlight::match_of(title),
            why: super::reco_why::item_why_phrase(title, None),
        })
    }));
}

pub async fn reco_titles(context: &CoreContext, titles: &[String]) -> Result<RecoTitles, Refusal> {
    let mut told = RecoTitles::default();
    if context.capabilities.provider_of(&TITLE_MATCHES, context) != Some(Provider::Tentacle) {
        return Ok(told);
    }
    let server = context.tentacle()?;
    for part in titles.chunks(TITLES_MAX) {
        let request = server
            .request(HttpMethod::Post, PATH, &[])
            .json(&json!({ "titles": part }));
        let response = server.send(request, PATH).await?;
        let answer = serde_json::from_slice(&response.body).map_err(|_| Refusal("unreadable"))?;
        read(&answer, &mut told);
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;
    use crate::host::testing::{TestHost, json_response, path_and_query};

    fn ask(host: &TestHost, titles: &[String]) -> Value {
        host.ask(json!({ "domain": "discovery", "type": "recoTitles", "titles": titles }))
    }

    /// Un serveur qui note chaque titre 80, et ce qu'on lui a demandé.
    fn server(version: &'static str) -> (TestHost, Rc<RefCell<Vec<usize>>>) {
        let host = TestHost::with_server_session();
        let asked = Rc::new(RefCell::new(Vec::new()));
        let sink = asked.clone();
        host.http.handle(move |request| {
            let path = path_and_query(&request.url);
            if path == "/api/config" {
                return Some(Ok(json_response(200, &json!({ "version": version }).to_string())));
            }
            if path != PATH {
                return None;
            }
            let body: Value = serde_json::from_slice(request.body.as_deref()?).ok()?;
            let titles = body["titles"].as_array()?;
            sink.borrow_mut().push(titles.len());
            let told: Vec<Value> = titles
                .iter()
                .map(|title| json!({ "title": title, "match": 80, "why": [{ "kind": "kindredViewers" }] }))
                .collect();
            Some(Ok(json_response(
                200,
                &json!({ "state": "ready", "titles": told }).to_string(),
            )))
        });
        host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
        (host, asked)
    }

    #[test]
    fn a_long_list_is_asked_in_parts_and_told_in_order() {
        let (host, asked) = server("1.60.0");
        let titles: Vec<String> = (1..=TITLES_MAX + 3).map(|id| format!("movie:{id}")).collect();
        let reply = ask(&host, &titles);
        assert_eq!(reply["status"], "ok", "{reply}");
        assert_eq!(*asked.borrow(), [TITLES_MAX, 3]);
        let told = &reply["data"];
        assert_eq!(told["available"], true);
        assert_eq!(told["titles"].as_array().map(Vec::len), Some(titles.len()));
        assert_eq!(told["titles"][0]["title"], "movie:1");
        assert_eq!(told["titles"][0]["matchPercent"], 80.0);
        assert_eq!(told["titles"][0]["why"]["key"], "whyKindred");
    }

    #[test]
    fn an_older_server_is_never_asked() {
        let (host, asked) = server("1.52.0");
        let reply = ask(&host, &["movie:603".to_owned()]);
        assert_eq!(reply["data"], json!({ "available": false, "titles": [] }));
        assert!(asked.borrow().is_empty());
    }

    #[test]
    fn a_title_without_a_note_says_so() {
        let mut told = RecoTitles::default();
        read(
            &json!({ "state": "warming", "titles": [{ "title": "tv:1399", "match": null }] }),
            &mut told,
        );
        assert!(told.available);
        assert_eq!((told.titles[0].match_percent, &told.titles[0].why), (None, &None));
        let mut cold = RecoTitles::default();
        read(&json!({ "state": "cold", "titles": [] }), &mut cold);
        assert!(!cold.available);
    }
}
