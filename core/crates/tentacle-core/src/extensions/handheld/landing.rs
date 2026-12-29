//! OÙ MÈNE UN LIEN vers une extension : une de ses pages dans un état donné (un résultat de recherche, un lien venu de dehors),
//! ou un titre que la bibliothèque n'a pas — l'extension qui le connaît dit alors sa page (contrat `titles`).
//!
//! La page visée peut vouloir OUVRIR une vue à l'arrivée (`open`) : c'est elle qu'on montre, la page restant dessous. Une page
//! sans vue s'ouvre en web, une fois que le serveur l'a DIT.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::list::{self, ExtensionPage};
use super::patience::patiently;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::notification_target::query_of;
use crate::extensions::pages::reading::{self, ViewAsk};
use crate::extensions::pages::registry::ViewPage;
use crate::extensions::pages::request::ViewClientContext;
use crate::extensions::remote::titles::title_states;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtLandingAsk")]
pub struct LandingAsk {
    /// L'extension et la route de sa page ; absentes : `title`.
    #[serde(default)]
    #[ts(optional)]
    pub plugin_id: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub path: Option<String>,
    #[serde(default)]
    pub state: BTreeMap<String, String>,
    /// Un titre TMDB (« movie:603 »).
    #[serde(default)]
    #[ts(optional)]
    pub title: Option<String>,
    pub client: ViewClientContext,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "ExtViewLanding")]
pub enum ViewLanding {
    View {
        plugin_id: String,
        path: String,
        state: BTreeMap<String, String>,
        /// La page d'où elle vient : ce qui n'est pas une fiche se pose par-dessus elle.
        under: Box<ViewPage>,
    },
    /// Sa page web, et la question à lui passer (`?a=b`), s'il y en a une.
    Web {
        plugin_id: String,
        path: String,
        query: Option<String>,
    },
}

/// `/recettes?plat=7` : le chemin d'une page, et son état.
pub fn read_href(href: &str) -> (String, BTreeMap<String, String>) {
    let Some((path, query)) = href.split_once('?') else {
        return (href.to_owned(), BTreeMap::new());
    };
    let query = query.split('#').next().unwrap_or_default();
    let pairs = query.split('&').filter(|pair| !pair.is_empty()).map(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        (form_decode(key), form_decode(value))
    });
    (path.to_owned(), pairs.collect())
}

/// `URLSearchParams` : `+` est un espace, `%xx` un octet ; un code illisible reste tel quel.
fn form_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes
            .get(at + 1..at + 3)
            .filter(|pair| bytes[at] == b'%' && pair.iter().all(u8::is_ascii_hexdigit))
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        if let Some(byte) = hex {
            out.push(byte);
            at += 3;
        } else {
            out.push(if bytes[at] == b'+' { b' ' } else { bytes[at] });
            at += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Où l'on va : l'extension, la route de sa page, l'état où l'ouvrir.
async fn target(
    context: &CoreContext,
    ask: &LandingAsk,
    titles: Option<String>,
) -> Result<(String, String, BTreeMap<String, String>), Refusal> {
    if let Some(plugin_id) = ask.plugin_id.as_ref().filter(|id| !id.is_empty()) {
        let (path, mut state) = read_href(ask.path.as_deref().unwrap_or_default());
        state.extend(ask.state.clone());
        return Ok((plugin_id.clone(), path, state));
    }
    let title = ask.title.clone().ok_or(Refusal("view_not_found"))?;
    // Personne ne connaît ce titre : vrai, le serveur a dit ses extensions.
    let plugin_id = titles.ok_or(Refusal("view_not_found"))?;
    let mut states = title_states(context, std::slice::from_ref(&title), ask.client.lang()).await;
    let page = states.remove(&title).and_then(|state| state.page);
    let (path, state) = read_href(&page.ok_or(Refusal("view_not_found"))?.href);
    Ok((plugin_id, path, state))
}

async fn once(context: &CoreContext, ask: &LandingAsk) -> Result<ViewLanding, Refusal> {
    let known = |pages: &[ExtensionPage], plugin_id: &str, path: &str| {
        let mut pages = pages.iter();
        pages
            .find(|page| page.plugin_id == plugin_id && page.path == path)
            .and_then(|page| page.view.clone())
    };
    let mut list = list::current(context, ask.client.lang()).await?;
    let (plugin_id, path, state) = target(context, ask, list.titles.clone()).await?;
    if known(&list.pages, &plugin_id, &path).is_none() {
        // Pas de vue ici : cela se prouve, une page web ne s'ouvre jamais sur un silence.
        list = list::read(context, ask.client.lang()).await?;
    }
    let Some(page) = known(&list.pages, &plugin_id, &path) else {
        let asked: serde_json::Map<String, Value> = state.into_iter().map(|(key, value)| (key, value.into())).collect();
        let query = query_of(Some(&Value::Object(asked)));
        return Ok(ViewLanding::Web {
            plugin_id,
            path,
            query: (!query.is_empty()).then_some(query),
        });
    };
    let read = reading::read(
        context,
        &ViewAsk::new(&plugin_id, &page.view, &state, &ask.client),
        true,
    )
    .await?;
    let (path, state) = match &read.view.open {
        Some(open) => (open.path.clone(), open.params.clone()),
        None => (page.view.clone(), state),
    };
    Ok(ViewLanding::View {
        plugin_id,
        path,
        state,
        under: Box::new(page),
    })
}

pub async fn resolve(context: &CoreContext, ask: &LandingAsk) -> Result<ViewLanding, Refusal> {
    patiently(context, || once(context, ask)).await
}
