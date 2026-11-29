//! Les ENTRÉES DE NAVIGATION des pages d'extension, telles que la barre les montre : les pages
//! que la navigation offre à ce compte (ni administration, ni page masquée par son extension), et
//! pour chacune sa place — dans la barre principale, ou dans « Plus » seulement.
//!
//! La règle est celle de l'ancien web (`hooks/pluginNavPins.ts`), à la lettre :
//! - l'extension dit si la page a sa place dans la barre (`primary`, réglé par son
//!   administration) ; `primary: false` : jamais dans la barre, elle ne s'y épingle pas ;
//! - sinon elle y est, sauf si l'APPAREIL l'en a retirée (`pluginsUnpinned` du document
//!   `tentacle_pinned_nav`, la liste d'avant, reprise telle quelle) ;
//! - `pluginsPinned` (une liste d'avant le 26/10) est gardée sans effet.
//!
//! La clé d'une page : `<extension>:<chemin>` — celle que l'ancien web écrivait. Les clés et les
//! champs du document traversent : ils ne se renomment jamais. Aucun nom d'extension ici.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::registry::{self, ViewPage, page_on};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::nav_bar::rules::PINNED_NAV_KEY;

/// Une page d'extension dans la navigation du compte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewNavEntry")]
pub struct NavEntry {
    /// `<extension>:<chemin>` : la clé de l'épingle.
    pub key: String,
    pub plugin_id: String,
    pub plugin_name: String,
    /// La route de l'app.
    pub nav: String,
    pub label: String,
    pub icon: Option<String>,
    /// Dans la barre principale (sinon dans « Plus » seulement).
    pub in_bar: bool,
    /// L'appareil peut l'épingler ou la retirer (l'extension ne la cache pas de la barre).
    pub pinnable: bool,
}

/// La clé d'une page dans les épingles de l'appareil.
pub fn nav_key(plugin_id: &str, path: &str) -> String {
    format!("{plugin_id}:{path}")
}

fn key_list(document: Option<&Value>, field: &str) -> Vec<String> {
    document
        .and_then(|document| document.get(field))
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

fn document(raw: Option<&str>) -> Option<Value> {
    raw.and_then(|raw| serde_json::from_str::<Value>(raw).ok())
        .filter(Value::is_object)
}

/// Les pages que l'appareil a retirées de la barre (`readKeyList` : ce qui n'est pas un texte s'ignore).
pub fn unpinned_keys(raw: Option<&str>) -> Vec<String> {
    key_list(document(raw).as_ref(), "pluginsUnpinned")
}

/// La page est-elle dans la barre ? (`isPluginNavPinnedBy`.)
pub fn in_bar(unpinned: &[String], key: &str, primary: bool) -> bool {
    primary && !unpinned.iter().any(|known| known == key)
}

/// Le document après le geste « dans la barre : `on` » ; une page que l'extension cache de la barre
/// ne bouge pas. Le reste du document (Ma liste, Mes favoris…) est gardé. (`withPluginNavPinned`.)
pub fn with_pinned(raw: Option<&str>, key: &str, on: bool, primary: bool) -> Option<String> {
    if !primary {
        return None;
    }
    let mut value = document(raw).unwrap_or_else(|| serde_json::json!({}));
    let mut unpinned: Vec<String> = key_list(Some(&value), "pluginsUnpinned")
        .into_iter()
        .filter(|known| known != key)
        .collect();
    if !on {
        unpinned.push(key.to_owned());
    }
    let pinned: Vec<String> = key_list(Some(&value), "pluginsPinned")
        .into_iter()
        .filter(|known| known != key)
        .collect();
    value["pluginsUnpinned"] = Value::from(unpinned);
    value["pluginsPinned"] = Value::from(pinned);
    Some(value.to_string())
}

/// Les entrées d'après les pages servies et les épingles de l'appareil.
pub fn entries_of(pages: &[ViewPage], platform: &str, raw_pins: Option<&str>) -> Vec<NavEntry> {
    let unpinned = unpinned_keys(raw_pins);
    pages
        .iter()
        .filter(|page| !page.admin && !page.hidden && page_on(&page.platforms, platform))
        .map(|page| {
            let key = nav_key(&page.plugin_id, &page.nav);
            NavEntry {
                in_bar: in_bar(&unpinned, &key, page.primary),
                pinnable: page.primary,
                key,
                plugin_id: page.plugin_id.clone(),
                plugin_name: page.plugin_name.clone(),
                nav: page.nav.clone(),
                label: page.label.clone(),
                icon: page.icon.clone(),
            }
        })
        .collect()
}

async fn pins(context: &CoreContext) -> Result<Option<String>, Refusal> {
    context
        .services
        .store
        .get(PINNED_NAV_KEY)
        .await
        .map_err(|error| Refusal(error.code()))
}

async fn pages(context: &CoreContext, lang: &str) -> Result<Vec<ViewPage>, Refusal> {
    // Sans serveur Tentacle (direct) : aucune extension, donc aucune entrée — sans refus.
    if context
        .session
        .current()
        .is_some_and(|session| session.server.is_none())
    {
        return Ok(Vec::new());
    }
    // Ce que la session sait déjà des extensions suffit (`viewPages` vient de le relire) ; sinon on lit.
    let plugins = match registry::known(context) {
        Some(plugins) => plugins,
        None => registry::refresh(context, lang).await?,
    };
    Ok(plugins.into_iter().flat_map(|plugin| plugin.pages).collect())
}

/// Les entrées de navigation du compte, sur cette plateforme.
pub async fn entries(context: &CoreContext, lang: &str, platform: &str) -> Result<Vec<NavEntry>, Refusal> {
    let pages = pages(context, lang).await?;
    Ok(entries_of(&pages, platform, pins(context).await?.as_deref()))
}

/// Épingle une page dans la barre ou l'en retire, puis rend les entrées.
pub async fn pin(
    context: &CoreContext,
    lang: &str,
    platform: &str,
    key: &str,
    on: bool,
) -> Result<Vec<NavEntry>, Refusal> {
    let pages = pages(context, lang).await?;
    let raw = pins(context).await?;
    let page = pages
        .iter()
        .find(|page| !page.admin && !page.hidden && nav_key(&page.plugin_id, &page.nav) == key)
        .ok_or(Refusal("view_not_found"))?;
    if let Some(next) = with_pinned(raw.as_deref(), key, on, page.primary) {
        context
            .services
            .store
            .set(PINNED_NAV_KEY, &next)
            .await
            .map_err(|error| Refusal(error.code()))?;
        return Ok(entries_of(&pages, platform, Some(&next)));
    }
    Ok(entries_of(&pages, platform, raw.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(plugin: &str, nav: &str, primary: bool, hidden: bool, admin: bool) -> ViewPage {
        ViewPage {
            plugin_id: plugin.to_owned(),
            plugin_name: "Démo".to_owned(),
            nav: nav.to_owned(),
            view: "/views/x".to_owned(),
            label: "Page".to_owned(),
            icon: None,
            admin,
            primary,
            hidden,
            platforms: Vec::new(),
        }
    }

    #[test]
    fn a_page_is_in_the_bar_unless_its_extension_or_the_device_says_otherwise() {
        let pages = [
            page("demo", "/discover", true, false, false),
            page("demo", "/more", false, false, false),
            page("demo", "/hidden", true, true, false),
            page("demo", "/admin/plugins/demo", true, false, true),
        ];
        let entries = entries_of(&pages, "desktop", None);
        let seen: Vec<(&str, bool, bool)> = entries
            .iter()
            .map(|entry| (entry.key.as_str(), entry.in_bar, entry.pinnable))
            .collect();
        // Ni la page masquée, ni celle d'administration ; `primary: false` : « Plus » seulement.
        assert_eq!(seen, [("demo:/discover", true, true), ("demo:/more", false, false)]);
        let unpinned = r#"{"watchlist":true,"pluginsUnpinned":["demo:/discover", 3]}"#;
        assert!(!entries_of(&pages, "desktop", Some(unpinned))[0].in_bar);
    }

    #[test]
    fn pinning_rewrites_the_two_lists_and_keeps_the_rest_of_the_document() {
        let raw = r#"{"watchlist":true,"pluginsUnpinned":["a:/x"],"pluginsPinned":["demo:/discover","b:/y"]}"#;
        let off = with_pinned(Some(raw), "demo:/discover", false, true).unwrap_or_default();
        let value: Value = serde_json::from_str(&off).unwrap_or_default();
        assert_eq!(value["watchlist"], true);
        assert_eq!(value["pluginsUnpinned"], serde_json::json!(["a:/x", "demo:/discover"]));
        assert_eq!(value["pluginsPinned"], serde_json::json!(["b:/y"]));
        let on = with_pinned(Some(&off), "demo:/discover", true, true).unwrap_or_default();
        assert_eq!(unpinned_keys(Some(&on)), ["a:/x"]);
        // Une page que son extension cache de la barre ne s'épingle pas : rien n'est écrit.
        assert_eq!(with_pinned(Some(raw), "demo:/more", true, false), None);
        // Un document abîmé vaut « rien de retiré ».
        assert!(unpinned_keys(Some("{abîmé")).is_empty());
        assert!(in_bar(&[], "demo:/discover", true));
        assert!(!in_bar(&[], "demo:/more", false));
    }
}
