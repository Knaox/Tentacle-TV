//! La NAVIGATION d'une extension, réglée à l'exécution (capacité serveur
//! `plugins.navigation`) : le nom de chacune de ses pages et sa place — dans
//! la barre principale, dans « Plus », ou nulle part. Pendant de
//! `packages/shared/src/plugins/pluginNavigation.ts`, à l'identique. Aucun
//! nom d'extension ici : le contrat est générique.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::text::{field, js_truthy, object_like, safe_path};
use crate::text::is_js_whitespace;

/// Un nom de page : court — il tient dans un onglet de la barre.
pub const PLUGIN_NAV_LABEL_MAX: usize = 40;
/// Au-delà, la réponse de l'extension n'est pas lue : une barre n'a pas cent pages.
pub const PLUGIN_NAV_ITEMS_MAX: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtNavigationItem")]
pub struct NavigationItem {
    /// Une entrée NON admin des `navItems` du manifeste ; toute autre est ignorée.
    pub path: String,
    /// Le nom choisi, ou `null` : les libellés du manifeste.
    pub label: Option<String>,
    /// Dans la barre principale par défaut (`true`), ou dans « Plus » seulement.
    pub primary: bool,
    /// Masquée de toute la navigation (sa route reste) ; posé seulement quand c'est vrai.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hidden: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtNavigationDoc")]
pub struct NavigationDoc {
    pub items: Vec<NavigationItem>,
}

/// Le chemin d'une route d'extension, ou rien s'il n'est pas sûr.
pub fn safe_navigation_path(value: Option<&Value>) -> Option<String> {
    safe_path(value).map(str::to_owned)
}

/// La route `navigation` déclarée par un manifeste, ou rien.
pub fn read_navigation_route(manifest: Option<&Value>) -> Option<String> {
    safe_navigation_path(field(object_like(manifest)?, "navigation"))
}

/// Un nom de page, en TEXTE NU : espaces resserrés, bornes rognées ; refusé
/// s'il est vide, trop long, ou porte un caractère de contrôle ou de balisage.
pub fn normalize_nav_label(value: Option<&Value>) -> Option<String> {
    let mut text = String::new();
    let mut in_space = false;
    for character in value?.as_str()?.chars() {
        if is_js_whitespace(character) {
            in_space = true;
        } else {
            if in_space && !text.is_empty() {
                text.push(' ');
            }
            in_space = false;
            text.push(character);
        }
    }
    let control = |character: char| (character as u32) < 0x20 || character as u32 == 0x7f;
    let refused = text.is_empty()
        || text.chars().count() > PLUGIN_NAV_LABEL_MAX
        || text
            .chars()
            .any(|character| matches!(character, '<' | '>') || control(character));
    (!refused).then_some(text)
}

/// Une réponse de la route, lue sans rien croire ; rien si sa forme n'est pas celle du contrat.
pub fn read_navigation_doc(raw: Option<&Value>) -> Option<NavigationDoc> {
    let items = field(object_like(raw)?, "items")?.as_array()?;
    if items.len() > PLUGIN_NAV_ITEMS_MAX {
        return None;
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let item = object_like(Some(item))?;
        let path = safe_navigation_path(field(item, "path"))?;
        let primary = field(item, "primary")?.as_bool()?;
        let hidden = match field(item, "hidden") {
            None => false,
            Some(Value::Bool(hidden)) => *hidden,
            Some(_) => return None,
        };
        let label = match field(item, "label") {
            None | Some(Value::Null) => None,
            Some(label) => Some(normalize_nav_label(Some(label))?),
        };
        out.push(NavigationItem {
            path,
            label,
            primary,
            hidden: hidden.then_some(true),
        });
    }
    Some(NavigationDoc { items: out })
}

/// Une page des `navItems` est-elle MASQUÉE de la navigation ? Seul `true` le dit.
pub fn is_plugin_nav_hidden(nav: &Value) -> bool {
    field(nav, "hidden").and_then(Value::as_bool) == Some(true)
}

/// Les `navItems` du manifeste, avec ce que l'extension a réglé : `primary`
/// (et `hidden`) sur chaque page qu'elle décrit, et son nom choisi à la place
/// des libellés. Une entrée d'administration ne bouge jamais ; une page que le
/// document ne décrit pas reste telle quelle.
pub fn merge_navigation(nav_items: &[Value], doc: Option<&NavigationDoc>) -> Vec<Value> {
    let Some(doc) = doc else { return nav_items.to_vec() };
    nav_items
        .iter()
        .map(|nav| {
            let described = || {
                let path = field(nav, "path")?.as_str()?;
                // Deux entrées du même chemin : la dernière l'emporte (une `Map` de JavaScript).
                doc.items.iter().rev().find(|item| item.path == path)
            };
            let set = if js_truthy(field(nav, "admin")) {
                None
            } else {
                described()
            };
            let (Some(set), Some(fields)) = (set, nav.as_object()) else {
                return nav.clone();
            };
            let mut merged: Map<String, Value> = fields.clone();
            // Un `hidden` du manifeste ne survit pas au document : la page décrite a SA place, et elle seule.
            merged.remove("hidden");
            if let Some(label) = &set.label {
                merged.remove("labels");
                merged.insert("label".to_owned(), Value::from(label.as_str()));
            }
            let hidden = set.hidden == Some(true);
            merged.insert("primary".to_owned(), Value::Bool(!hidden && set.primary));
            if hidden {
                merged.insert("hidden".to_owned(), Value::Bool(true));
            }
            Value::Object(merged)
        })
        .collect()
}
