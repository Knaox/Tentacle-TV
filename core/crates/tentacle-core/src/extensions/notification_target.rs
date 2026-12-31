//! OÙ MÈNE une notification qui désigne un titre ou une page d'extension — portage de
//! `resolveNotificationDestination` (`notificationDestination.ts`, plateforme `web`, que le bureau
//! sert) et de la branche `request_status` de `resolveNotificationRoute`. La CIBLE posée par
//! l'émetteur passe d'abord ; une cible que ce client ne sait pas ouvrir (extension coupée, page
//! retirée, titre absent) retombe sur son repli, puis sur la route tirée du type.
//!
//! Le cœur n'y connaît aucune extension : il ouvre la page qu'elle désigne (une page que la
//! navigation de ce client montre), avec les paramètres qu'elle a posés.

use serde_json::Value;

use crate::community::notification_route::web_route;
use crate::context::CoreContext;
use crate::extensions::pages::registry::{ViewPage, read_plugin};
use crate::extensions::pages::title::resolve_title;
use crate::extensions::remote::active::active_plugins;
use crate::extensions::text::js_truthy;
use crate::text::encode_uri_component;

/// La fiche d'un titre — même chemin sur le web, le bureau et le mobile.
pub(super) fn item_route(item_id: &str) -> String {
    format!("/media/{}", encode_uri_component(item_id))
}

/// Le bureau sert le build web : une page s'y ouvre si elle se publie pour « web » ou « desktop »
/// (sans plateforme : partout).
fn published_here(page: &ViewPage) -> bool {
    page.platforms.is_empty()
        || page
            .platforms
            .iter()
            .any(|platform| platform == "web" || platform == "desktop")
}

/// `?a=b&c=d` des paramètres de la cible, dans leur ordre ; rien sans paramètre.
pub(super) fn query_of(params: Option<&Value>) -> String {
    let Some(Value::Object(params)) = params else {
        return String::new();
    };
    let pairs: Vec<String> = params
        .iter()
        .filter_map(|(key, value)| {
            let value = value.as_str()?;
            Some(format!("{}={}", form_encode(key), form_encode(value)))
        })
        .collect();
    if pairs.is_empty() {
        String::new()
    } else {
        format!("?{}", pairs.join("&"))
    }
}

/// `URLSearchParams` : l'espace devient `+` ; `!'()~`, que `encodeURIComponent` laisse, sont codés.
pub(super) fn form_encode(text: &str) -> String {
    encode_uri_component(text)
        .replace("%20", "+")
        .replace('!', "%21")
        .replace('\'', "%27")
        .replace('(', "%28")
        .replace(')', "%29")
        .replace('~', "%7E")
}

/// La page d'extension, si l'extension est active ici et que sa navigation montre ce chemin.
fn extension_route(target: &Value, pages: &[ViewPage]) -> Option<String> {
    let plugin = target.get("pluginId").and_then(Value::as_str)?;
    let path = target.get("path").and_then(Value::as_str)?;
    pages
        .iter()
        .any(|page| page.plugin_id == plugin && page.nav == path)
        .then(|| format!("{path}{}", query_of(target.get("params"))))
}

fn leaf_route(target: &Value, pages: &[ViewPage]) -> Option<String> {
    match target.get("kind").and_then(Value::as_str) {
        Some("item") => target.get("itemId").and_then(Value::as_str).map(item_route),
        Some("extension") => extension_route(target, pages),
        _ => None,
    }
}

/// `request_status` sans cible : la page des demandes de la première extension qui en publie
/// une (elle se reconnaît à son chemin), sinon sa première page.
fn requests_page(pages: &[ViewPage]) -> Option<String> {
    let first = pages.first()?;
    let of_first: Vec<&ViewPage> = pages.iter().filter(|page| page.plugin_id == first.plugin_id).collect();
    let page = of_first
        .iter()
        .find(|page| page.nav.ends_with("/requests"))
        .unwrap_or(&of_first[0]);
    Some(page.nav.clone())
}

/// La règle, PURE : `pages` — les pages d'extension ouvrables ici ; `title_item` — le titre d'une
/// cible `title` trouvé dans la bibliothèque (`None` : absent, ou pas cherché).
pub fn destination(
    kind: &str,
    ref_id: Option<&str>,
    target: &Value,
    pages: &[ViewPage],
    title_item: Option<&str>,
) -> Option<String> {
    let from_target = match target.get("kind").and_then(Value::as_str) {
        Some("title") => title_item
            .map(item_route)
            .or_else(|| target.get("fallback").and_then(|fallback| leaf_route(fallback, pages))),
        Some(_) => leaf_route(target, pages),
        None => None,
    };
    from_target
        .or_else(|| web_route(kind, ref_id, &Value::Null))
        .or_else(|| (kind == "request_status").then(|| requests_page(pages)).flatten())
}

/// Les pages d'extension que la navigation de ce client montre (extensions allumées, pages non
/// administratives, publiées pour le web ou le bureau), dans l'ordre de `/api/plugins/active`.
pub fn open_pages(plugins: &[Value], lang: &str) -> Vec<ViewPage> {
    plugins
        .iter()
        .filter(|raw| js_truthy(raw.get("configEnabled")))
        .filter_map(|raw| read_plugin(raw, lang))
        .flat_map(|plugin| plugin.pages)
        .filter(|page| !page.admin && published_here(page))
        .collect()
}

/// Où mène cette notification, au clic ; `None` : nulle part (rien à ouvrir).
pub async fn notification_destination(
    context: &CoreContext,
    kind: &str,
    ref_id: Option<&str>,
    target: &Value,
    lang: &str,
) -> Option<String> {
    let pages = open_pages(&active_plugins(context).await, lang);
    let mut title_item = None;
    if target.get("kind").and_then(Value::as_str) == Some("title")
        && let (Some(media), Some(tmdb)) = (
            target.get("mediaType").and_then(Value::as_str),
            target.get("tmdbId").and_then(Value::as_i64),
        )
    {
        // Une recherche qui échoue (réseau) ne bloque jamais : on passe au repli.
        title_item = resolve_title(context, &format!("{media}:{tmdb}"))
            .await
            .ok()
            .and_then(|found| found.item_id);
    }
    destination(kind, ref_id, target, &pages, title_item.as_deref())
}
