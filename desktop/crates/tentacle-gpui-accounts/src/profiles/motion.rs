//! Le SURVOL et le focus des tuiles : le rond grandit de 3 % sur place (`tile.rs`) ; la vue
//! retient qui est survolé et combien de fois chaque tuile a basculé (son animation rejoue).
use gpui::Context;

use super::screen::{Hover, WhoIsWatching};
use super::tile::{LIFTED, Lift};

impl WhoIsWatching {
    /// L'échelle d'une tuile : grandie au survol ou au focus du clavier.
    pub(super) fn lift_of(&self, index: usize) -> Lift {
        let hover = self.hovers.get(index).copied().unwrap_or_default();
        // La tuile qui s'ouvre grandit à 110 % (`scale(1.1)`).
        let entering = self.listing.get().and_then(|listing| listing.tiles.get(index));
        if entering.is_some_and(|tile| self.entering.as_deref() == Some(tile.id.as_str())) {
            return Lift {
                from: LIFTED,
                to: 1.1,
                flips: Some(usize::MAX),
            };
        }
        let up = hover.on || index == self.focused;
        let (rest, to) = if up { (1.0, LIFTED) } else { (LIFTED, 1.0) };
        Lift {
            from: rest,
            to,
            // Jamais bougée : posée telle quelle (la tuile du focus arrive déjà grandie).
            flips: (hover.flips > 0).then_some(hover.flips),
        }
    }

    pub(super) fn hover(&mut self, index: usize, on: bool, cx: &mut Context<Self>) {
        if self.hovers.len() <= index {
            self.hovers.resize(index + 1, Hover::default());
        }
        let was_up = self.hovers[index].on || index == self.focused;
        self.hovers[index].on = on;
        if was_up != (on || index == self.focused) {
            self.hovers[index].flips += 1;
        }
        cx.notify();
    }

    pub(super) fn move_focus(&mut self, next: usize, cx: &mut Context<Self>) {
        let previous = std::mem::replace(&mut self.focused, next);
        if previous == next {
            return;
        }
        let top = previous.max(next);
        if self.hovers.len() <= top {
            self.hovers.resize(top + 1, Hover::default());
        }
        for index in [previous, next] {
            if !self.hovers[index].on {
                self.hovers[index].flips += 1;
            }
        }
        cx.notify();
    }
}
