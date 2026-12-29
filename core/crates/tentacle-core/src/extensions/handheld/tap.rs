//! CE QU'OUVRE UNE NOTIFICATION sur un téléphone ou une tablette, d'où qu'on la touche : la cloche, une push app ouverte ou
//! derrière, ou celle qui a LANCÉ l'app. Une seule règle, celle de `openNotification.ts` et de `notificationDestination.ts`
//! (plateforme `mobile`) ; le web et le bureau gardent la leur (`extensions::notification_target`).
//!
//! 1. une notification du hors ligne ouvre le titre prêt, ou « Sur cet appareil » ;
//! 2. « X vous invite » ouvre l'affiche de CETTE invitation ;
//! 3. sa cible, puis le repli de sa cible, puis la route de son type ;
//! 4. rien : depuis la cloche, elle se marque lue et c'est tout ; depuis une push, l'accueil (l'app vient de s'ouvrir). Une
//!    « push » sans type n'est pas de nous (Android présente ainsi un texte partagé) : l'app reste où elle est.
//!
//! Un geste ne reste jamais figé : au-delà de `PATIENCE_MS`, on part avec ce qu'on sait. Un serveur muet n'a pas dit que la page
//! désignée n'existait pas : elle s'ouvre, c'est elle qui attendra.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::list::{self, ExtensionPage};
use super::target::parse_target;
use crate::community::notification_route::handheld_route;
use crate::context::CoreContext;
use crate::extensions::notification_target::{form_encode, item_route, query_of};
use crate::extensions::pages::title::resolve_title;
use crate::family::client::family_poster_request_of;

const PATIENCE_MS: u64 = 3_000;
/// Un titre retrouvé reste connu : un second appui ne refait pas la recherche.
const TITLE_KEEP_MS: i64 = 5 * 60_000;
/// Le pas auquel on regarde si la séance est ouverte.
const STEP_MS: u64 = 50;
const HOME: &str = "/(tabs)";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "NotificationTapFrom")]
pub enum TapFrom {
    Center,
    Push,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "NotificationTapAsk")]
pub struct TapAsk {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub ref_id: Option<String>,
    #[serde(default)]
    #[ts(type = "unknown")]
    pub target: Value,
    /// « Prêt à regarder hors ligne » d'un seul titre : lequel (une charge lue, jamais crue).
    #[serde(default)]
    #[ts(type = "unknown")]
    pub item_id: Value,
    pub from: TapFrom,
    pub lang: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum NotificationTap {
    Route { route: String },
    FamilyPoster { invitation_id: String },
    Nowhere,
}

/// Ce qu'on sait des pages d'extension au moment du geste.
pub enum Pages<'a> {
    Known(&'a [ExtensionPage]),
    /// Le serveur n'a rien dit : la page que la cible désigne s'ouvre dans le doute.
    Unknown,
}

fn on_device(kind: &str, item_id: &Value) -> Option<String> {
    let one = item_id.as_str().filter(|id| !id.is_empty());
    match (kind, one) {
        ("offline_ready", Some(id)) => Some(format!("/on-device/item/{}", crate::text::encode_uri_component(id))),
        ("offline_ready" | "offline_disk_full", _) => Some("/on-device".to_owned()),
        _ => None,
    }
}

/// Faut-il savoir quelles extensions sont là ?
fn needs_pages(kind: &str, target: &Value) -> bool {
    let is_extension = |target: Option<&Value>| {
        target.and_then(|target| target.get("kind")).and_then(Value::as_str) == Some("extension")
    };
    is_extension(Some(target)) || is_extension(target.get("fallback")) || kind == "request_status"
}

/// L'écran d'une page d'extension, qui lui passe sa question.
fn extension_route(target: &Value, pages: &Pages<'_>) -> Option<String> {
    let plugin = target.get("pluginId").and_then(Value::as_str)?;
    let path = target.get("path").and_then(Value::as_str)?;
    if let Pages::Known(pages) = pages
        && !pages.iter().any(|page| page.plugin_id == plugin && page.path == path)
    {
        return None;
    }
    let mut route = format!(
        "/plugin/{}?path={}",
        crate::text::encode_uri_component(plugin),
        form_encode(path)
    );
    let query = query_of(target.get("params"));
    if !query.is_empty() {
        route.push_str("&query=");
        route.push_str(&form_encode(&query));
    }
    Some(route)
}

fn leaf_route(target: &Value, pages: &Pages<'_>) -> Option<String> {
    match target.get("kind").and_then(Value::as_str) {
        Some("item") => target.get("itemId").and_then(Value::as_str).map(item_route),
        Some("extension") => extension_route(target, pages),
        _ => None,
    }
}

/// `request_status` sans cible : la page des demandes de la première extension qui publie ici, sinon sa première page.
fn requests_route(pages: &Pages<'_>) -> Option<String> {
    let Pages::Known(pages) = pages else { return None };
    let first = pages.first()?;
    let mut mine = pages.iter().filter(|page| page.plugin_id == first.plugin_id);
    let page = mine.find(|page| page.path.ends_with("/requests")).unwrap_or(first);
    Some(format!(
        "/extensions?section={}",
        crate::text::encode_uri_component(&page.id)
    ))
}

/// La règle, PURE. `title_item` : le titre d'une cible `title`, trouvé dans la bibliothèque.
pub fn route_of(
    kind: &str,
    ref_id: Option<&str>,
    target: &Value,
    pages: &Pages<'_>,
    title_item: Option<&str>,
) -> Option<String> {
    let from_target = if target.get("kind").and_then(Value::as_str) == Some("title") {
        title_item
            .map(item_route)
            .or_else(|| leaf_route(target.get("fallback")?, pages))
    } else {
        leaf_route(target, pages)
    };
    from_target
        .or_else(|| handheld_route(kind, ref_id))
        .or_else(|| (kind == "request_status").then(|| requests_route(pages)).flatten())
}

/// Mène-t-elle quelque part ? Sans rien chercher : un titre à retrouver mène toujours quelque part.
pub fn leads(kind: &str, ref_id: Option<&str>, target: &Value, pages: &Pages<'_>) -> bool {
    let target = parse_target(target);
    target.get("kind").and_then(Value::as_str) == Some("title")
        || route_of(kind, ref_id, &target, pages, None).is_some()
        // Dans le doute, on ne ferme pas la porte : c'est l'ouverture qui saura.
        || (matches!(pages, Pages::Unknown) && needs_pages(kind, &target))
}

/// Les pages d'extension pour une liste de notifications ; aucune n'en dépend : rien ne se demande.
pub(crate) async fn pages_for(
    context: &CoreContext,
    mut notifications: impl Iterator<Item = (String, Value)>,
    lang: &str,
) -> Option<Vec<ExtensionPage>> {
    if !notifications.any(|(kind, target)| needs_pages(&kind, &parse_target(&target))) {
        return Some(Vec::new());
    }
    match context.timers.timeout(PATIENCE_MS, list::current(context, lang)).await {
        Ok(Ok(list)) => Some(list.pages),
        _ => None,
    }
}

#[derive(Default)]
struct Found {
    /// « serveur|compte|movie:603 » → trouvé à, l'identifiant.
    titles: BTreeMap<String, (i64, Option<String>)>,
}

async fn library_item(context: &CoreContext, target: &Value) -> Option<String> {
    let media = target.get("mediaType").and_then(Value::as_str)?;
    let title = format!("{media}:{}", target.get("tmdbId").and_then(Value::as_i64)?);
    let key = format!("{}|{title}", crate::extensions::pages::kept::owner(context)?);
    let now = context.now_ms();
    let known = context.read_state(|found: &Found| found.titles.get(&key).cloned());
    if let Some((at, item)) = known
        && (0..TITLE_KEEP_MS).contains(&(now - at))
    {
        return item;
    }
    // Une recherche qui échoue ou qui traîne ne bloque jamais : on passe au repli, et rien n'est retenu.
    let looked = context
        .timers
        .timeout(PATIENCE_MS, resolve_title(context, &title))
        .await;
    let item = looked.ok()?.ok()?.item_id;
    context.with_state(|found: &mut Found| {
        found
            .titles
            .retain(|_, (at, _)| (0..TITLE_KEEP_MS).contains(&(now - *at)));
        found.titles.insert(key, (now, item.clone()));
    });
    item
}

/// L'app s'ouvre sur cette notification : la séance reprend à peine.
async fn session_opened(context: &CoreContext) {
    let mut waited = 0;
    while context.session.current().is_none() && waited < PATIENCE_MS {
        context.timers.wait(STEP_MS).await;
        waited += STEP_MS;
    }
}

/// Où mène cette notification, au toucher.
pub async fn open(context: &CoreContext, ask: &TapAsk) -> NotificationTap {
    if let Some(route) = on_device(&ask.kind, &ask.item_id) {
        return NotificationTap::Route { route };
    }
    let ref_id = ask.ref_id.as_deref();
    if let Some(invitation_id) = family_poster_request_of(&ask.kind, ref_id) {
        return NotificationTap::FamilyPoster {
            invitation_id: invitation_id.to_owned(),
        };
    }
    let target = parse_target(&ask.target);
    let is_title = target.get("kind").and_then(Value::as_str) == Some("title");
    let extension = needs_pages(&ask.kind, &target);
    if extension || is_title {
        session_opened(context).await;
    }
    let pages = if extension {
        pages_for(context, std::iter::once((ask.kind.clone(), target.clone())), &ask.lang).await
    } else {
        Some(Vec::new())
    };
    let item = if is_title {
        library_item(context, &target).await
    } else {
        None
    };
    let pages = pages.as_deref().map_or(Pages::Unknown, Pages::Known);
    match route_of(&ask.kind, ref_id, &target, &pages, item.as_deref()) {
        Some(route) => NotificationTap::Route { route },
        None if ask.from == TapFrom::Push && !ask.kind.is_empty() => NotificationTap::Route { route: HOME.to_owned() },
        None => NotificationTap::Nowhere,
    }
}
