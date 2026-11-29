//! Les ENTRÉES DE NAVIGATION des pages d'extension : le moteur dit lesquelles ce compte voit et où
//! chacune se place (`viewNav` : dans la barre, ou dans « Plus » seulement — la règle et les
//! épingles de l'appareil sont à lui) ; ici on les POSE au kit (`bar::set_pages`), et la coquille
//! les dessine sans rien savoir d'une extension.
//!
//! Une autre zone épingle ou retire une page sans dépendre de cette crate, par l'action nommée
//! `extensions::PinPage { key, pin }` (« Personnaliser la barre »).
use gpui::{Action, App};
use serde::Deserialize;
use tentacle_client::NavEntry;
use tentacle_gpui_kit::bar::{self, BarPage};
use tentacle_gpui_kit::{Icon, engine};

use crate::{ask, look};

/// Épingler une page d'extension dans la barre, ou l'en retirer.
#[derive(Clone, PartialEq, Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = extensions)]
pub struct PinPage {
    pub key: String,
    pub pin: bool,
}

pub(crate) fn init(cx: &mut App) {
    cx.on_action(|action: &PinPage, cx| {
        if !engine::is_installed(cx) {
            return;
        }
        let client = engine::client(cx);
        let (key, pin) = (action.key.clone(), action.pin);
        cx.spawn(async move |cx| {
            if let Ok(entries) = ask::nav_pin(&client, key, pin).await {
                cx.update(|cx| show(cx, &entries));
            }
        })
        .detach();
    });
}

/// L'entrée telle que la barre la dessine : son icône du kit (une icône inconnue : la pièce de
/// puzzle des extensions).
fn page_of(entry: &NavEntry) -> BarPage {
    BarPage {
        key: entry.key.clone().into(),
        label: entry.label.clone().into(),
        icon: entry.icon.as_deref().and_then(look::glyph).unwrap_or(Icon::PuzzlePiece),
        path: entry.nav.clone(),
        in_bar: entry.in_bar,
        pinnable: entry.pinnable,
        group: entry.plugin_name.clone().into(),
    }
}

/// Pose les entrées au kit (la liste entière ; vide : plus aucune page).
pub fn show(cx: &mut App, entries: &[NavEntry]) {
    bar::set_pages(cx, entries.iter().map(page_of).collect());
}
