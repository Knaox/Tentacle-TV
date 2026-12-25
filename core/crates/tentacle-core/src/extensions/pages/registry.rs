//! Le REGISTRE des pages d'extension dessinées par l'app : ce que
//! `/api/plugins/active` dit des extensions de ce compte, réduit à celles qui
//! servent des vues (bloc `views`, capacité `plugins.views`). Gardé pour la
//! session : une vue ouverte y lit ses hôtes d'images et sa route de
//! génération. Aucun nom d'extension ici.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::kept;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::views::read::{get, read_line, record};
use crate::extensions::views::{ViewSource, ViewsMeta, read_plugin_views_meta};

/// La capacité du serveur qui porte le contrat des vues.
pub const VIEWS_CAPABILITY: &str = "plugins.views";

/// Une page d'extension que la navigation montre, dessinée par une vue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewPage")]
pub struct ViewPage {
    pub plugin_id: String,
    pub plugin_name: String,
    /// La route de l'app (le `path` de l'entrée `navItems`).
    pub nav: String,
    /// La route de la vue, sous la racine de l'extension.
    pub view: String,
    pub label: String,
    pub icon: Option<String>,
    pub admin: bool,
    pub primary: bool,
    pub hidden: bool,
    /// Les plateformes que la page déclare (`platforms` de l'entrée) ; vide : toutes.
    pub platforms: Vec<String>,
}

/// Une page a-t-elle sa place sur cette plateforme ? Sans déclaration : partout. Le BUREAU est
/// l'héritier du client web dans sa coquille (CEF affichait toute page déclarée pour le web, et
/// la page d'administration de chaque extension) : une page du web y a sa place.
pub fn page_on(platforms: &[String], platform: &str) -> bool {
    platforms.is_empty()
        || platforms.iter().any(|declared| declared == platform)
        || (platform == "desktop" && platforms.iter().any(|declared| declared == "web"))
}

/// Ce qu'on garde d'une extension qui sert des vues.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginViews {
    pub plugin_id: String,
    pub meta: ViewsMeta,
    pub pages: Vec<ViewPage>,
}

#[derive(Default)]
struct RegistryState {
    /// La séance dont c'est la liste, et la liste.
    plugins: Option<(Option<String>, Vec<PluginViews>)>,
}

fn remember(context: &CoreContext, plugins: Vec<PluginViews>) {
    let owner = kept::owner(context);
    context.with_state(|state: &mut RegistryState| state.plugins = Some((owner, plugins)));
}

/// Le nom d'une page : celui que l'extension a réglé, sinon ceux du manifeste dans la langue, sinon le nom de l'extension.
fn nav_label(item: &Value, lang: &str, fallback: &str) -> String {
    if let Some(label) = read_line(get(item, "label"), 40) {
        return label;
    }
    let labels = record(get(item, "labels"));
    let pick = |key: &str| labels.and_then(|labels| read_line(get(labels, key), 40));
    pick(lang)
        .or_else(|| pick("en"))
        .or_else(|| pick("fr"))
        .unwrap_or_else(|| fallback.to_owned())
}

/// Une extension de `/api/plugins/active`, si elle sert des vues.
pub fn read_plugin(raw: &Value, lang: &str) -> Option<PluginViews> {
    let plugin = record(Some(raw))?;
    let plugin_id = get(plugin, "pluginId").and_then(Value::as_str)?.to_owned();
    // Le nom propre (D-46) : jamais le `name` réécrit avec le nom d'onglet, ni son suffixe « — … ».
    let installed = read_line(get(plugin, "name"), 60).unwrap_or_default();
    let name = crate::extensions::names::proper_name(&plugin_id, &installed, None);
    let items: Vec<&Value> = get(plugin, "navItems")
        .and_then(Value::as_array)
        .map(|items| items.iter().collect())
        .unwrap_or_default();
    let nav_paths: Vec<String> = items
        .iter()
        .filter_map(|item| get(item, "path").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let meta = read_plugin_views_meta(get(plugin, "views"), &nav_paths)?;
    let pages = meta
        .pages
        .iter()
        .filter_map(|page| {
            let item = items
                .iter()
                .find(|item| get(item, "path").and_then(Value::as_str) == Some(page.nav.as_str()))?;
            let flag = |key| matches!(get(item, key), Some(Value::Bool(true)));
            Some(ViewPage {
                plugin_id: plugin_id.clone(),
                plugin_name: name.clone(),
                nav: page.nav.clone(),
                view: page.view.clone(),
                label: nav_label(item, lang, &name),
                icon: get(item, "icon")
                    .and_then(Value::as_str)
                    .filter(|icon| icon.len() <= 40)
                    .map(str::to_owned),
                admin: crate::extensions::text::js_truthy(get(item, "admin")),
                primary: !matches!(get(item, "primary"), Some(Value::Bool(false))),
                hidden: flag("hidden"),
                platforms: get(item, "platforms")
                    .and_then(Value::as_array)
                    .map(|list| {
                        list.iter()
                            .filter_map(Value::as_str)
                            .take(8)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default(),
            })
        })
        .collect();
    Some(PluginViews { plugin_id, meta, pages })
}

/// Le temps laissé au serveur pour DIRE ce qu'il sait faire, après l'ouverture d'une session.
const CAPABILITIES_WAIT_MS: u64 = 5_000;
const CAPABILITIES_STEP_MS: u64 = 50;

/// Une session vient de s'ouvrir : la configuration du serveur n'a pas encore répondu. Une app
/// qui demande ses pages à cet instant les croirait absentes (et garderait cette réponse) : on
/// attend que le fait soit établi — borné, puis on répond d'après ce qu'on sait.
async fn capabilities_settled(context: &CoreContext) {
    let mut waited = 0;
    while !context.capabilities.settled() && waited < CAPABILITIES_WAIT_MS {
        context.timers.wait(CAPABILITIES_STEP_MS).await;
        waited += CAPABILITIES_STEP_MS;
    }
}

/// Relit `/api/plugins/active` et garde les extensions qui servent des vues.
pub async fn refresh(context: &CoreContext, lang: &str) -> Result<Vec<PluginViews>, Refusal> {
    capabilities_settled(context).await;
    if !context.capabilities.server_has(VIEWS_CAPABILITY) {
        // Un serveur muet (éteint, qui redémarre) n'a pas dit qu'il n'avait aucune extension : la liste d'avant reste,
        // et l'appareil garde ses vues.
        if !context.capabilities.known() {
            return Err(Refusal("server_unavailable"));
        }
        remember(context, Vec::new());
        kept::keep_pages(context, &Value::Array(Vec::new()), &[]);
        return Ok(Vec::new());
    }
    let active: Value = context.tentacle()?.get("/api/plugins/active").await?;
    let plugins: Vec<PluginViews> = active
        .as_array()
        .map(|list| list.iter().filter_map(|raw| read_plugin(raw, lang)).collect())
        .unwrap_or_default();
    remember(context, plugins.clone());
    if active.is_array() {
        kept::keep_pages(context, &active, &plugins);
    }
    Ok(plugins)
}

/// Au lancement : la liste que l'appareil a gardée pour cette séance, en attendant celle du serveur. Une vue s'ouvre
/// alors sans attendre qu'il ait répondu ; `refresh` la remplace.
pub fn restore(context: &CoreContext, lang: &str) -> Option<Vec<PluginViews>> {
    if let Some(plugins) = known(context) {
        return Some(plugins);
    }
    let active = kept::pages(context)?;
    let plugins: Vec<PluginViews> = active
        .as_array()?
        .iter()
        .filter_map(|raw| read_plugin(raw, lang))
        .collect();
    remember(context, plugins.clone());
    Some(plugins)
}

/// Les extensions connues pour cette session (rien tant que ni `refresh` ni `restore` n'ont répondu).
pub fn known(context: &CoreContext) -> Option<Vec<PluginViews>> {
    let owner = kept::owner(context);
    context.read_state(|state: &RegistryState| {
        let (of, plugins) = state.plugins.as_ref()?;
        (*of == owner).then(|| plugins.clone())
    })
}

/// Ce qu'une lecture sait d'une extension (ses hôtes d'images), relu une fois si elle n'est pas connue.
pub async fn source_of(
    context: &CoreContext,
    plugin_id: &str,
    lang: &str,
) -> Result<(ViewSource, Option<String>), Refusal> {
    let plugins = match known(context) {
        Some(plugins) if plugins.iter().any(|plugin| plugin.plugin_id == plugin_id) => plugins,
        _ => refresh(context, lang).await?,
    };
    let plugin = plugins
        .into_iter()
        .find(|plugin| plugin.plugin_id == plugin_id)
        .ok_or(Refusal("view_unknown_plugin"))?;
    let source = ViewSource {
        plugin_id: plugin.plugin_id,
        image_hosts: plugin.meta.image_hosts,
    };
    Ok((source, plugin.meta.generation))
}

#[cfg(test)]
mod tests {
    use super::page_on;

    fn declared(list: &[&str]) -> Vec<String> {
        list.iter().map(|platform| (*platform).to_owned()).collect()
    }

    #[test]
    fn the_desktop_shows_the_pages_declared_for_the_web() {
        assert!(page_on(&declared(&[]), "tv"));
        assert!(page_on(&declared(&["web", "desktop"]), "desktop"));
        // Une page d'administration déclarée pour le web seul : le bureau la montrait dans CEF.
        assert!(page_on(&declared(&["web"]), "desktop"));
        // Les autres clients ne changent pas : le mobile ne prend pas une page du web.
        assert!(!page_on(&declared(&["web"]), "mobile"));
        assert!(!page_on(&declared(&["mobile"]), "desktop"));
    }
}
