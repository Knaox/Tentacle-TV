//! Ce que l'extension de musique donne à PARCOURIR — `pluginMusic/useMusicSearch.ts`, `musicSearchMerge.ts`,
//! `useMusicSuggest.ts` (api-client) : les pages progressives de sa recherche et leur fusion (la BIBLIOTHÈQUE
//! GAGNE), ses suggestions pendant la frappe. Ses ambiances : `moods.rs`.
//!
//! Rien n'est cru sans sa forme ; une réponse illisible vaut « rien », jamais une erreur pour l'écran. Le cœur ne
//! sait rien de l'extension : il lit SES routes dans son manifeste (`MusicProvider::route`).

use std::collections::HashSet;

use serde_json::{Map, Value, json};

use super::manifest::MusicProvider;
use super::requests::call;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::js;
use crate::octave::keys::normalize_mbid;
use crate::text::js_trim;

/// En deçà, ni recherche ni suggestion (`MIN_QUERY`).
pub const MIN_QUERY: usize = 2;

fn keyed(value: &Value) -> bool {
    value.is_object() && value["key"].is_string()
}

fn keyed_list(value: &Value) -> Vec<Value> {
    value
        .as_array()
        .map(|list| list.iter().filter(|item| keyed(item)).cloned().collect())
        .unwrap_or_default()
}

/// Un meilleur résultat n'est cru que s'il a sa forme (`readMusicTop`) ; `null` sinon.
pub fn read_top(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let mut top = Map::new();
    let kind = raw["kind"].as_str().unwrap_or_default();
    let subject = match kind {
        "track" | "album" | "artist" | "playlist" if keyed(&raw[kind]) => raw[kind].clone(),
        _ => return Value::Null,
    };
    top.insert("kind".to_owned(), json!(kind));
    top.insert(kind.to_owned(), subject);
    // Les premiers titres d'un album ou d'un artiste (trois au plus), s'ils sont dits.
    if matches!(kind, "album" | "artist") && raw["tracks"].is_array() {
        let tracks: Vec<Value> = keyed_list(&raw["tracks"]).into_iter().take(3).collect();
        top.insert("tracks".to_owned(), Value::Array(tracks));
    }
    Value::Object(top)
}

/// Une réponse d'extension n'est crue que si elle a la forme d'une page (`readMusicSearchPage`).
pub fn read_search_page(raw: &Value, query: &str) -> Option<Value> {
    let page = raw.as_object()?;
    let list = |name: &str| -> Option<Vec<Value>> {
        let items = page.get(name)?.as_array()?;
        Some(items.iter().filter(|item| item["key"].is_string()).cloned().collect())
    };
    let (tracks, albums, artists) = (list("tracks")?, list("albums")?, list("artists")?);
    let cursor = page
        .get("cursor")
        .and_then(Value::as_str)
        .filter(|cursor| !cursor.is_empty());
    let mut out = Map::new();
    out.insert("query".to_owned(), json!(query));
    out.insert(
        "complete".to_owned(),
        json!(page.get("complete") == Some(&Value::Bool(true))),
    );
    out.insert("cursor".to_owned(), json!(cursor));
    for flag in ["replace", "provisional"] {
        if page.get(flag) == Some(&Value::Bool(true)) {
            out.insert(flag.to_owned(), json!(true));
        }
    }
    out.insert("tracks".to_owned(), Value::Array(tracks));
    out.insert("albums".to_owned(), Value::Array(albums));
    out.insert("artists".to_owned(), Value::Array(artists));
    // Additifs : `top` absent (rien à dire) n'est pas `top: null` (aucun meilleur résultat).
    if let Some(top) = page.get("top") {
        out.insert("top".to_owned(), read_top(top));
    }
    if let Some(playlists) = page.get("playlists").filter(|playlists| playlists.is_array()) {
        out.insert("playlists".to_owned(), Value::Array(keyed_list(playlists)));
    }
    Some(Value::Object(out))
}

/// La page vide et finie : ce que vaut une réponse sans forme.
fn empty_page(query: &str) -> Value {
    json!({ "query": query, "complete": true, "cursor": null, "tracks": [], "albums": [], "artists": [] })
}

fn mbids(list: &[String]) -> HashSet<&str> {
    list.iter().map(String::as_str).collect()
}

/// Chaque élément une fois, par sa clé, dans l'ordre d'arrivée.
fn unique<'a>(items: impl Iterator<Item = &'a Value>) -> Vec<Value> {
    let mut seen: HashSet<&'a str> = HashSet::new();
    let mut out = Vec::new();
    for item in items {
        if let Some(key) = item["key"].as_str()
            && seen.insert(key)
        {
            out.push(item.clone());
        }
    }
    out
}

/// Tous les éléments d'une liste (« tracks », « albums »…) au fil des pages.
fn listed<'a>(pages: &'a [Value], name: &'static str) -> impl Iterator<Item = &'a Value> {
    pages
        .iter()
        .flat_map(move |page| page[name].as_array().into_iter().flatten())
}

/// Les pages d'une recherche mises bout à bout (`mergeExternalMusicPages`) : chaque élément une fois, un titre
/// (un album) que la bibliothèque a déjà — même MBID d'enregistrement (de parution) — est retiré ; une page
/// `replace` porte la liste ENTIÈRE et remplace ce qui précède.
pub fn merge_pages(pages: &[Value], library_recordings: &[String], library_releases: &[String]) -> Value {
    let (recordings, releases) = (mbids(library_recordings), mbids(library_releases));
    let in_library = |mbid: &Value, set: &HashSet<&str>| {
        normalize_mbid(mbid).is_some_and(|normalized| set.contains(normalized.as_str()))
    };
    let base = pages.iter().rposition(|page| page["replace"] == true).unwrap_or(0);
    let kept = pages.get(base..).unwrap_or_default();
    let tracks: Vec<Value> = unique(listed(kept, "tracks"))
        .into_iter()
        .filter(|track| !in_library(&track["mbids"]["recording"], &recordings))
        .collect();
    let albums: Vec<Value> = unique(listed(kept, "albums"))
        .into_iter()
        .filter(|album| !in_library(&album["mbids"]["release"], &releases))
        .collect();
    let top = kept
        .iter()
        .rev()
        .find_map(|page| page.get("top"))
        .cloned()
        .unwrap_or(Value::Null);
    let last = pages.last();
    json!({
        "top": top,
        "tracks": tracks,
        "albums": albums,
        "artists": unique(listed(kept, "artists")),
        "playlists": unique(listed(kept, "playlists")),
        "complete": last.is_some_and(|last| last["complete"] == true || last.get("cursor") == Some(&Value::Null)),
        "provisional": last.is_some_and(|last| last["provisional"] == true),
    })
}

/// La liste seule demandée, si l'extension la déclare (`searchKinds`) ; sinon le paramètre ne part pas.
fn declared_kind<'a>(provider: &MusicProvider, kind: Option<&'a str>) -> Option<&'a str> {
    let kinds = provider.music.get("searchKinds")?.as_array()?;
    kind.filter(|kind| kinds.iter().any(|declared| declared.as_str() == Some(*kind)))
}

/// UNE page de la recherche hors bibliothèque (`revise=1` : contrat v2). `None` : rien à demander (frappe trop
/// courte, liste seule que l'extension ne sait pas rendre) ; un échec remonte (plus rien ne viendra).
pub async fn search_page(
    context: &CoreContext,
    provider: &MusicProvider,
    query: &str,
    limit: u32,
    cursor: Option<&str>,
    kind: Option<&str>,
) -> Result<Option<Value>, crate::session::TentacleError> {
    let q = js_trim(query);
    let declared = declared_kind(provider, kind);
    let Some(path) = provider
        .route("search")
        .filter(|_| js::utf16_len(q) >= MIN_QUERY && (kind.is_none() || declared.is_some()))
    else {
        return Ok(None);
    };
    let limit = limit.to_string();
    let mut params = vec![("q", q), ("limit", limit.as_str())];
    params.extend(
        cursor
            .filter(|cursor| !cursor.is_empty())
            .map(|cursor| ("cursor", cursor)),
    );
    params.push(("revise", "1"));
    params.extend(declared.map(|kind| ("kind", kind)));
    let raw = call(context, HttpMethod::Get, &path, &params, None).await?;
    Ok(Some(read_search_page(&raw, q).unwrap_or_else(|| empty_page(q))))
}

/// Les suggestions de l'extension, crues une à une (`readMusicSuggestions`) : vingt au plus.
pub fn read_suggestions(raw: &Value) -> Vec<Value> {
    let Some(list) = raw["suggestions"].as_array() else {
        return Vec::new();
    };
    let cut = |text: &str| js::utf16_prefix(text, 200).to_owned();
    list.iter()
        .filter_map(|item| {
            let (title, text) = (item["title"].as_str()?, item["text"].as_str()?);
            let kind = item["kind"]
                .as_str()
                .filter(|kind| matches!(*kind, "track" | "artist" | "album"))?;
            let mut out = Map::new();
            out.insert("kind".to_owned(), json!(kind));
            out.insert("title".to_owned(), json!(cut(title)));
            out.insert("subtitle".to_owned(), json!(item["subtitle"].as_str().map(cut)));
            out.insert("text".to_owned(), json!(cut(text)));
            // La lisibilité d'un TITRE, telle quelle : la règle de lisibilité la lit.
            if kind == "track" && item["playable"].is_string() {
                out.insert("playable".to_owned(), item["playable"].clone());
                if item["playableReason"].is_string() {
                    out.insert("playableReason".to_owned(), item["playableReason"].clone());
                }
            }
            Some(Value::Object(out))
        })
        .take(20)
        .collect()
}

/// Les suggestions pendant la frappe (`music.suggest`) ; aucune sans la route, ni sous deux caractères, ni en échec.
pub async fn suggestions(context: &CoreContext, provider: &MusicProvider, query: &str, limit: u32) -> Value {
    let q = js_trim(query);
    let Some(path) = provider.route("suggest").filter(|_| js::utf16_len(q) >= MIN_QUERY) else {
        return json!([]);
    };
    let limit = limit.to_string();
    match call(
        context,
        HttpMethod::Get,
        &path,
        &[("q", q), ("limit", limit.as_str())],
        None,
    )
    .await
    {
        Ok(raw) => Value::Array(read_suggestions(&raw)),
        Err(_) => json!([]),
    }
}

#[cfg(test)]
#[path = "browse_tests.rs"]
mod tests;
