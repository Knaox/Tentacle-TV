//! Les extensions que la vue d'ensemble recommande, et où chacune en est sur ce serveur — en logique
//! pure (`recommendedPlugins.ts`). Rien ici ne sait ce que fait une extension : l'état se lit dans la
//! liste des installées et dans le catalogue, les mots dans `adminRecommended` (`rec_<pluginId>_*`).
use serde_json::Value;

use crate::plugins::{flag, text};

/// Une extension recommandée : son identifiant et le nombre d'avantages listés
/// (`rec_<pluginId>_benefit1…n`).
#[derive(Clone, Debug, PartialEq)]
pub struct Recommended {
    pub plugin_id: String,
    pub benefits: usize,
}

const KEYS: &str = "adminRecommended:rec_";

/// Les extensions que les TEXTES recommandent — aucun identifiant n'est écrit dans le code (F-13) :
/// chaque `adminRecommended:rec_<pluginId>_name` en est une, ses avantages sont les
/// `rec_<pluginId>_benefit<n>` qui se suivent depuis 1. `keys` : les clés de ce préfixe
/// (`i18n::keys_with_prefix`), dans l'ordre où les cartes se montrent.
pub fn recommended(keys: &[&str]) -> Vec<Recommended> {
    let has = |key: String| keys.iter().any(|known| *known == key);
    keys.iter()
        .filter_map(|key| key.strip_prefix(KEYS)?.strip_suffix("_name"))
        .filter(|id| !id.is_empty())
        .map(|id| Recommended {
            plugin_id: id.to_owned(),
            benefits: (1..).take_while(|n| has(format!("{KEYS}{id}_benefit{n}"))).count(),
        })
        .collect()
}

/// Les extensions recommandées, lues dans les textes de la langue courante.
pub fn recommended_now() -> Vec<Recommended> {
    let lang = tentacle_gpui_kit::i18n::current_lang();
    recommended(&tentacle_gpui_kit::i18n::keys_with_prefix(lang, KEYS))
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Loading,
    CatalogError,
    NotFound,
    /// L'entrée du catalogue, de quoi l'installer.
    Missing(Value),
    Disabled(Value),
    Restart(Value),
    Failed(Value),
    Setup(Value),
    Ready(Value),
}

impl Status {
    /// La pastille : (ton, clé `adminRecommended:`) ; rien tant qu'on ne sait pas.
    pub fn pill(&self) -> Option<(&'static str, &'static str)> {
        Some(match self {
            Status::Loading | Status::CatalogError | Status::NotFound => return None,
            Status::Missing(_) => ("neutral", "statusMissing"),
            Status::Disabled(_) => ("neutral", "statusDisabled"),
            Status::Restart(_) => ("warning", "statusRestart"),
            Status::Failed(_) => ("error", "statusFailed"),
            Status::Setup(_) => ("warning", "statusSetup"),
            Status::Ready(_) => ("success", "statusReady"),
        })
    }
}

/// Installé ou non, actif ou non, chargé ou non, branché ou non — dans cet ordre : un plugin coupé
/// n'a pas à dire qu'il attend un redémarrage, et un plugin dont le module serveur ne tourne pas ne
/// peut pas encore se tester. Branché = son intégration active (`config.enabled`).
/// `catalog` : `None` tant qu'il n'a pas répondu ; `catalog_failed` : il a refusé.
pub fn status(plugin_id: &str, installed: Option<&[Value]>, catalog: Option<&[Value]>, catalog_failed: bool) -> Status {
    let Some(installed) = installed else {
        return Status::Loading;
    };
    let Some(plugin) = installed.iter().find(|plugin| text(plugin, "pluginId") == plugin_id) else {
        return match catalog {
            None if catalog_failed => Status::CatalogError,
            None => Status::Loading,
            Some(catalog) => catalog
                .iter()
                .find(|entry| text(entry, "pluginId") == plugin_id)
                .map_or(Status::NotFound, |entry| Status::Missing(entry.clone())),
        };
    };
    let plugin = plugin.clone();
    if !flag(&plugin, "enabled") {
        Status::Disabled(plugin)
    } else if plugin.pointer("/serverModule/state").and_then(Value::as_str) == Some("failed") {
        Status::Failed(plugin)
    } else if flag(&plugin, "restartRequired") {
        Status::Restart(plugin)
    } else if plugin.pointer("/config/enabled") == Some(&Value::Bool(true)) {
        Status::Ready(plugin)
    } else {
        Status::Setup(plugin)
    }
}

fn nav_items(plugin: &Value) -> impl Iterator<Item = &Value> {
    plugin.get("navItems").and_then(Value::as_array).into_iter().flatten()
}

/// La page d'administration du plugin, s'il en déclare une (convention `/admin/plugins/<id>`).
pub fn admin_path(plugin: &Value) -> Option<String> {
    nav_items(plugin)
        .any(|item| flag(item, "admin"))
        .then(|| format!("/admin/plugins/{}", text(plugin, "pluginId")))
}

/// Sa page principale, pour « Ouvrir » une fois branché : la première, hors administration, que le
/// bureau sert (`desktop`, sinon `web` : le bureau rend le client web).
pub fn main_path(plugin: &Value) -> Option<String> {
    nav_items(plugin)
        .find(|item| {
            !flag(item, "admin")
                && item
                    .get("platforms")
                    .and_then(Value::as_array)
                    .is_some_and(|platforms| platforms.iter().any(|p| p == "web" || p == "desktop"))
        })
        .and_then(|item| item.get("path").and_then(Value::as_str))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn one(plugin: Value) -> Status {
        status("ext-a", Some(&[plugin]), None, false)
    }

    #[test]
    fn the_texts_say_which_extensions_are_recommended() {
        let keys = [
            "adminRecommended:rec_ext-a_benefit1",
            "adminRecommended:rec_ext-a_benefit2",
            "adminRecommended:rec_ext-a_benefit4",
            "adminRecommended:rec_ext-a_name",
            "adminRecommended:rec_ext-a_pitch",
            "adminRecommended:rec_ext_b_name",
            "adminRecommended:rec__name",
        ];
        let found = recommended(&keys);
        assert_eq!(
            found,
            vec![
                Recommended {
                    plugin_id: "ext-a".into(),
                    benefits: 2
                },
                Recommended {
                    plugin_id: "ext_b".into(),
                    benefits: 0
                },
            ]
        );
        assert!(recommended(&[]).is_empty());
    }

    #[test]
    fn missing_then_found_or_not_in_the_catalog() {
        assert_eq!(status("ext-a", None, None, false), Status::Loading);
        assert_eq!(status("ext-a", Some(&[]), None, false), Status::Loading);
        assert_eq!(status("ext-a", Some(&[]), None, true), Status::CatalogError);
        assert_eq!(status("ext-a", Some(&[]), Some(&[]), false), Status::NotFound);
        let entry = json!({ "pluginId": "ext-a", "version": "1.2.0" });
        assert_eq!(
            status("ext-a", Some(&[]), Some(std::slice::from_ref(&entry)), false),
            Status::Missing(entry)
        );
    }

    #[test]
    fn the_order_off_failed_restart_then_plugged() {
        let off = json!({ "pluginId": "ext-a", "enabled": false, "restartRequired": true });
        assert!(matches!(one(off), Status::Disabled(_)));
        let failed = json!({ "pluginId": "ext-a", "enabled": true, "restartRequired": true, "serverModule": { "state": "failed" } });
        assert!(matches!(one(failed), Status::Failed(_)));
        let restart = json!({ "pluginId": "ext-a", "enabled": true, "restartRequired": true });
        assert!(matches!(one(restart), Status::Restart(_)));
        let setup = json!({ "pluginId": "ext-a", "enabled": true, "config": { "enabled": "yes" } });
        assert!(matches!(one(setup), Status::Setup(_)));
        let ready = json!({ "pluginId": "ext-a", "enabled": true, "config": { "enabled": true } });
        assert_eq!(one(ready.clone()).pill(), Some(("success", "statusReady")));
    }

    #[test]
    fn its_pages_come_from_its_navigation() {
        let plugin = json!({ "pluginId": "ext-a", "navItems": [
            { "admin": true, "path": "/x", "platforms": ["web"] },
            { "path": "/tv-only", "platforms": ["tv"] },
            { "path": "/discover", "platforms": ["web", "mobile"] }
        ] });
        assert_eq!(admin_path(&plugin).as_deref(), Some("/admin/plugins/ext-a"));
        assert_eq!(main_path(&plugin).as_deref(), Some("/discover"));
        assert_eq!(admin_path(&json!({ "pluginId": "ext-a" })), None);
    }
}
