//! Les tables de textes générées (`generated/{fr,en}.json`).
//!
//! - Bureau (natif) : EMBARQUÉES, lues une fois, à la première demande.
//! - Web (wasm) : chargées au démarrage, la langue courante seulement
//!   (`install`) — le paquet ne porte pas les deux tables (~240 Kio en brotli).
//!   Une autre langue se charge quand on la choisit (`tentacle-app`, démarrage).

use std::collections::HashMap;
use std::sync::OnceLock;

use super::Lang;

static FR: OnceLock<HashMap<String, String>> = OnceLock::new();
static EN: OnceLock<HashMap<String, String>> = OnceLock::new();

fn cell(lang: Lang) -> &'static OnceLock<HashMap<String, String>> {
    match lang {
        Lang::Fr => &FR,
        Lang::En => &EN,
    }
}

/// La table d'une langue, si elle est là.
fn table(lang: Lang) -> Option<&'static HashMap<String, String>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let source = match lang {
            Lang::Fr => include_str!("../../../../../ui/crates/tentacle-shell/src/i18n/generated/fr.json"),
            Lang::En => include_str!("../../../../../ui/crates/tentacle-shell/src/i18n/generated/en.json"),
        };
        // Une table illisible (jamais vu : elle est générée et vérifiée) est
        // vide : l'écran montre les clés plutôt que de s'arrêter.
        Some(cell(lang).get_or_init(|| serde_json::from_str(source).unwrap_or_default()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        cell(lang).get()
    }
}

/// Le texte d'une clé complète (`espace:chemin`), s'il existe dans cette langue.
pub fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    table(lang)?.get(key).map(String::as_str)
}

/// Les clés d'une langue qui commencent par `prefix` (`espace:début`), triées — pour une liste que les
/// TEXTES décident sans qu'aucun identifiant soit écrit dans le code (les extensions recommandées de
/// l'administration : `adminRecommended:rec_<pluginId>_name`, F-13).
pub fn keys_with_prefix(lang: Lang, prefix: &str) -> Vec<&'static str> {
    let Some(table) = table(lang) else {
        return Vec::new();
    };
    let mut keys: Vec<&'static str> = table
        .keys()
        .filter(|key| key.starts_with(prefix))
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}
