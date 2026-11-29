//! Chercher et ranger le catalogue (`pluginCatalog.ts`) : l'ordre par défaut (officiel d'abord, puis
//! par nom), la pertinence d'une recherche — le nom d'abord, puis l'identifiant, les mots-clés, la
//! catégorie, l'auteur, la description (le score de recherche du MOTEUR : accents, casse et
//! ponctuation ignorés) —, les catégories présentes, les plus fournies d'abord.
use serde_json::Value;
use tentacle_client::search_text::search_score;

use super::{flag, text};

/// Un score retranché d'une pénalité de champ, sans qu'une vraie correspondance tombe à zéro.
fn weighted(score: i64, penalty: i64) -> i64 {
    if score > 0 { (score - penalty).max(1) } else { 0 }
}

/// Pertinence d'une entrée pour une recherche (1 sans recherche, 0 : elle ne répond pas).
pub fn rank(entry: &Value, query: &str) -> i64 {
    let query = query.trim();
    if query.is_empty() {
        return 1;
    }
    let tags = entry.get("tags").and_then(Value::as_array);
    let tag_best = tags
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|tag| weighted(search_score(tag, query), 150))
        .max()
        .unwrap_or(0);
    [
        search_score(text(entry, "name"), query),
        weighted(search_score(text(entry, "pluginId"), query), 50),
        tag_best,
        weighted(search_score(text(entry, "category"), query), 150),
        weighted(search_score(text(entry, "author"), query), 200),
        weighted(search_score(text(entry, "description"), query), 300),
    ]
    .into_iter()
    .max()
    .unwrap_or(0)
}

/// Les entrées montrées, par leur place dans `entries` : l'ordre par défaut, la catégorie choisie,
/// puis la recherche (les plus pertinentes d'abord, l'ordre par défaut à égalité).
pub fn shown(entries: &[Value], category: Option<&str>, query: &str) -> Vec<usize> {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = (&entries[a], &entries[b]);
        flag(b, "official")
            .cmp(&flag(a, "official"))
            .then_with(|| text(a, "name").to_lowercase().cmp(&text(b, "name").to_lowercase()))
    });
    let mut ranked: Vec<(usize, usize, i64)> = order
        .into_iter()
        .filter(|&index| category.is_none_or(|category| text(&entries[index], "category") == category))
        .enumerate()
        .map(|(place, index)| (place, index, rank(&entries[index], query)))
        .filter(|&(_, _, rank)| rank > 0)
        .collect();
    ranked.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    ranked.into_iter().map(|(_, index, _)| index).collect()
}

/// Les catégories présentes, les plus fournies d'abord, puis par nom.
pub fn categories(entries: &[Value]) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for entry in entries {
        let id = text(entry, "category").trim();
        if id.is_empty() {
            continue;
        }
        match counts.iter_mut().find(|(known, _)| known == id) {
            Some((_, count)) => *count += 1,
            None => counts.push((id.to_owned(), 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts
}

/// Le libellé d'une catégorie : traduit s'il est connu, sinon l'identifiant rendu lisible.
pub fn category_label(id: &str) -> String {
    let key = format!("adminPlugins:categories.{id}");
    match tentacle_gpui_kit::i18n::lookup(tentacle_gpui_kit::i18n::current_lang(), &key) {
        Some(said) => said.to_owned(),
        None => humanize(id),
    }
}

/// Le dépôt d'un plugin : « propriétaire/dépôt » (GitHub, la convention du registre) ou une adresse
/// http(s) complète ; `(adresse, libellé)`.
pub fn repo_link(repo: &str) -> Option<(String, String)> {
    let value = repo.trim();
    let part_ok = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
    };
    if let Some((owner, name)) = value.split_once('/')
        && part_ok(owner)
        && part_ok(name)
    {
        return Some((format!("https://github.com/{value}"), value.to_owned()));
    }
    super::add_source::http_host(value)?;
    let rest = value.split_once("://").map_or(value, |(_, rest)| rest);
    let label = rest.split(['?', '#']).next().unwrap_or(rest).trim_end_matches('/');
    Some((value.to_owned(), label.to_owned()))
}

/// Où « Configurer » mène (`configRoute`) : la page d'administration que l'extension déclare
/// (`navItems`, `admin`, pour le web), sinon sa page par convention si elle porte une interface ;
/// rien pour une extension éteinte.
pub fn config_route(plugin: &Value) -> Option<String> {
    if !flag(plugin, "enabled") {
        return None;
    }
    let declared = plugin.get("navItems").and_then(Value::as_array).and_then(|items| {
        items.iter().find(|item| {
            flag(item, "admin")
                && item
                    .get("platforms")
                    .and_then(Value::as_array)
                    .is_some_and(|platforms| platforms.iter().any(|p| p.as_str() == Some("web")))
        })
    });
    match declared
        .map(|item| text(item, "path"))
        .filter(|path| path.starts_with('/'))
    {
        Some(path) => Some(path.to_owned()),
        None => flag(plugin, "hasBundle").then(|| format!("/admin/plugins/{}", text(plugin, "pluginId"))),
    }
}

/// « media-management » → « Media management » : une catégorie qu'aucune traduction ne connaît.
pub fn humanize(slug: &str) -> String {
    let words = slug.replace(['-', '_'], " ");
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => slug.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn catalog() -> Vec<Value> {
        vec![
            json!({ "pluginId": "b", "name": "Zèbre", "category": "media", "description": "Sous-titres" }),
            json!({ "pluginId": "a", "name": "Arbre", "category": "media", "tags": ["requests"] }),
            json!({ "pluginId": "c", "name": "Mur", "official": true, "category": "tools", "author": "Tentacle" }),
        ]
    }

    #[test]
    fn the_default_order_puts_official_first_then_by_name() {
        assert_eq!(shown(&catalog(), None, ""), vec![2, 1, 0]);
        assert_eq!(shown(&catalog(), Some("media"), " "), vec![1, 0]);
    }

    #[test]
    fn a_search_ranks_the_name_before_the_description_and_ignores_accents() {
        assert_eq!(shown(&catalog(), None, "zebre"), vec![0]);
        assert_eq!(shown(&catalog(), None, "requests"), vec![1]);
        assert_eq!(shown(&catalog(), None, "sous titres"), vec![0]);
        assert!(shown(&catalog(), None, "introuvable").is_empty());
        assert!(rank(&catalog()[0], "zebre") > rank(&catalog()[0], "sous"));
    }

    #[test]
    fn categories_are_counted_and_unknown_ones_read_well() {
        assert_eq!(
            categories(&catalog()),
            vec![("media".to_owned(), 2), ("tools".to_owned(), 1)]
        );
        assert_eq!(humanize("media-management"), "Media management");
        assert_eq!(humanize("x_y"), "X y");
        assert_eq!(
            repo_link("owner/repo"),
            Some(("https://github.com/owner/repo".to_owned(), "owner/repo".to_owned()))
        );
        assert_eq!(
            repo_link("https://git.test/a/b/?x=1").map(|(_, label)| label),
            Some("git.test/a/b".to_owned())
        );
        assert_eq!(repo_link("javascript:alert(1)"), None);
    }

    #[test]
    fn configure_leads_to_the_declared_admin_page_or_the_convention() {
        let declared = json!({ "pluginId": "x", "enabled": true, "hasBundle": true,
            "navItems": [{ "path": "/x", "admin": false }, { "path": "/admin/x", "admin": true, "platforms": ["web"] }] });
        assert_eq!(config_route(&declared).as_deref(), Some("/admin/x"));
        let bundle = json!({ "pluginId": "x", "enabled": true, "hasBundle": true });
        assert_eq!(config_route(&bundle).as_deref(), Some("/admin/plugins/x"));
        assert_eq!(config_route(&json!({ "pluginId": "x", "enabled": true })), None);
        assert_eq!(
            config_route(&json!({ "pluginId": "x", "enabled": false, "hasBundle": true })),
            None
        );
    }
}
