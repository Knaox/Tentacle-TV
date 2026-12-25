//! L'EXTENSION HORS DE SES PAGES : les vues qu'elle déclare pour un lieu de l'app (`views.slots` : l'accueil, la fiche
//! d'un titre, une recherche), et le compteur de sa ligne dans la navigation. Le lieu ne connaît aucune extension :
//!
//! ```ignore
//! // Dans la page, là où l'extension peut prendre place (rien si aucune n'a rien à dire) :
//! view_slot::render("extension.slot", &ExtensionSlot::title(&key, &item), window, cx)
//! ```
//! Une vue d'emplacement se dessine sans son titre ni sa barre d'outils ; elle ne prend AUCUNE place tant qu'elle n'a
//! rien à montrer (ni squelette, ni erreur), et se relit comme une page tant qu'elle est à l'écran.
use std::time::Duration;

use gpui::{AnyElement, App, ElementId, Global, IntoElement, ParentElement, Styled, Window, div, px};
use tentacle_client::{SlotEntry, ViewSlotPlace};
use tentacle_gpui_kit::view_slot::{self, ExtensionSlot, SlotPlace};
use tentacle_gpui_kit::{bar, engine};

use crate::ask::{self, ViewAddress};
use crate::stack::ViewStack;

/// Les compteurs se relisent à ce rythme, tant qu'une extension en déclare un.
const BADGES_EVERY: Duration = Duration::from_secs(60);

#[derive(Default)]
struct Slots(Vec<SlotEntry>);

impl Global for Slots {}

pub(crate) fn init(cx: &mut App) {
    view_slot::provide(cx, view_slot::EXTENSION, |slot: &ExtensionSlot, window, cx| {
        render(slot, window, cx)
    });
}

/// Oublie tout (un autre compte, un autre serveur).
pub(crate) fn forget(cx: &mut App) {
    know(cx, Vec::new());
}

fn know(cx: &mut App, slots: Vec<SlotEntry>) {
    let home = slots.iter().filter(|entry| entry.place == ViewSlotPlace::Home);
    view_slot::set_on_home(cx, home.map(|entry| entry.plugin_id.clone()).collect());
    cx.set_global(Slots(slots));
}

/// Relit les emplacements et les compteurs : la liste des extensions vient d'être lue.
pub(crate) fn refresh(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let slots = ask::slots(&client).await.unwrap_or_default();
        cx.update(|cx| {
            know(cx, slots);
            cx.refresh_windows();
        });
        read_badges(&client, cx).await;
    })
    .detach();
}

async fn read_badges(client: &tentacle_client::Client, cx: &mut gpui::AsyncApp) {
    let Ok(badges) = ask::badges(client).await else { return };
    cx.update(|cx| {
        let counts = badges.into_iter().map(|badge| (badge.nav, badge.badge.label));
        bar::set_page_counts(cx, counts.collect());
    });
}

/// Un geste vient d'aboutir : les compteurs ont pu bouger.
pub(crate) fn refresh_badges(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| read_badges(&client, cx).await).detach();
}

/// Le compteur suit ce qui bouge chez l'extension : relu chaque minute, et tout de suite après un geste abouti.
pub(crate) fn watch_badges(cx: &mut App) {
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(BADGES_EVERY).await;
            let client = cx.update(|cx| {
                // Sans page d'extension, rien à compter ; une extension sans compteur ne coûte aucune requête.
                let wanted = engine::is_installed(cx) && !bar::pages(cx).is_empty();
                wanted.then(|| engine::client(cx))
            });
            if let Some(client) = client {
                read_badges(&client, cx).await;
            }
        }
    })
    .detach();
}

fn place_of(place: SlotPlace) -> ViewSlotPlace {
    match place {
        SlotPlace::Home => ViewSlotPlace::Home,
        SlotPlace::Title => ViewSlotPlace::Title,
        SlotPlace::Search => ViewSlotPlace::Search,
    }
}

/// Les vues de ce lieu, l'une sous l'autre ; rien si aucune n'a rien à montrer.
fn render(slot: &ExtensionSlot, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let place = place_of(slot.place);
    let entries: Vec<SlotEntry> = cx
        .try_global::<Slots>()?
        .0
        .iter()
        .filter(|entry| entry.place == place)
        .filter(|entry| slot.plugin.as_ref().is_none_or(|plugin| plugin == &entry.plugin_id))
        .cloned()
        .collect();
    let mut shown = Vec::new();
    for entry in entries {
        let address = ViewAddress {
            plugin_id: entry.plugin_id.clone(),
            path: entry.view.clone(),
            state: slot.params.clone(),
        };
        // Gardée tant que la page qui la porte se dessine ; quittée, elle cesse d'être relue. Elle réveille la page
        // quand elle a enfin quelque chose à dire.
        let key = format!("extension-slot-{}{}-{:?}", entry.plugin_id, entry.view, slot.params);
        let stack = window.use_keyed_state(ElementId::Name(key.into()), cx, |_, cx| ViewStack::slot(address, cx));
        if stack.read(cx).has_view() {
            shown.push(stack);
        }
    }
    (!shown.is_empty()).then(|| {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(40.0))
            .children(shown)
            .into_any_element()
    })
}
