//! LE NOM PROPRE d'une extension (D-46, décision du 23/11 — écart voulu à CEF) : là où l'EXTENSION
//! est nommée (Administration › Extensions, sa fiche, ses réglages, ses avis, les listes), son nom
//! à elle (« Guet »), jamais le `name` qu'une extension réécrit avec le nom d'onglet choisi par
//! l'administrateur (« Demander — catalogue (unofficial) »), et jamais le suffixe « — … ». Une
//! ENTRÉE de navigation garde, elle, le libellé de l'administrateur. Aucune extension n'est nommée
//! ici : la règle ne lit que les noms qu'on lui donne (son manifeste, le registre).
//!
//! L'identité d'abord : le nom du REGISTRE (catalogue des extensions, jamais réécrit), en sa forme
//! courte ; sans lui, la forme courte du nom installé ; sans rien, l'identifiant.

use super::search::short_plugin_name;

/// Le nom propre ; `catalog_name` : le nom de l'extension au registre (même identifiant).
pub fn proper_name(plugin_id: &str, installed_name: &str, catalog_name: Option<&str>) -> String {
    let short = |name: &str| {
        let short = short_plugin_name(name);
        let trimmed = short.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    };
    catalog_name
        .and_then(short)
        .or_else(|| short(installed_name))
        .unwrap_or_else(|| plugin_id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_names_the_extension_never_the_tab_label_nor_the_suffix() {
        let rewritten = "Demander — catalogue (unofficial)";
        let registry = "Guet — catalogue (unofficial)";
        assert_eq!(proper_name("guet", rewritten, Some(registry)), "Guet");
        // Sans registre : la forme courte du nom installé (le suffixe tombe toujours).
        assert_eq!(proper_name("guet", "Guet — catalogue (unofficial)", None), "Guet");
        assert_eq!(proper_name("guet", rewritten, None), "Demander");
        assert_eq!(proper_name("atlas", "Atlas", Some("")), "Atlas");
        assert_eq!(proper_name("x", "  ", None), "x");
    }
}
