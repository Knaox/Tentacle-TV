//! L'OMNIBOX — `omniboxModel.ts` et `useOmniboxData.ts` de l'ancien web : ce que la palette de
//! recherche propose, dans l'ordre où le clavier le parcourt. Une réponse du moteur (et les
//! épisodes) devient UNE liste d'options rangée en sections ; la barre vide propose les
//! recherches récentes, les reprises et les genres à parcourir. Les flèches parcourent la liste
//! d'un bout à l'autre, sections comprises (`step_index`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::direct::search_discover;
use super::history::recent_searches;
use super::view::{search_episodes_view, search_view};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::search::SearchProvider;
use crate::extensions::search_read::ExternalSearchItem;
use crate::library::detail::view_images::poster_url;
use crate::library::remote::fetch::Remote;
use crate::library::remote::home::resume;

/// Les résultats demandés pour la palette (`limit: 5`), les épisodes (`limit: 4`).
pub(super) const RESULTS_LIMIT: usize = 5;
pub(super) const EPISODES_LIMIT: usize = 4;
/// La barre vide : quatre reprises, douze genres.
const RESUME_SHOWN: usize = 4;
const GENRES_SHOWN: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OmniboxSection {
    Top,
    Movies,
    Series,
    Collections,
    People,
    Episodes,
    /// Les séries trouvées à qui il manque des saisons à demander (`titles.gaps`).
    Missing,
    /// Ce que la bibliothèque n'a pas du tout : un groupe par extension (`search`).
    External,
    Facets,
    Recent,
    Resume,
    Genres,
    All,
}

/// Ce qu'une option ouvre. Les titres et les personnes gardent leur réponse (image, méta).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum OmniboxTarget {
    Item {
        #[ts(type = "unknown")]
        hit: Value,
    },
    Person {
        #[ts(type = "unknown")]
        person: Value,
    },
    Episode {
        #[ts(type = "unknown")]
        item: Value,
    },
    Facet {
        kind: String,
        #[ts(type = "unknown")]
        facet: Value,
    },
    Recent {
        query: String,
    },
    Resume {
        #[ts(type = "unknown")]
        item: Value,
    },
    All {
        query: String,
    },
    /// Une série à compléter : sa feuille des saisons (`key` : « tv:1396 »).
    Seasons {
        #[ts(type = "unknown")]
        item: Value,
        key: String,
        count: f64,
    },
    /// Un titre hors bibliothèque : sa page chez l'extension.
    External {
        item: Box<ExternalSearchItem>,
        provider: Box<SearchProvider>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OmniboxOption {
    pub key: String,
    pub section: OmniboxSection,
    /// Sépare deux groupes d'une même section — un par extension hors bibliothèque.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub group: Option<String>,
    pub target: OmniboxTarget,
}

/// Ce que la palette affiche pour une saisie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OmniboxView {
    /// La saisie à laquelle ces options répondent (la palette ignore une réponse en retard).
    pub query: String,
    pub options: Vec<OmniboxOption>,
}

pub(super) fn array<'a>(value: Option<&'a Value>, key: &str) -> &'a [Value] {
    value
        .and_then(|value| value.get(key))
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn id(value: &Value, pointer: &str) -> String {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Les options d'une réponse, dans l'ordre de l'écran — la dernière mène à tous les résultats.
/// `beyond` : « À demander » puis hors bibliothèque (`omnibox_beyond`), après tout ce qui se lit ici.
pub fn result_options(
    page: Option<&Value>,
    episodes: &[Value],
    query: &str,
    beyond: Vec<OmniboxOption>,
) -> Vec<OmniboxOption> {
    let mut out = Vec::new();
    let option = |key: String, section, target| OmniboxOption {
        key,
        section,
        group: None,
        target,
    };
    if let Some(top) = page.and_then(|page| page.get("top")).filter(|top| !top.is_null()) {
        let hit = top.get("hit").cloned().unwrap_or(Value::Null);
        match top.get("kind").and_then(Value::as_str) {
            Some("item") => out.push(option(
                format!("top:{}", id(&hit, "/item/Id")),
                OmniboxSection::Top,
                OmniboxTarget::Item { hit },
            )),
            Some("person") => out.push(option(
                format!("top:{}", id(&hit, "/id")),
                OmniboxSection::Top,
                OmniboxTarget::Person { person: hit },
            )),
            _ => {}
        }
    }
    for (group, section) in [
        ("movies", OmniboxSection::Movies),
        ("series", OmniboxSection::Series),
        ("collections", OmniboxSection::Collections),
    ] {
        for hit in array(page, group) {
            out.push(option(
                format!("{group}:{}", id(hit, "/item/Id")),
                section,
                OmniboxTarget::Item { hit: hit.clone() },
            ));
        }
    }
    for person in array(page, "people") {
        out.push(option(
            format!("people:{}", id(person, "/id")),
            OmniboxSection::People,
            OmniboxTarget::Person { person: person.clone() },
        ));
    }
    for item in episodes {
        out.push(option(
            format!("episodes:{}", id(item, "/Id")),
            OmniboxSection::Episodes,
            OmniboxTarget::Episode { item: item.clone() },
        ));
    }
    out.extend(beyond);
    for (group, kind) in [("genres", "genre"), ("studios", "studio")] {
        for facet in array(page, group) {
            out.push(option(
                format!("{kind}:{}", id(facet, "/name")),
                OmniboxSection::Facets,
                OmniboxTarget::Facet {
                    kind: kind.to_owned(),
                    facet: facet.clone(),
                },
            ));
        }
    }
    let trimmed = query.trim();
    if !trimmed.is_empty() {
        out.push(option(
            "all".to_owned(),
            OmniboxSection::All,
            OmniboxTarget::All {
                query: trimmed.to_owned(),
            },
        ));
    }
    out
}

/// La barre vide : recherches récentes, reprises, genres à parcourir.
pub fn zero_options(recents: &[String], resume: &[Value], genres: &[Value]) -> Vec<OmniboxOption> {
    let recent = recents.iter().map(|query| OmniboxOption {
        key: format!("recent:{query}"),
        section: OmniboxSection::Recent,
        group: None,
        target: OmniboxTarget::Recent { query: query.clone() },
    });
    let resumed = resume.iter().take(RESUME_SHOWN).map(|item| OmniboxOption {
        key: format!("resume:{}", id(item, "/Id")),
        section: OmniboxSection::Resume,
        group: None,
        target: OmniboxTarget::Resume { item: item.clone() },
    });
    let browse = genres.iter().take(GENRES_SHOWN).map(|facet| OmniboxOption {
        key: format!("genre:{}", id(facet, "/name")),
        section: OmniboxSection::Genres,
        group: None,
        target: OmniboxTarget::Facet {
            kind: "genre".to_owned(),
            facet: facet.clone(),
        },
    });
    recent.chain(resumed).chain(browse).collect()
}

/// L'indice suivant au clavier, en boucle — `-1` quand il n'y a rien (`stepIndex`).
pub fn step_index(current: i64, delta: i64, length: i64) -> i64 {
    if length <= 0 {
        return -1;
    }
    if current < 0 {
        return if delta > 0 { 0 } else { length - 1 };
    }
    (current + delta + length) % length
}

/// Ce que la palette propose pour cette saisie : tout est lu ici, d'un coup.
pub async fn omnibox(context: &CoreContext, query: &str) -> Result<OmniboxView, Refusal> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        let recents = recent_searches(context).await;
        let remote = Remote::open(context)?;
        let resumed: Vec<Value> = resume(&remote)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|item| serde_json::to_value(item).ok())
            .map(|mut item| {
                if let (Some(url), Some(object)) = (poster_url(&remote, &item), item.as_object_mut()) {
                    object.insert("imageUrl".to_owned(), Value::from(url));
                }
                item
            })
            .collect();
        let discover = search_discover(context).await.unwrap_or(Value::Null);
        let genres = array(Some(&discover), "genres").to_vec();
        return Ok(OmniboxView {
            query: String::new(),
            options: zero_options(&recents, &resumed, &genres),
        });
    }
    let page = search_view(context, trimmed, RESULTS_LIMIT).await?;
    let episodes = search_episodes_view(context, trimmed, EPISODES_LIMIT)
        .await
        .unwrap_or(Value::Null);
    Ok(OmniboxView {
        query: trimmed.to_owned(),
        options: result_options(Some(&page), array(Some(&episodes), "episodes"), trimmed, Vec::new()),
    })
}

/// La page de recherche avec ses lignes prêtes (`omnibox_lines::page_lines`).
pub async fn search_page(
    context: &CoreContext,
    query: &str,
    limit: usize,
    locale: &str,
) -> Result<super::omnibox_lines::SearchPageLines, Refusal> {
    let page = search_view(context, query.trim(), limit).await?;
    Ok(super::omnibox_lines::page_lines(page, locale))
}
