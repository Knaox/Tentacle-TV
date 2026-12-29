//! LA LISTE DES EXTENSIONS d'un téléphone : celles qui servent des vues et celles qui n'ont qu'une page web, dans l'ordre du
//! serveur. Une seule composition pour l'onglet, son menu, ses rubriques, un lien et une notification.
//!
//! - Une page MASQUÉE par son extension n'est pas une rubrique ; un lien l'ouvre toujours (`pages`).
//! - Une page est « web » quand la liste est ÉTABLIE et que l'extension ne la sert pas en vue. Un serveur lent ou muet n'a rien
//!   dit : `ExtensionList` est refusée, et ce que l'appareil a gardé (`established: false`) ne prouve jamais une absence.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::MOBILE;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::names::proper_name;
use crate::extensions::navigation::is_plugin_nav_hidden;
use crate::extensions::pages::kept;
use crate::extensions::pages::registry::{self, VIEWS_CAPABILITY, ViewPage, nav_label, page_on, read_plugin};
use crate::extensions::pages::slots::slots_of;
use crate::extensions::remote::active;
use crate::extensions::text::{field, object_like};
use crate::extensions::titles::{plugin_id, title_provider};
use crate::freshness::{Subject, stale};
use crate::session::SessionMode;

/// Une page d'extension que cet appareil sait ouvrir.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExtensionPage {
    /// `<extension>:<chemin>` : le nom de la rubrique dans une adresse de l'app.
    pub id: String,
    pub plugin_id: String,
    /// Le nom court de l'extension, jamais sa devise.
    pub plugin_name: String,
    pub path: String,
    pub label: String,
    pub icon: Option<String>,
    /// La vue que l'app dessine ; absente : sa page web, si la liste est établie.
    pub view: Option<ViewPage>,
}

/// Une extension dans la navigation : ses rubriques, dans l'ordre de son manifeste.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExtensionGroup {
    pub plugin_id: String,
    pub name: String,
    /// L'icône que l'extension veut pour son onglet.
    pub icon: Option<String>,
    pub sections: Vec<ExtensionPage>,
}

/// L'onglet. Une seule extension : il porte son nom et y mène ; plusieurs : il ouvre leur menu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExtensionTab {
    pub visible: bool,
    /// `null` : « Extensions », dans les mots de l'app.
    pub label: Option<String>,
    pub icon: Option<String>,
    pub many: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExtensionList {
    /// Le serveur l'a dit : ce qui n'y est pas n'existe pas.
    pub established: bool,
    pub tab: ExtensionTab,
    pub plugins: Vec<ExtensionGroup>,
    /// Toutes les pages qu'un lien peut ouvrir, les masquées comprises.
    pub pages: Vec<ExtensionPage>,
    /// Les extensions dont le code web est à garder prêt : une de leurs pages au moins n'a pas de vue.
    pub web_code: Vec<String>,
    /// L'extension qui connaît les titres que la bibliothèque n'a pas.
    pub titles: Option<String>,
}

/// Le nom d'une icône : celles des anciens manifestes, dessinées en un caractère, avaient un sens.
fn icon_name(raw: Option<&Value>) -> Option<String> {
    let name = raw
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty() && name.len() <= 40)?;
    Some(
        match name {
            "✦" => "compass",
            "☰" => "list",
            "▥" => "bar-chart-2",
            other => other,
        }
        .to_owned(),
    )
}

/// Ce qu'une extension donne à voir ici, et si elle vient avec une page web.
struct Known {
    group: ExtensionGroup,
    pages: Vec<ExtensionPage>,
    web: bool,
}

fn known(raw: &Value, lang: &str, views: bool) -> Option<Known> {
    let plugin = object_like(Some(raw))?;
    let id = plugin_id(raw)?;
    let on = |name: &str| field(plugin, name).and_then(Value::as_bool) == Some(true);
    let web = on("hasBundle") && on("configEnabled");
    let served = if views { read_plugin(raw, lang) } else { None };
    let served: Vec<ViewPage> = served.map(|plugin| plugin.pages).unwrap_or_default();
    let name = proper_name(
        id,
        field(plugin, "name").and_then(Value::as_str).unwrap_or_default(),
        None,
    );
    let mut group = ExtensionGroup {
        plugin_id: id.to_owned(),
        name: name.clone(),
        icon: icon_name(field(plugin, "tab").and_then(|tab| field(tab, "icon"))),
        sections: Vec::new(),
    };
    let mut pages = Vec::new();
    for item in field(plugin, "navItems")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(path) = field(item, "path").and_then(Value::as_str) else {
            continue;
        };
        let view = served
            .iter()
            .find(|page| page.nav == path && !page.admin && page_on(&page.platforms, MOBILE));
        // Une page web se publie pour le mobile en le DISANT ; une vue sans plateforme vaut partout.
        let published = field(item, "platforms")
            .and_then(Value::as_array)
            .is_some_and(|platforms| platforms.iter().any(|platform| platform.as_str() == Some(MOBILE)));
        if view.is_none() && !(web && published) {
            continue;
        }
        let page = ExtensionPage {
            id: format!("{id}:{path}"),
            plugin_id: id.to_owned(),
            plugin_name: name.clone(),
            path: path.to_owned(),
            label: nav_label(item, lang, &name),
            icon: icon_name(field(item, "icon")),
            view: view.cloned(),
        };
        if !is_plugin_nav_hidden(item) {
            group.sections.push(page.clone());
        }
        pages.push(page);
    }
    (!pages.is_empty()).then_some(Known { group, pages, web })
}

/// La liste d'après ce que le serveur a dit. PUR. `views` : il relaie les vues.
pub fn compose(raw: &[Value], lang: &str, views: bool, established: bool) -> ExtensionList {
    let all: Vec<Known> = raw.iter().filter_map(|plugin| known(plugin, lang, views)).collect();
    // Celles qui n'ont que des vues viennent après, comme toujours.
    let (web, only): (Vec<Known>, Vec<Known>) = all.into_iter().partition(|plugin| plugin.web);
    let mut list = ExtensionList {
        established,
        titles: title_provider(raw).map(|provider| provider.plugin_id),
        ..ExtensionList::default()
    };
    for plugin in web.into_iter().chain(only) {
        if plugin.web && established && plugin.pages.iter().any(|page| page.view.is_none()) {
            list.web_code.push(plugin.group.plugin_id.clone());
        }
        list.pages.extend(plugin.pages);
        if !plugin.group.sections.is_empty() {
            list.plugins.push(plugin.group);
        }
    }
    list.tab = tab_of(&list.plugins);
    list
}

/// Le nom vient de l'extension, jamais d'une de ses pages : « Demandes » laisserait croire que l'onglet n'a qu'elle.
fn tab_of(plugins: &[ExtensionGroup]) -> ExtensionTab {
    let only = plugins.first().filter(|_| plugins.len() == 1);
    ExtensionTab {
        visible: !plugins.is_empty(),
        label: only.map(|plugin| plugin.name.clone()),
        icon: only.and_then(|plugin| {
            let first = || plugin.sections.first().and_then(|section| section.icon.clone());
            plugin.icon.clone().or_else(first)
        }),
        many: plugins.len() > 1,
    }
}

/// La liste, relue chez le serveur. Un serveur qui n'a pas dit ce qu'il sait faire est redemandé d'abord.
pub async fn read(context: &CoreContext, lang: &str) -> Result<ExtensionList, Refusal> {
    match context.session.mode() {
        None => return Err(Refusal("no_session")),
        // Sans serveur Tentacle, il n'y a pas d'extension : c'est établi.
        Some(SessionMode::Direct) => {
            return Ok(ExtensionList {
                established: true,
                ..ExtensionList::default()
            });
        }
        Some(SessionMode::Server) => {}
    }
    if context.capabilities.settled() && !context.capabilities.known() {
        crate::capabilities::refresh_now(context).await;
    }
    let before = registry::restore(context, lang).map(|plugins| slots_of(&plugins));
    let served = registry::refresh(context, lang).await?;
    let views = context.capabilities.server_has(VIEWS_CAPABILITY);
    let raw = if views {
        active::read(context).await?
    } else {
        active::reread(context).await?
    };
    // Une extension qui pose une rangée sur l'accueil vient d'être apprise : l'accueil la prend sans qu'on y revienne.
    if before.unwrap_or_default() != slots_of(&served) {
        stale::after(context, &[Subject::Home]);
    }
    Ok(compose(&raw, lang, views, true))
}

/// Ce que l'appareil en a gardé pour cette séance : les pages servies en vues.
pub fn kept(context: &CoreContext, lang: &str) -> Option<ExtensionList> {
    registry::restore(context, lang)?;
    let raw = kept::pages(context)?;
    Some(compose(raw.as_array()?, lang, true, false))
}

/// La liste telle que la séance la connaît, relue si elle a vieilli : pour une décision (un lien, une notification).
pub async fn current(context: &CoreContext, lang: &str) -> Result<ExtensionList, Refusal> {
    match context.session.mode() {
        None => return Err(Refusal("no_session")),
        Some(SessionMode::Direct) => return read(context, lang).await,
        Some(SessionMode::Server) => {}
    }
    let raw = active::read(context).await?;
    let views = !context.capabilities.known() || context.capabilities.server_has(VIEWS_CAPABILITY);
    Ok(compose(&raw, lang, views, context.capabilities.known()))
}
