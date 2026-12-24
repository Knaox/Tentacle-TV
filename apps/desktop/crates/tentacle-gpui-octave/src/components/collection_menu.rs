//! Le menu « … » d'une collection (une playlist dans sa tête ; un album, un artiste, une playlist sur sa carte) — `collections/CollectionMenu.tsx`,
//! `CollectionMenuButton.tsx`, `playlists/PlaylistMenu.tsx` : les actions sont celles de la RÈGLE du moteur
//! (`page` › `collectionActions`) pour ce compte et ce serveur — le cœur s'il est gardé, la gestion d'une
//! playlist modifiable (modifier, dupliquer), puis supprimer, en rouge et confirmé ; un filet entre deux
//! groupes. Sans rien à offrir (`useCollectionMenuShown`), ni bouton ni menu. Le panneau (`w-60 p-1.5`, encre
//! de menu opaque) s'ancre sous le bouton, bord droit aligné. Le partage d'une playlist (lien, personnes,
//! quitter) n'est pas porté : ses actions ne sont pas offertes (rapport).

use std::collections::{HashMap, HashSet};

use gpui::{Anchor, AnyElement, App, Global, Pixels, Point, SharedString, anchored, deferred, div, prelude::*, px};
use serde_json::{Value, json};
use tentacle_gpui_kit::components;
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{Scope, scoped};

use super::collection_subject::{Subject, label_of, run};
use crate::data::door;
use crate::data::models::Playlist;
use crate::theme as oc;

/// Une action rendue par le moteur : son identifiant, son groupe, en rouge ou non.
#[derive(Clone)]
struct Action {
    id: String,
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

fn set_open(key: Option<SharedString>, cx: &mut App) {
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

/// « … » d'une playlist dans sa tête  ; rien s'il n'a rien à offrir.
pub fn playlist_menu(playlist: &Playlist, cx: &mut App) -> Option<AnyElement> {
    collection_menu("head", &Subject::Playlist(playlist.clone()), 52.0, None, cx)
}

/// « Partager » dans la tête d'une playlist, si le moteur l'offre : ses membres là où un serveur les tient, le
/// lien sinon.
pub fn share_button(playlist: &Playlist, cx: &mut App) -> Option<AnyElement> {
    let subject = Subject::Playlist(playlist.clone());
    let actions = offered(subject.context(cx)?, cx);
    let id = ["shareWith", "members", "shareLink"]
        .into_iter()
        .find(|wanted| actions.iter().any(|action| action.id == *wanted))?;
    let (glyph, label) = label_of(id)?;
    Some(
        components::Button::new("octave-share", label)
            .size(components::ButtonSize::Large)
            .icon(glyph)
            .on_click(move |_, _, cx| run(id, &subject, cx))
            .into_any_element(),
    )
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

/// Le menu ouvert au pointeur : à poser par la coquille d'Octave, par-dessus tout.
pub fn floating(cx: &mut App) -> Option<AnyElement> {
    let (subject, at) = cx.try_global::<Menus>()?.floating.clone()?;
    let context = subject.context(cx)?;
    let actions = offered(context, cx);
    if actions.is_empty() {
        return None;
    }
    let list = div()
        .id("octave-floating-menu")
        .occlude()
        .on_mouse_down_out(|_, _, cx| set_open(None, cx))
        .child(panel(&actions, &subject));
    let list = tentacle_gpui_kit::motion::fade_in(
        "octave-floating-menu-in",
        list,
        tentacle_gpui_kit::theme::DURATION_MENU_IN,
    );
    let place = anchored().position(at).snap_to_window_with_margin(px(8.0)).child(list);
    Some(deferred(place).with_priority(2).into_any_element())
}

/// Les actions de ce contexte que l'app sait nommer.
fn offered(context: Value, cx: &mut App) -> Vec<Action> {
    let told = actions_of(context, cx).unwrap_or_default();
    told.into_iter()
        .filter(|action| label_of(&action.id).is_some())
        .collect()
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
    let key = key_of(place, subject);
    let open = is_open(&key, cx);
    let p = oc::palette().base;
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
        .hover(move |style| style.bg(p.fill_subtle))
        .when_some(reveal.filter(|_| !open), |button, reveal| button.opacity(reveal))
        .tooltip(components::tip(subject.label()))
        .child(icon(Icon::DotsThree, px(20.0), p.text_secondary))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let open = is_open(&toggle, cx);
            set_open((!open).then(|| toggle.clone()), cx);
        });
    if !open || actions.is_empty() {
        return Some(trigger.into_any_element());
    }
    Some(anchor_end(
        key,
        trigger,
        // Aux couleurs de la PAGE : son bouton peut vivre dans une scène sombre.
        scoped(Scope::Page, || panel(&actions, subject)).into_any_element(),
    ))
}

fn panel(actions: &[Action], subject: &Subject) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    let mut rows: Vec<AnyElement> = Vec::new();
    for (index, action) in actions.iter().enumerate() {
        if index > 0 && actions[index - 1].group != action.group {
            rows.push(
                div()
                    .mx_2()
                    .my(px(6.0))
                    .h(px(1.0))
                    .bg(p.border_subtle)
                    .into_any_element(),
            );
        }
        let Some((glyph, label)) = label_of(&action.id) else {
            continue;
        };
        let ink = if action.destructive {
            p.status_error_fg
        } else {
            p.text_primary
        };
        let glyph_ink = if action.destructive {
            p.status_error_fg
        } else {
            p.text_tertiary
        };
        let (id, target) = (action.id.clone(), subject.clone());
        rows.push(
            div()
                .id(SharedString::from(format!("octave-collection-{}", action.id)))
                .flex()
                .w_full()
                .items_center()
                .gap_3()
                .rounded(oc::RADIUS_NAV)
                .px_3()
                .py_2()
                .text_sm()
                .text_color(ink)
                .cursor_pointer()
                .hover(move |style| style.bg(oc.hover))
                .child(icon(glyph, px(16.0), glyph_ink))
                .child(div().flex_1().truncate().child(label))
                .when(action.checked, |row| {
                    row.child(icon(Icon::Check, px(16.0), p.text_secondary))
                })
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    set_open(None, cx);
                    run(&id, &target, cx);
                })
                .into_any_element(),
        );
    }
    div()
        .w(px(272.0))
        .p(px(6.0))
        .flex()
        .flex_col()
        .rounded(tentacle_gpui_kit::theme::RADIUS_XL)
        .bg(oc.ink_menu)
        .shadow(oc::shadow_menu())
        .children(rows)
        .into_any_element()
}

/// Le panneau SOUS son bouton, bord droit aligné, à 6 points, gardé dans la fenêtre ; un appui ailleurs le
/// referme ; il paraît en fondu (`--duration-menu-in`).
fn anchor_end(id: SharedString, trigger: impl IntoElement, panel: AnyElement) -> AnyElement {
    let list_id = SharedString::from(format!("{id}-panel"));
    let list = div()
        .id(list_id.clone())
        .occlude()
        .mt(px(6.0))
        .on_mouse_down_out(|_, _, cx| set_open(None, cx))
        .child(panel);
    let list = tentacle_gpui_kit::motion::fade_in(list_id, list, tentacle_gpui_kit::theme::DURATION_MENU_IN);
    div()
        .relative()
        .flex()
        .flex_col()
        .child(trigger)
        .child(
            div().absolute().right_0().top_full().child(
                deferred(
                    anchored()
                        .anchor(Anchor::TopRight)
                        .snap_to_window_with_margin(px(8.0))
                        .child(list),
                )
                .with_priority(1),
            ),
        )
        .into_any_element()
}
