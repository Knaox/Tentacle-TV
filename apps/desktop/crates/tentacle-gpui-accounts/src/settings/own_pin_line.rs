//! La ligne « Mon code PIN » de Réglages › Famille (`MyPinSection`) : l'état du code (cadenas) et
//! le bouton qui ouvre la fenêtre (`own_pin::OwnPinDialog`) — extraite de `own_pin.rs`.
use gpui::{IntoElement, ParentElement, Styled, div, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::own_pin::OwnPinDialog;

/// La ligne : l'état du code (cadenas) et le bouton qui ouvre la fenêtre.
pub fn own_pin_line(
    page: gpui::WeakEntity<super::page::SettingsPage>,
    has_pin: bool,
) -> (gpui::AnyElement, gpui::AnyElement) {
    let p = theme::palette();
    let state = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_size(px(14.0))
        .text_color(p.text_secondary)
        .child(icon(
            if has_pin { Icon::Lock } else { Icon::LockOpen },
            px(17.0),
            p.text_tertiary,
        ))
        .child(if has_pin {
            t!("familyWeb:myPin.on")
        } else {
            t!("familyWeb:myPin.off")
        })
        .into_any_element();
    let label = if has_pin {
        t!("familyWeb:myPin.change")
    } else {
        t!("familyWeb:myPin.set")
    };
    let button = Button::new("settings.familyPin", label)
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .on_click(move |_, _, cx| OwnPinDialog::open(page.clone(), has_pin, cx))
        .into_any_element();
    (state, button)
}
