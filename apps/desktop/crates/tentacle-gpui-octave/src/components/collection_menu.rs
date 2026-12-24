//! Le menu « … » d'une collection (une playlist dans sa tête ; un album, un artiste, une playlist sur sa carte) — `collections/CollectionMenu.tsx`,
//! `CollectionMenuButton.tsx`, `playlists/PlaylistMenu.tsx` : les actions sont celles de la RÈGLE du moteur
//! (`page` › `collectionActions`) pour ce compte et ce serveur — le cœur s'il est gardé, la gestion d'une
//! playlist modifiable (modifier, dupliquer), puis supprimer, en rouge et confirmé ; un filet entre deux
//! groupes. Sans rien à offrir (`useCollectionMenuShown`), ni bouton ni menu. Le menu du kit s'ancre sous le bouton, bord droit aligné. Le partage d'une playlist (lien, personnes,
//! quitter) n'est pas porté : ses actions ne sont pas offertes (rapport).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui::{AnyElement, App, Global, Pixels, Point, SharedString, div, prelude::*, px};
use serde_json::{Value, json};
use tentacle_gpui_kit::components::{MenuItem, Titled as _, dropdown_right, menu, menu_separator};
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{Scope, scoped};

use super::collection_subject::{Subject, label_of, run};
use crate::data::door;
use crate::data::models::Playlist;
use crate::theme as oc;

/// Une action rendue par le moteur : son identifiant, son groupe, en rouge ou non.
#[derive(Clone)]
pub(super) struct Action {
    pub(super) id: String,
    group: String,
    destructive: bool,
    /// Un choix (où entrent les nouveaux titres) : coché s'il est celui en vigueur.
    checked: bool,
}

#[derive(Default)]
struct Menus {
    /// Les actions de chaque contexte (sa forme JSON), une fois dites par le moteur.
    told: HashMap<String, Vec<Action>>,
    asked: HashSet<String>,
    open: Option<SharedString>,
    /// Le menu ouvert au POINTEUR (une playlist de la colonne) : son sujet, l'endroit du clic.
    floating: Option<(Subject, Point<Pixels>)>,
}

impl Global for Menus {}

/// Ferme le menu ouvert ; vrai s'il y en avait un (Échap).
pub fn close_any(cx: &mut App) -> bool {
    let open = cx
        .try_global::<Menus>()
        .is_some_and(|menus| menus.open.is_some() || menus.floating.is_some());
    if open {
        set_open(None, cx);
    }
    open
}

pub(super) fn set_open(key: Option<SharedString>, cx: &mut App) {
    let menus = cx.default_global::<Menus>();
    (menus.open, menus.floating) = (key, None);
    crate::components::fade::poke(cx);
}

/// Les actions de ce contexte ; la première demande part d'ici, la page se redessine à la réponse.
fn actions_of(context: Value, cx: &mut App) -> Option<Vec<Action>> {
    let key = context.to_string();
    let menus = cx.default_global::<Menus>();
    if let Some(told) = menus.told.get(&key) {
        return Some(told.clone());
    }
    if menus.asked.insert(key.clone()) {
        let client = engine::client(cx);
        cx.spawn(async move |cx| {
            let told = door::ask(
                &client,
                json!({ "type": "page", "op": "collectionActions", "context": context }),
            )
            .await;
            let actions: Vec<Action> = told
                .ok()
                .and_then(|told| told["actions"].as_array().cloned())
                .into_iter()
                .flatten()
                .map(|action| Action {
                    id: action["id"].as_str().unwrap_or_default().to_owned(),
                    group: action["group"].as_str().unwrap_or_default().to_owned(),
                    destructive: action["destructive"].as_bool().unwrap_or(false),
                    checked: action["checked"].as_bool().unwrap_or(false),
                })
                .collect();
            cx.update(|cx| {
                let menus = cx.default_global::<Menus>();
                menus.asked.remove(&key);
                menus.told.insert(key, actions);
                crate::components::fade::poke(cx);
            });
        })
        .detach();
    }
    None
}

/// Une ligne que la PAGE ajoute à celles de la règle du moteur, en tête du menu.
pub struct More {
    pub id: &'static str,
    pub glyph: Icon,
    pub label: String,
    pub run: Rc<dyn Fn(&mut App)>,
}

/// « … » d'une playlist dans sa tête : d'abord ce que la page y ajoute, puis, si l'on peut écrire (en ligne), les
/// actions de la règle du moteur. Rien s'il n'a rien à offrir.
pub fn playlist_menu(playlist: &Playlist, writes: bool, more: Vec<More>, cx: &mut App) -> Option<AnyElement> {
    let subject = Subject::Playlist(playlist.clone());
    let actions = writes
        .then(|| subject.context(cx))
        .flatten()
        .map(|context| offered(context, cx))
        .unwrap_or_default();
    (!more.is_empty() || !actions.is_empty()).then(|| button("head", &subject, &actions, &more, 52.0, None, cx))
}

/// La clé du menu de ce sujet, à cette place (la tête, une carte).
pub fn key_of(place: &str, subject: &Subject) -> SharedString {
    SharedString::from(format!(
        "octave-collection-menu-{place}-{}-{}",
        subject.section(),
        subject.id()
    ))
}

/// Ouvre ce menu (le clic droit d'une carte).
pub fn open(key: SharedString, cx: &mut App) {
    set_open(Some(key), cx);
}

/// Ouvre le menu de ce sujet à cet endroit de la fenêtre (le clic droit dans la colonne).
pub fn open_at(subject: Subject, at: Point<Pixels>, cx: &mut App) {
    set_open(None, cx);
    cx.default_global::<Menus>().floating = Some((subject, at));
}

/// Les actions de ce contexte que l'app sait nommer.
pub(super) fn offered(context: Value, cx: &mut App) -> Vec<Action> {
    let told = actions_of(context, cx).unwrap_or_default();
    told.into_iter()
        .filter(|action| label_of(&action.id).is_some())
        .collect()
}

/// Le menu ouvert au pointeur : son sujet, l'endroit du clic.
pub(super) fn floating(cx: &App) -> Option<(Subject, Point<Pixels>)> {
    cx.try_global::<Menus>()?.floating.clone()
}

/// Le menu est-il ouvert ? (Son bouton reste alors visible.)
pub fn is_open(key: &SharedString, cx: &App) -> bool {
    cx.try_global::<Menus>().and_then(|menus| menus.open.clone()).as_ref() == Some(key)
}

/// « … » et son menu ; `side` : le côté du bouton (48 dans une tête, 36 sur une carte) ; `reveal` : l'opacité du
/// bouton fermé (révélé au survol d'une carte). Rien si le menu n'a rien à offrir.
pub fn collection_menu(
    place: &str,
    subject: &Subject,
    side: f32,
    reveal: Option<f32>,
    cx: &mut App,
) -> Option<AnyElement> {
    let context = subject.context(cx)?;
    let actions = offered(context, cx);
    Some(button(place, subject, &actions, &[], side, reveal, cx))
}

fn button(
    place: &str,
    subject: &Subject,
    actions: &[Action],
    more: &[More],
    side: f32,
    reveal: Option<f32>,
    cx: &App,
) -> AnyElement {
    let key = key_of(place, subject);
    let open = is_open(&key, cx);
    let p = oc::palette().base;
    let head = side >= 48.0;
    let toggle = key.clone();
    let trigger = div()
        .id(key.clone())
        .flex()
        .size(px(side))
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        // Dans une tête, un rond comme ses voisins ; sur une carte, rien avant le survol.
        .when(head, |button| button.bg(p.cta_secondary_bg))
        .hover(move |style| style.bg(if head { p.cta_secondary_bg_hover } else { p.fill_subtle }))
        .when_some(reveal.filter(|_| !open), |button, reveal| button.opacity(reveal))
        // Menu ouvert, la bulle du bouton se tait : elle en couvrait la tête.
        .title(if open { String::new() } else { subject.label() })
        .child(if head {
            icon(Icon::DotsThreeBold, px(22.0), p.cta_secondary_fg)
        } else {
            icon(Icon::DotsThree, px(20.0), p.text_secondary)
        })
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let open = is_open(&toggle, cx);
            set_open((!open).then(|| toggle.clone()), cx);
        });
    if !open || (actions.is_empty() && more.is_empty()) {
        return trigger.into_any_element();
    }
    // Aux couleurs de la PAGE : son bouton peut vivre dans une scène sombre.
    let list = scoped(Scope::Page, || panel(actions, more, subject));
    let id = SharedString::from(format!("{key}-panel"));
    dropdown_right(id, true, trigger, list, |_, _, cx| set_open(None, cx)).into_any_element()
}

pub(super) fn panel(actions: &[Action], more: &[More], subject: &Subject) -> AnyElement {
    let mut rows: Vec<AnyElement> = Vec::new();
    for line in more {
        let run = line.run.clone();
        rows.push(
            MenuItem::new(
                SharedString::from(format!("octave-more-{}", line.id)),
                line.label.clone(),
            )
            .icon(line.glyph)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                set_open(None, cx);
                run(cx);
            })
            .into_any_element(),
        );
    }
    if !more.is_empty() && !actions.is_empty() {
        rows.push(menu_separator().into_any_element());
    }
    for (index, action) in actions.iter().enumerate() {
        if index > 0 && actions[index - 1].group != action.group {
            rows.push(menu_separator().into_any_element());
        }
        let Some((glyph, label)) = label_of(&action.id) else {
            continue;
        };
        let (id, target) = (action.id.clone(), subject.clone());
        let line = MenuItem::new(SharedString::from(format!("octave-collection-{}", action.id)), label)
            .icon(glyph)
            .checked(action.checked);
        let line = if action.destructive { line.danger() } else { line };
        rows.push(
            line.on_click(move |_, _, cx| {
                cx.stop_propagation();
                set_open(None, cx);
                run(&id, &target, cx);
            })
            .into_any_element(),
        );
    }
    menu().w(px(288.0)).children(rows).into_any_element()
}
