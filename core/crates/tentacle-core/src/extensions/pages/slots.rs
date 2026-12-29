//! Les EMPLACEMENTS d'extension hors de leurs pages (`views.slots` du manifeste), et les COMPTEURS de leurs lignes de
//! navigation (`views.pages[].badge`). Le moteur dit lesquels ce compte a ; l'app lit chaque vue comme une autre
//! (`viewWatch`) et la pose à sa place. Un serveur, une extension d'avant n'en déclarent aucun : listes vides.
//! Aucun nom d'extension ici.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::registry::{self, PluginViews, ViewPage};
use super::request::read_route;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::views::read::{get, read_badge, record};
use crate::extensions::views::{ViewBadge, ViewSlotPlace};

/// Une vue à poser dans un lieu de l'app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewSlotEntry")]
pub struct SlotEntry {
    pub plugin_id: String,
    pub plugin_name: String,
    pub place: ViewSlotPlace,
    /// La route de la vue, sous la racine de l'extension.
    pub view: String,
}

/// Le compteur d'une page, dans la navigation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewNavBadge")]
pub struct NavBadge {
    /// La route de l'app.
    pub nav: String,
    pub badge: ViewBadge,
}

/// Les extensions du compte, telles que la session les connaît ; sans serveur Tentacle : aucune.
pub async fn plugins(context: &CoreContext, lang: &str) -> Result<Vec<PluginViews>, Refusal> {
    let direct = context
        .session
        .current()
        .is_some_and(|session| session.server.is_none());
    if direct {
        return Ok(Vec::new());
    }
    match registry::known(context) {
        Some(plugins) => Ok(plugins),
        None => registry::refresh(context, lang).await,
    }
}

/// Les emplacements déclarés, dans l'ordre des extensions.
pub fn slots_of(plugins: &[PluginViews]) -> Vec<SlotEntry> {
    let entry = |plugin: &PluginViews| {
        let name = plugin.pages.first().map(|page| page.plugin_name.clone());
        let (plugin_id, plugin_name) = (plugin.plugin_id.clone(), name.unwrap_or_default());
        plugin.meta.slots.clone().into_iter().map(move |slot| SlotEntry {
            plugin_id: plugin_id.clone(),
            plugin_name: plugin_name.clone(),
            place: slot.place,
            view: slot.view,
        })
    };
    plugins.iter().flat_map(entry).collect()
}

pub async fn entries(context: &CoreContext, lang: &str) -> Result<Vec<SlotEntry>, Refusal> {
    Ok(slots_of(&plugins(context, lang).await?))
}

/// Le compteur que rend une route de compteur : `{ "badge": { … } }` ; `null`, illisible : rien.
pub fn read_nav_badge(raw: &Value) -> Option<ViewBadge> {
    get(record(Some(raw))?, "badge").and_then(read_badge)
}

/// Les compteurs du moment.
pub async fn badges(context: &CoreContext, lang: &str) -> Result<Vec<NavBadge>, Refusal> {
    let plugins = plugins(context, lang).await?;
    let read = badges_of(context, &plugins, lang, |_| true).await;
    Ok(read.into_iter().map(|(_, badge)| badge).collect())
}

/// Les compteurs de ces extensions, chacun avec la sienne ; `wanted` : les pages que ce client montre. Une route qui ne
/// répond pas ne dit rien : jamais un refus pour les autres.
pub async fn badges_of(
    context: &CoreContext,
    plugins: &[PluginViews],
    lang: &str,
    wanted: impl Fn(&ViewPage) -> bool,
) -> Vec<(String, NavBadge)> {
    let mut out = Vec::new();
    for plugin in plugins {
        let shown = |nav: &str| {
            let page = plugin.pages.iter().find(|page| page.nav == nav);
            page.is_some_and(|page| !page.admin && !page.hidden && wanted(page))
        };
        for page in plugin.meta.pages.iter().filter(|page| shown(&page.nav)) {
            let Some(route) = &page.badge else { continue };
            let Ok(raw) = read_route(context, &plugin.plugin_id, route, lang).await else {
                continue;
            };
            out.extend(read_nav_badge(&raw).map(|badge| {
                let nav = page.nav.clone();
                (plugin.plugin_id.clone(), NavBadge { nav, badge })
            }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::extensions::pages::registry::read_plugin;

    fn plugin(views: &Value) -> Vec<PluginViews> {
        let raw = json!({ "pluginId": "recettes", "name": "Recettes", "navItems": [{ "path": "/recettes" }], "views": views });
        read_plugin(&raw, "fr").into_iter().collect()
    }

    #[test]
    fn an_extension_declares_where_it_goes_outside_its_pages() {
        let views = json!({ "contract": 1, "pages": [{ "nav": "/recettes", "view": "/views/hub", "badge": "/views/badge" }],
            "slots": [{ "place": "home", "view": "/views/slot/home" }, { "place": "title", "view": "/views/slot/title" }] });
        let slots = slots_of(&plugin(&views));
        assert_eq!(slots.len(), 2);
        assert_eq!(
            (slots[0].place, slots[0].view.as_str()),
            (ViewSlotPlace::Home, "/views/slot/home")
        );
        assert_eq!(
            (slots[1].plugin_id.as_str(), slots[1].plugin_name.as_str()),
            ("recettes", "Recettes")
        );
        assert_eq!(plugin(&views)[0].meta.pages[0].badge.as_deref(), Some("/views/badge"));
        // Une extension d'avant n'en déclare aucun.
        let before = json!({ "contract": 1, "pages": [{ "nav": "/recettes", "view": "/views/hub" }] });
        assert!(slots_of(&plugin(&before)).is_empty());
    }

    #[test]
    fn a_counter_says_nothing_when_it_cannot_be_read() {
        assert_eq!(
            read_nav_badge(&json!({ "badge": { "label": "3" } })).map(|badge| badge.label),
            Some("3".into())
        );
        assert!(read_nav_badge(&json!({ "badge": null })).is_none());
        assert!(read_nav_badge(&json!([])).is_none());
    }
}
