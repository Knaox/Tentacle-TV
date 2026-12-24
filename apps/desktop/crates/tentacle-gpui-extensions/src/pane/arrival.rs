//! Les clés d'ARRIVÉE d'un lien profond (`/discover?media=movie:603`) : l'adresse les donne à la
//! vue, la vue répond par son `open` sans les renvoyer dans son état. Une fois la feuille ouverte,
//! elles sont CONSOMMÉES et l'adresse les perd (`Pane::forget_arrival_keys`).
use std::collections::BTreeMap;

use gpui::Context;
use tentacle_gpui_kit::route;

use super::Pane;
use crate::cache;

/// Une clé consommée : posée par l'adresse (même valeur) et absente de l'état que la vue déclare.
pub fn consumed(asked: &BTreeMap<String, String>, declared: &BTreeMap<String, String>, key: &str, value: &str) -> bool {
    asked.get(key).map(String::as_str) == Some(value) && !declared.contains_key(key)
}

impl Pane {
    /// Les clés d'ARRIVÉE (`arrival`) consommées par le `open` du document : l'adresse les perd, sans
    /// entrée d'historique de plus (le `replaceState` de la référence) — un second lien vers le même
    /// titre rouvre sa feuille (une adresse identique ne navigue pas), Retour ne la rejoue pas. La
    /// page sans ces clés est gardée d'avance : elle renaît dans l'image.
    pub(super) fn forget_arrival_keys(&self, cx: &mut Context<Self>) {
        let Some(doc) = self.doc.clone() else { return };
        let consumed = |key: &str, value: &str| consumed(&self.address.state, &doc.state, key, value);
        let mut current = route::current(cx);
        let before = current.query.len();
        current.query.retain(|(key, value)| !consumed(key, value));
        if current.query.len() == before {
            return;
        }
        let mut kept = self.address.clone();
        kept.state.retain(|key, value| !consumed(key, value));
        cache::write(cx, &kept, &doc);
        cx.defer(move |cx| route::replace_without_exit(current, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::consumed;
    use std::collections::BTreeMap;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    #[test]
    fn une_cle_d_arrivee_est_consommee_une_cle_d_etat_reste() {
        let asked = map(&[("media", "movie:603"), ("tab", "catalog")]);
        let declared = map(&[("tab", "catalog")]);
        assert!(consumed(&asked, &declared, "media", "movie:603"));
        assert!(!consumed(&asked, &declared, "tab", "catalog"));
        // Une clé de l'adresse que la vue n'a pas reçue (une autre valeur, une autre clé) n'est pas à elle.
        assert!(!consumed(&asked, &declared, "media", "movie:550"));
        assert!(!consumed(&asked, &declared, "q", "dune"));
    }
}
