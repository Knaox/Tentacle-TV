//! L'OMNIBOX AU-DELÀ DE LA BIBLIOTHÈQUE — `useOmniboxData.ts` et `resultOptions` de l'ancien web :
//! après tout ce qui se lit ici, jamais devant, « À demander » (les saisons qui manquent aux
//! séries trouvées, `titles.gaps`), puis ce que la bibliothèque n'a pas du tout (les extensions qui
//! savent chercher, `search`, un groupe par extension). Sans extension : rien, sans erreur.
//!
//! Le moteur ne connaît ici aucune extension : il lit les contrats qu'elles déclarent.

use serde_json::Value;

use super::omnibox::{
    EPISODES_LIMIT, OmniboxOption, OmniboxSection, OmniboxTarget, RESULTS_LIMIT, array, omnibox, result_options,
};
use super::omnibox_lines::{OmniboxImage, OmniboxLine, base_line};
use super::omnibox_lines::{OmniboxPalette, palette_of};
use super::search_labels::{SearchText, text_at};
use super::view::{search_episodes_view, search_view};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::remote::search::{ExternalSearchAsk, external_search};
use crate::extensions::remote::titles::title_gaps;
use crate::extensions::search_read::{ExternalSearchResult, LibraryTwin};
use crate::extensions::titles::series_title_key;

/// Les titres hors bibliothèque montrés par extension (`EXTERNAL_SHOWN`).
const EXTERNAL_SHOWN: u32 = 4;

/// Une série de la bibliothèque à qui il manque des saisons à demander (`OmniboxMissing`).
#[derive(Clone, Debug, PartialEq)]
pub struct OmniboxMissing {
    pub item: Value,
    pub key: String,
    pub count: usize,
}

/// Ce que la palette montre au-delà de la bibliothèque.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OmniboxBeyond {
    pub missing: Vec<OmniboxMissing>,
    pub external: Vec<ExternalSearchResult>,
}

/// Les titres de la réponse : le meilleur résultat s'il est un titre, puis les séries, puis les films.
fn found_items(page: &Value) -> (Vec<Value>, Vec<Value>) {
    let hits = |key: &str| -> Vec<Value> {
        page.get(key)
            .and_then(Value::as_array)
            .map(|hits| hits.iter().filter_map(|hit| hit.get("item").cloned()).collect())
            .unwrap_or_default()
    };
    let top = page
        .get("top")
        .filter(|top| top.get("kind").and_then(Value::as_str) == Some("item"))
        .and_then(|top| top.pointer("/hit/item").cloned());
    let series: Vec<Value> = top
        .iter()
        .filter(|item| item.get("Type").and_then(Value::as_str) == Some("Series"))
        .cloned()
        .chain(hits("series"))
        .collect();
    let owned: Vec<Value> = top.into_iter().chain(hits("movies")).chain(hits("series")).collect();
    (series, owned)
}

/// Ce que la palette lit au-delà de la bibliothèque, pour la réponse `page` à cette saisie.
pub async fn beyond(context: &CoreContext, page: &Value, query: &str, lang: &str, label: &str) -> OmniboxBeyond {
    let (series, owned) = found_items(page);
    let library: Vec<LibraryTwin> = owned
        .iter()
        .map(|item| LibraryTwin {
            name: text_at(item, "/Name").unwrap_or_default(),
            year: item.get("ProductionYear").and_then(Value::as_f64),
        })
        .collect();
    let ask = ExternalSearchAsk {
        query: query.to_owned(),
        lang: lang.to_owned(),
        limit: EXTERNAL_SHOWN,
        kind: None,
        fallback_label: label.to_owned(),
        updates: 0,
        library,
    };
    let keyed: Vec<(Value, String)> = series
        .into_iter()
        .filter_map(|item| series_title_key(&item).map(|key| (item, key)))
        .collect();
    let keys: Vec<String> = keyed.iter().map(|(_, key)| key.clone()).collect();
    let pass = external_search(context, &ask).await;
    // Une question pour toutes les séries.
    let gaps = title_gaps(context, &keys, lang).await;
    let missing = keyed
        .into_iter()
        .filter_map(|(item, key)| {
            let count = gaps.get(&key).map_or(0, Vec::len);
            (count > 0).then_some(OmniboxMissing { item, key, count })
        })
        .collect();
    let external = pass
        .results
        .into_iter()
        .filter(|result| !result.items.is_empty())
        .collect();
    OmniboxBeyond { missing, external }
}

/// Les options « À demander » puis hors bibliothèque, dans l'ordre de l'écran.
pub fn beyond_options(beyond: &OmniboxBeyond) -> Vec<OmniboxOption> {
    let missing = beyond.missing.iter().map(|missing| OmniboxOption {
        key: format!("missing:{}", text_at(&missing.item, "/Id").unwrap_or_default()),
        section: OmniboxSection::Missing,
        group: None,
        target: OmniboxTarget::Seasons {
            item: missing.item.clone(),
            key: missing.key.clone(),
            count: missing.count as f64,
        },
    });
    let external = beyond.external.iter().flat_map(|result| {
        let group = format!("external:{}", result.provider.plugin_id);
        result.items.iter().map(move |item| OmniboxOption {
            key: format!("{group}:{}", item.id),
            section: OmniboxSection::External,
            group: Some(group.clone()),
            target: OmniboxTarget::External {
                item: Box::new(item.clone()),
                provider: Box::new(result.provider.clone()),
            },
        })
    });
    missing.chain(external).collect()
}

/// La ligne d'une série à compléter (« 2 saisons à demander », ↵ : sa feuille) ou d'un titre hors
/// bibliothèque (sa page chez l'extension) ; `None` : une autre option.
pub fn beyond_line(target: &OmniboxTarget) -> Option<OmniboxLine> {
    match target {
        OmniboxTarget::Seasons { item, count, .. } => {
            let mut line = base_line(text_at(item, "/Name").unwrap_or_default(), OmniboxImage::Poster);
            line.image_url = text_at(item, "/imageUrl");
            line.reason = Some(SearchText::key(
                "requests:missingSeasons",
                &[("count", count.to_string())],
            ));
            Some(line)
        }
        OmniboxTarget::External { item, .. } => {
            let mut line = base_line(item.title.clone(), OmniboxImage::Poster);
            line.meta = item
                .subtitle
                .iter()
                .map(|text| SearchText::text(text.clone()))
                .collect();
            line.image_url = item.image_url.clone();
            line.badge = item.badge.clone();
            line.path = Some(item.href.clone());
            Some(line)
        }
        _ => None,
    }
}

/// La palette PRÊTE À DESSINER d'une saisie (`omnibox_lines`) ; `locale` : la langue des notes et
/// des extensions ; `label` : le nom d'une section hors bibliothèque que l'extension ne donne pas.
pub async fn palette(context: &CoreContext, query: &str, locale: &str, label: &str) -> Result<OmniboxPalette, Refusal> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        let view = omnibox(context, query).await?;
        return Ok(palette_of(query, view.options, None, locale));
    }
    let page = search_view(context, trimmed, RESULTS_LIMIT).await?;
    let episodes = search_episodes_view(context, trimmed, EPISODES_LIMIT)
        .await
        .unwrap_or(Value::Null);
    let more = beyond_options(&beyond(context, &page, trimmed, locale, label).await);
    let options = result_options(Some(&page), array(Some(&episodes), "episodes"), trimmed, more);
    Ok(palette_of(query, options, Some(&page), locale))
}
