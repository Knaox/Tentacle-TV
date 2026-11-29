//! LES RECHERCHES RÉCENTES, gardées sur l'appareil — la règle qui vivait en
//! trois copies (web `components/search/recentSearches.ts`, mobile
//! `useRecentSearches.ts`, TV `storage/recentSearches.ts`), même clé
//! (`tentacle_recent_searches`, elle traverse : ne se renomme jamais).
//!
//! Une requête tapée ne quitte jamais l'appareil : la liste vit dans le
//! stockage de l'app, par l'hôte, jamais chez Jellyfin ni sur le serveur.

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::text::js_trim;

/// La clé de l'appareil (celle d'aujourd'hui).
pub const RECENT_SEARCHES_KEY: &str = "tentacle_recent_searches";
/// Au-delà, la liste devient un historique qu'on parcourt au lieu d'un raccourci.
pub const RECENT_SEARCHES_MAX: usize = 6;
/// Trop court pour désigner quoi que ce soit : on ne mémorise pas.
pub const RECENT_SEARCH_MIN_LENGTH: usize = 2;

/// La forme de COMPARAISON : bords rognés, sans casse (`toLocaleLowerCase`).
fn comparable(text: &str) -> String {
    js_trim(text).to_lowercase()
}

/// La liste gardée ; tout ce qui n'est pas un tableau de textes vaut rien.
pub fn parse_recent(raw: Option<&str>) -> Vec<String> {
    raw.and_then(|text| serde_json::from_str::<Value>(text).ok())
        .and_then(|value| value.as_array().cloned())
        .map(|rows| rows.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// La requête en tête, sans doublon (casse et bords ne comptent que pour la
/// comparaison : on réaffiche ce que l'utilisateur a tapé), bornée. Trop
/// courte : la liste telle quelle (`None`, rien à écrire).
pub fn with_recent(list: &[String], query: &str) -> Option<Vec<String>> {
    let value = js_trim(query);
    if value.encode_utf16().count() < RECENT_SEARCH_MIN_LENGTH {
        return None;
    }
    let key = value.to_lowercase();
    let mut next = vec![value.to_owned()];
    next.extend(list.iter().filter(|row| row.to_lowercase() != key).cloned());
    next.truncate(RECENT_SEARCHES_MAX);
    Some(next)
}

/// La liste sans cette requête.
pub fn without_recent(list: &[String], query: &str) -> Vec<String> {
    let key = comparable(query);
    list.iter().filter(|row| row.to_lowercase() != key).cloned().collect()
}

async fn read(context: &CoreContext) -> Vec<String> {
    let raw = context.services.store.get(RECENT_SEARCHES_KEY).await.ok().flatten();
    parse_recent(raw.as_deref())
}

/// Écrit la liste (vide : la clé s'en va). Un stockage refusé ne coûte pas la
/// recherche : la liste est rendue quand même.
async fn write(context: &CoreContext, list: Vec<String>) -> Vec<String> {
    let store = &context.services.store;
    let _ = if list.is_empty() {
        store.remove(RECENT_SEARCHES_KEY).await
    } else {
        store.set_json(RECENT_SEARCHES_KEY, &list).await
    };
    list
}

pub async fn recent_searches(context: &CoreContext) -> Vec<String> {
    read(context).await
}

pub async fn push_recent_search(context: &CoreContext, query: &str) -> Result<Vec<String>, Refusal> {
    let list = read(context).await;
    Ok(match with_recent(&list, query) {
        Some(next) => write(context, next).await,
        None => list,
    })
}

pub async fn remove_recent_search(context: &CoreContext, query: &str) -> Vec<String> {
    let list = read(context).await;
    write(context, without_recent(&list, query)).await
}

pub async fn clear_recent_searches(context: &CoreContext) -> Vec<String> {
    write(context, Vec::new()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn a_query_goes_first_once_as_typed_and_the_list_is_bounded() {
        let list = strings(&["dune", "Le Bear", "a", "b", "c", "d"]);
        let next = with_recent(&list, "  le bear  ").unwrap();
        assert_eq!(next, strings(&["le bear", "dune", "a", "b", "c", "d"]));
        let next = with_recent(&next, "Alien").unwrap();
        assert_eq!(next.len(), RECENT_SEARCHES_MAX);
        assert_eq!(next[0], "Alien");
        assert_eq!(next.last().map(String::as_str), Some("c"));
        assert_eq!(with_recent(&list, " x "), None, "trop court");
    }

    #[test]
    fn removal_ignores_case_and_edges_and_garbage_reads_as_nothing() {
        let list = strings(&["Dune", "Alien"]);
        assert_eq!(without_recent(&list, " DUNE "), strings(&["Alien"]));
        assert_eq!(parse_recent(Some(r#"["a", 3, "b"]"#)), strings(&["a", "b"]));
        assert!(parse_recent(Some("{}")).is_empty());
        assert!(parse_recent(Some("pas du JSON")).is_empty());
        assert!(parse_recent(None).is_empty());
    }
}
