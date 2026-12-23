//! La ligne « Mon code PIN » de Réglages › Famille : l'état du code, et le bouton qui ouvre la fenêtre
//! (`own_pin::OwnPinDialog`).
use gpui::{AnyElement, IntoElement, WeakEntity};
use tentacle_gpui_kit::components::{Button, ButtonSize};
use tentacle_gpui_kit::{Icon, t};

use super::own_pin::OwnPinDialog;
use super::page::SettingsPage;

/// L'état du code, dit en une phrase, et le bouton qui le pose ou le change.
pub fn own_pin_line(page: WeakEntity<SettingsPage>, has_pin: bool) -> (String, AnyElement) {
    let (state, label, glyph) = if has_pin {
        (t!("familyWeb:myPin.on"), t!("familyWeb:myPin.change"), Icon::Lock)
    } else {
        (t!("familyWeb:myPin.off"), t!("familyWeb:myPin.set"), Icon::LockOpen)
    };
    let button = Button::new("settings.familyPin", label)
        .size(ButtonSize::Small)
        .icon(glyph)
        .on_click(move |_, _, cx| OwnPinDialog::open(page.clone(), has_pin, cx))
        .into_any_element();
    (state, button)
}
