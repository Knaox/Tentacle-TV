//! Le NOM des entrées qui mènent à `/pair-device` (H-8) : le menu du compte, le panneau « Plus », les
//! raccourcis de l'administration, le bouton des Réglages.
//!
//! Le moteur décide comment l'entrée se présente, d'après QUI rend la fonction
//! (`accounts/pair_entry.rs` › `pair_entry_with`) : un serveur qui offre la connexion rapide
//! (`account.quickConnect`) ou Jellyfin en direct → « Connexion rapide », le même nom partout dans le
//! bureau (Damien, 24/12). Sinon, un serveur d'avant, qui ne sait connecter qu'une TV : `fallback`.
//! Jamais une clé renommée : on choisit la clé, la valeur reste celle des locales.
use gpui::App;
use tentacle_client::{PairEntryKind, pair_entry_with};

/// La clé du libellé : « Connexion rapide » quand le moteur dit que c'en est une, `fallback` sinon (ou
/// tant que le serveur n'a pas dit ce qu'il sait faire).
pub fn pair_entry_key(fallback: &'static str, cx: &App) -> &'static str {
    let Some(features) = crate::session::features(cx) else {
        return fallback;
    };
    let provider_of = |key: &str| {
        features
            .features
            .iter()
            .find(|feature| feature.key == key && feature.available)
            .and_then(|feature| feature.provider)
    };
    let entry = pair_entry_with(provider_of("account.pairTv"), provider_of("account.quickConnect"));
    match entry {
        Some(entry) if entry.kind == PairEntryKind::QuickConnect => "quickConnect:title",
        _ => fallback,
    }
}
