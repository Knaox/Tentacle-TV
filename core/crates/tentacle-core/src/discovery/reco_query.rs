//! La DEMANDE de la page « Pour vous » au serveur Tentacle, et ce que le
//! client en fait sans réseau — pendants purs de `useRecoPage.ts`
//! (`normalizeProviderFilter`, `recoFilterKey`, `getRecoPageKey`,
//! `recoPageQuery`, `removeRecoItem`) et de `trendingHeadRequest.ts`
//! (`wantsTrendingHead`), à l'identique.

use serde_json::Value;

use crate::capabilities::resolve_server_capabilities;
use crate::extensions::text::{field, is_safe_integer};

/// Préfixe de la clé de cache de la page (celui que le client met sur disque).
pub const RECO_PAGE_KEY: &str = "reco-page";
pub const ALL_PROVIDERS_KEY: &str = "all";
pub const RECO_PAGE_STALE_TIME_MS: u64 = 5 * 60_000;
/// Sondage de REPLI seulement, quand la socket n'est pas ouverte.
pub const RECO_PAGE_FALLBACK_POLL_MS: u64 = 10_000;
/// `?themes=1` : le client sait titrer une rangée par son `why`.
pub const RECO_PAGE_THEMES_PARAM: &str = "themes";
/// `?trendingNow=1` : le client demande « Tendances actuelles » en tête.
pub const RECO_PAGE_TRENDING_PARAM: &str = "trendingNow";

/// Entiers strictement positifs, dédoublonnés, triés croissant. (Au-delà de
/// 2^53 un identifiant n'est plus un entier sûr : il est écarté.)
pub fn normalize_provider_filter(ids: Option<&[f64]>) -> Vec<i64> {
    let mut out: Vec<i64> = ids
        .unwrap_or_default()
        .iter()
        .filter(|id| is_safe_integer(**id) && **id > 0.0)
        .map(|id| *id as i64)
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn joined(ids: &[i64]) -> String {
    ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

/// « all » ou « 283,415 » — la clé locale de la page.
pub fn reco_filter_key(ids: Option<&[f64]>) -> String {
    let normalized = normalize_provider_filter(ids);
    if normalized.is_empty() {
        ALL_PROVIDERS_KEY.to_owned()
    } else {
        joined(&normalized)
    }
}

/// La clé de la page : celle d'avant sans la tête des tendances, un troisième
/// élément avec — les deux pages ne se servent jamais l'une pour l'autre.
pub fn reco_page_key(ids: Option<&[f64]>, trending_now: bool) -> Vec<String> {
    let mut key = vec![RECO_PAGE_KEY.to_owned(), reco_filter_key(ids)];
    if trending_now {
        key.push(RECO_PAGE_TRENDING_PARAM.to_owned());
    }
    key
}

/// La requête d'une page : le filtre de plateformes, les rangées à thème si
/// le client sait les titrer, la tête des tendances si elle est demandée.
pub fn reco_page_query(ids: Option<&[f64]>, trending_now: bool, themed_rows: bool) -> String {
    let mut params: Vec<String> = Vec::new();
    let normalized = normalize_provider_filter(ids);
    if !normalized.is_empty() {
        params.push(format!("providers={}", joined(&normalized)));
    }
    if themed_rows {
        params.push(format!("{RECO_PAGE_THEMES_PARAM}=1"));
    }
    if trending_now {
        params.push(format!("{RECO_PAGE_TRENDING_PARAM}=1"));
    }
    if params.is_empty() {
        String::new()
    } else {
        format!("?{}", params.join("&"))
    }
}

/// La page demande-t-elle « Tendances actuelles » en tête ? Trois conditions :
/// l'application sait la rendre, le serveur déclare `reco.trending`, et la
/// préférence du compte n'est pas coupée.
pub fn wants_trending_head(config: &Value, settings: &Value, app_accepts: bool) -> bool {
    app_accepts
        && resolve_server_capabilities(config).contains(&"reco.trending")
        && field(settings, "trendingNow").and_then(Value::as_bool) != Some(false)
}

/// Retrait d'un titre de TOUTES les rangées ; une rangée vidée disparaît, et
/// le titre « à la une » part s'il est celui-là. Rien à retirer : la page
/// telle quelle.
pub fn remove_reco_item(page: &Value, item_key: &str) -> Value {
    let Some(rows) = field(page, "rows").and_then(Value::as_array) else {
        return page.clone();
    };
    let is_it = |item: &Value| field(item, "key").and_then(Value::as_str) == Some(item_key);
    let mut changed = false;
    let mut kept: Vec<Value> = Vec::new();
    for row in rows {
        let Some(items) = field(row, "items").and_then(Value::as_array) else {
            kept.push(row.clone());
            continue;
        };
        let rest: Vec<Value> = items.iter().filter(|item| !is_it(item)).cloned().collect();
        if rest.len() == items.len() {
            kept.push(row.clone());
            continue;
        }
        changed = true;
        if !rest.is_empty() {
            let mut next = row.clone();
            if let Some(fields) = next.as_object_mut() {
                fields.insert("items".to_owned(), Value::Array(rest));
            }
            kept.push(next);
        }
    }
    let featured_gone = field(page, "featured")
        .and_then(|featured| field(featured, "item"))
        .is_some_and(is_it);
    if !changed && !featured_gone {
        return page.clone();
    }
    let mut next = page.clone();
    if let Some(fields) = next.as_object_mut() {
        fields.insert("rows".to_owned(), Value::Array(kept));
        if featured_gone {
            fields.remove("featured");
        }
    }
    next
}
