//! Le NOM des entrées qui mènent à `/pair-device` (H-8) : le menu du compte, le panneau « Plus », les
//! raccourcis de l'administration, le bouton des Réglages.
//!
//! Le moteur décide comment l'entrée se présente, d'après QUI rend la fonction
//! (`accounts/pair_entry.rs` › `pair_entry_with`) : un serveur qui offre la connexion rapide
//! (`account.quickConnect`) ou Jellyfin en direct → « Connexion rapide ». Sinon chaque écran garde
//! SON mot, celui de la référence (« Jumeler la TV », « Jumeler un téléviseur », « Jumeler un
//! appareil »). Jamais une clé renommée : on choisit la clé, la valeur reste celle des locales.
use gpui::App;
use tentacle_client::{PairEntryKind, pair_entry_with};

/// La clé du libellé : celle du moteur quand l'entrée est la connexion rapide, `fallback` sinon (ou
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
        Some(entry) if entry.kind == PairEntryKind::QuickConnect => entry.menu_key,
        _ => fallback,
    }
}
