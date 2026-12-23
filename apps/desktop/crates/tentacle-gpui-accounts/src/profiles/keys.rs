//! Le CLAVIER de « Qui regarde ? » : les flèches parcourent les profils (la première désigne celui du
//! moment, sa colonne s'ouvre), Entrée l'ouvre ; sur le pavé, les chiffres se tapent, ⌫ efface, Échap revient (`pinKeys.ts`).
use gpui::{Context, KeyDownEvent};

use super::screen::WhoIsWatching;

impl WhoIsWatching {
    pub(super) fn key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        if stroke.modifiers.platform || stroke.modifiers.control || stroke.modifiers.alt {
            return;
        }
        let key = stroke.key.as_str();
        if self.pin.is_some() {
            const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
            match key {
                "escape" => self.back(cx),
                "backspace" | "delete" => self.erase(cx),
                _ => {
                    if let Some(digit) = DIGITS.iter().find(|digit| **digit == key) {
                        self.digit(digit, cx);
                    }
                }
            }
            return;
        }
        let count = self.listing.get().map_or(0, |listing| listing.tiles.len());
        if count == 0 || self.entering.is_some() {
            return;
        }
        match key {
            "left" | "up" => self.move_focus((self.focused + count - 1) % count, cx),
            "right" | "down" => self.move_focus((self.focused + 1) % count, cx),
            "home" => self.move_focus(0, cx),
            "end" => self.move_focus(count - 1, cx),
            "enter" | "space" => self.pick(self.focused, cx),
            "escape" if self.can_cancel() => self.cancel(cx),
            _ => {}
        }
    }

    pub(super) fn can_cancel(&self) -> bool {
        self.overlay || (!self.at_launch && self.listing.get().is_some_and(|listing| listing.can_cancel))
    }
}
