//! LA PORTE DES TITRES HORS BIBLIOTHÈQUE (D-45, décision de Damien du 23/11) :
//! un titre que la bibliothèque n'a pas ne se MONTRE que si une extension de
//! demande est active, configurée, et déclare son contrat `titles` — sans
//! elle, la carte ne mènerait nulle part. Ni dans « Pour vous », ni sur
//! l'accueil, ni dans la une, ni dans la recherche.
//!
//! - en direct (aucun serveur Tentacle) : jamais ;
//! - avec un serveur : `/api/plugins/active` lu au nom du compte (`title_provider`) ;
//! - liste illisible : fermé à l'échec, aucun titre hors bibliothèque.
//!
//! La liste est gardée par session (adresse du serveur + compte) cinq minutes
//! (`remote::active`) : une extension qu'on allume se voit à la visite suivante.

use serde_json::Value;

use super::remote::active::active_plugins;
use super::titles::title_provider;
use crate::context::CoreContext;

/// La règle PURE : la liste des extensions actives déclare-t-elle une source de titres ?
pub fn external_titles_shown(active: Option<&Value>) -> bool {
    active
        .and_then(Value::as_array)
        .is_some_and(|plugins| title_provider(plugins).is_some())
}

/// Les titres hors bibliothèque se montrent-ils dans CETTE session ? (la liste des extensions
/// est celle de `remote::active` : lue au nom du compte, gardée cinq minutes.)
pub async fn external_titles_allowed(context: &CoreContext) -> bool {
    title_provider(&active_plugins(context).await).is_some()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn without_a_title_provider_nothing_outside_the_library_shows() {
        assert!(!external_titles_shown(None));
        assert!(!external_titles_shown(Some(&json!([]))));
        // Une extension active sans le contrat `titles` (une extension de musique).
        let music = json!([{ "pluginId": "atlas", "configEnabled": true, "music": { "search": "/s" } }]);
        assert!(!external_titles_shown(Some(&music)));
        // Le contrat déclaré, mais l'extension n'est pas configurée.
        let off = json!([{ "pluginId": "guet", "configEnabled": false, "titles": { "state": "/titles/state" } }]);
        assert!(!external_titles_shown(Some(&off)));
    }

    #[test]
    fn an_active_request_extension_that_declares_titles_lets_them_show() {
        let on = json!([{ "pluginId": "guet", "configEnabled": true, "titles": { "state": "/titles/state" } }]);
        assert!(external_titles_shown(Some(&on)));
    }
}
