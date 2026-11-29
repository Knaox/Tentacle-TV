//! LA BARRE DU HAUT, ce qu'elle porte — `useNavDestinations.ts` de l'ancien web : les
//! destinations dans l'ordre (l'accueil, « Pour vous », Ma liste, Mes favoris, les
//! bibliothèques), lesquelles sont ÉPINGLÉES dans la barre, et ce que « Plus » montre de chaque
//! bibliothèque (son nombre de titres, une œuvre qui illustre sa tuile). Épingler ou retirer
//! s'écrit sur l'APPAREIL, dans les clés de l'ancien web (`rules.rs`).

pub mod rules;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use self::rules::{
    NAV_BAR_KEY, NavLayout, PINNED_NAV_KEY, append_pinned, apply_order, layout_json, parse_layout, pinned_list,
    reorder_pinned, with_hidden, with_pinned_list,
};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::cards::image_url::{ImageBox, image_url_boxed};
use crate::library::remote::fetch::Remote;
use crate::library::remote::libraries::libraries;

/// Les listes, dans l'ordre par défaut (après l'accueil et « Pour vous »).
const LISTS: [&str; 2] = ["watchlist", "favorites"];

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum NavBarIntent {
    /// La barre ; `core` : les destinations de base présentes ICI (`home`, `recommendations`).
    NavBar { core: Vec<String> },
    /// Épingler (`pin`) ou retirer une destination, puis la barre telle qu'elle devient.
    NavBarPin { core: Vec<String>, key: String, pin: bool },
    /// Range les destinations ÉPINGLÉES dans cet ordre (« Personnaliser la barre » : glisser, ↑ ↓ —
    /// `editor.reorder`), puis la barre.
    NavBarOrder { core: Vec<String>, pinned: Vec<String> },
    /// Rend la barre d'origine (`editor.reset` : la disposition vidée), puis la barre.
    NavBarReset { core: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NavBarLibrary {
    /// `lib-<id>` : la clé de la barre.
    pub key: String,
    pub id: String,
    pub name: String,
    pub collection_type: Option<String>,
    pub count: i32,
    /// Le fond d'un de ses titres (480 de large) ; `null` : la tuile sans image.
    pub artwork_url: Option<String>,
    /// Elle a des titres : elle a sa place dans la barre.
    pub watchable: bool,
    pub pinned: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NavBarList {
    /// `watchlist`, `favorites`.
    pub key: String,
    pub pinned: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NavBarView {
    /// La barre, dans l'ordre : les clés épinglées.
    pub bar: Vec<String>,
    pub libraries: Vec<NavBarLibrary>,
    pub lists: Vec<NavBarList>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum NavBarAnswer {
    NavBar(NavBarView),
    NavBarPin(NavBarView),
    NavBarOrder(NavBarView),
    NavBarReset(NavBarView),
}

async fn stored(context: &CoreContext, key: &str) -> Result<Option<String>, Refusal> {
    context
        .services
        .store
        .get(key)
        .await
        .map_err(|error| Refusal(error.code()))
}

async fn store(context: &CoreContext, key: &str, value: &str) -> Result<(), Refusal> {
    context
        .services
        .store
        .set(key, value)
        .await
        .map_err(|error| Refusal(error.code()))
}

/// La barre d'après les bibliothèques du compte et ce que l'appareil a gardé.
async fn view(context: &CoreContext, core: &[String]) -> Result<NavBarView, Refusal> {
    let layout = parse_layout(stored(context, NAV_BAR_KEY).await?.as_deref());
    let pinned_raw = stored(context, PINNED_NAV_KEY).await?;
    let remote = Remote::open(context)?;
    let entries = libraries(&remote).await.map_err(|error| Refusal(error.code()))?;
    let shown = |key: &str| !layout.hidden.iter().any(|hidden| hidden == key);
    let libraries: Vec<NavBarLibrary> = entries
        .into_iter()
        .map(|entry| {
            let count = entry.view.recursive_item_count.unwrap_or(0);
            let key = format!("lib-{}", entry.view.id);
            let art = entry.random_items.iter().find(|item| item.has_backdrop);
            NavBarLibrary {
                artwork_url: art.map(|item| {
                    image_url_boxed(
                        &remote.jellyfin,
                        &item.id,
                        "Backdrop",
                        ImageBox::width(480),
                        Some(70),
                        None,
                    )
                }),
                watchable: count > 0,
                pinned: count > 0 && shown(&key),
                key,
                id: entry.view.id,
                name: entry.view.name,
                collection_type: entry.view.collection_type,
                count,
            }
        })
        .collect();
    let lists: Vec<NavBarList> = LISTS
        .iter()
        .map(|key| NavBarList {
            key: (*key).to_owned(),
            pinned: pinned_list(pinned_raw.as_deref(), key),
        })
        .collect();
    // L'ordre par défaut — base, listes, bibliothèques qui ont des titres —, puis le choisi.
    let defaults: Vec<(String, bool)> = core
        .iter()
        .map(|key| (key.clone(), shown(key)))
        .chain(lists.iter().map(|list| (list.key.clone(), list.pinned)))
        .chain(
            libraries
                .iter()
                .filter(|library| library.watchable)
                .map(|library| (library.key.clone(), library.pinned)),
        )
        .collect();
    let keys: Vec<String> = defaults.iter().map(|(key, _)| key.clone()).collect();
    let bar = apply_order(&keys, &layout.order)
        .into_iter()
        .filter(|key| defaults.iter().any(|(known, pinned)| known == key && *pinned))
        .collect();
    Ok(NavBarView { bar, libraries, lists })
}

/// Épingle (au bout de la barre) ou retire une destination.
async fn pin(context: &CoreContext, core: &[String], key: &str, on: bool) -> Result<NavBarView, Refusal> {
    let before = view(context, core).await?;
    let mut layout = parse_layout(stored(context, NAV_BAR_KEY).await?.as_deref());
    if LISTS.contains(&key) {
        let raw = stored(context, PINNED_NAV_KEY).await?;
        store(context, PINNED_NAV_KEY, &with_pinned_list(raw.as_deref(), key, on)).await?;
    } else {
        layout.hidden = with_hidden(&layout.hidden, key, !on);
    }
    if on {
        let all = every_key(core, &before);
        layout.order = append_pinned(&apply_order(&all, &layout.order), &before.bar, key);
    }
    store(context, NAV_BAR_KEY, &layout_json(&layout)).await?;
    view(context, core).await
}

/// Toutes les destinations qui peuvent être dans la barre, dans l'ordre par défaut.
fn every_key(core: &[String], view: &NavBarView) -> Vec<String> {
    core.iter()
        .cloned()
        .chain(view.lists.iter().map(|list| list.key.clone()))
        .chain(
            view.libraries
                .iter()
                .filter(|library| library.watchable)
                .map(|library| library.key.clone()),
        )
        .collect()
}

/// Les épinglées dans cet ordre (`reorderPinned`), les autres ensuite.
async fn order(context: &CoreContext, core: &[String], pinned: &[String]) -> Result<NavBarView, Refusal> {
    let before = view(context, core).await?;
    let mut layout = parse_layout(stored(context, NAV_BAR_KEY).await?.as_deref());
    layout.order = reorder_pinned(&every_key(core, &before), pinned);
    store(context, NAV_BAR_KEY, &layout_json(&layout)).await?;
    view(context, core).await
}

/// La barre d'origine : ni ordre choisi ni destination retirée (`EMPTY_LAYOUT`).
async fn reset(context: &CoreContext, core: &[String]) -> Result<NavBarView, Refusal> {
    store(context, NAV_BAR_KEY, &layout_json(&NavLayout::default())).await?;
    view(context, core).await
}

pub async fn handle(context: &CoreContext, intent: NavBarIntent) -> Result<NavBarAnswer, Refusal> {
    Ok(match intent {
        NavBarIntent::NavBar { core } => NavBarAnswer::NavBar(view(context, &core).await?),
        NavBarIntent::NavBarPin { core, key, pin: on } => NavBarAnswer::NavBarPin(pin(context, &core, &key, on).await?),
        NavBarIntent::NavBarOrder { core, pinned } => NavBarAnswer::NavBarOrder(order(context, &core, &pinned).await?),
        NavBarIntent::NavBarReset { core } => NavBarAnswer::NavBarReset(reset(context, &core).await?),
    })
}
