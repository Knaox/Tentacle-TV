//! La touche de COMMANDE selon le clavier — `lib/shortcutLabel.ts` de la référence : ⌘ sur un Mac,
//! Ctrl ailleurs (Windows, Linux). Un raccourci se lie par une frappe choisie par plateforme (`SEARCH_BINDING`) : jamais `cmd-…` hors macOS,
//! qui y désigne la touche Windows (Win+K ouvre « Caster » dans Windows). Le `secondary-…` de GPUI
//! n'existe pas dans la version prise ici (`InvalidKeystrokeError` au démarrage, vécu le 18/11).

/// La frappe du raccourci de la recherche pour `KeyBinding` (qui veut une chaîne `'static`) :
/// `cmd-k` sur un Mac, `ctrl-k` ailleurs.
pub const SEARCH_BINDING: &str = if cfg!(target_os = "macos") { "cmd-k" } else { "ctrl-k" };

/// Le nom de la touche de commande dans un indice (`mod` de `OmniboxFooter`).
pub fn command_key() -> &'static str {
    if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" }
}

/// Le libellé du raccourci de la recherche (`searchShortcutLabel`).
pub fn search_shortcut() -> &'static str {
    if cfg!(target_os = "macos") { "⌘K" } else { "Ctrl+K" }
}
