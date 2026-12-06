//! Le CLAVIER des contrôles, comme CEF : Tab / ⇧Tab passent d'un contrôle à l'autre, Entrée et
//! Espace l'actionnent (le clic clavier de GPUI), et l'ANNEAU (`:focus-visible` de `index.css` :
//! 2 de `--border-focus` à 2 du bord) ne paraît que si le focus est venu du CLAVIER.
//!
//! Dans un menu ouvert (`useMenuKeyboard.ts`) : le focus entre sur la première entrée, ↑ ↓
//! bouclent, Début / Fin vont aux bouts ; la ligne atteinte au clavier se voit comme survolée.
//!
//! ```ignore
//! let focus = focus::handle(id.clone(), window, cx);       // gardé d'une image à l'autre
//! div().id(id).relative().track_focus(&focus)
//!     .when(focus::shows_ring(&focus, window), |el| el.child(focus::ring(theme::RADIUS_PILL, 2.0)))
//! ```
use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, Div, ElementId, FocusHandle, KeyBinding, KeyDownEvent, Pixels, Window, actions, div, prelude::*, px};

use crate::theme;

actions!(focus, [FocusNext, FocusPrev]);

/// Tab et ⇧Tab, pour toute la fenêtre. Un champ qui veut la tabulation écoute l'ACTION `FocusNext` sur un parent
/// (`completion`) : un `key_down` ne la voit jamais, GPUI joue les liaisons avant les écouteurs de touche.
pub(crate) fn install(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrev, None),
    ]);
    // La fenêtre est tenue pendant la distribution de la touche : le pas se joue juste après.
    cx.on_action(|_: &FocusNext, cx| step(cx, true));
    cx.on_action(|_: &FocusPrev, cx| step(cx, false));
}

fn step(cx: &mut App, forward: bool) {
    cx.defer(move |cx| {
        // La fenêtre active, sinon la première (une app en arrière-plan n'en a pas d'active).
        let Some(window) = cx.active_window().or_else(|| cx.windows().first().copied()) else {
            return;
        };
        let _ = window.update(cx, |_, window, cx| {
            if forward {
                window.focus_next(cx);
            } else {
                window.focus_prev(cx);
            }
        });
    });
}

/// Le focus d'un contrôle, gardé sous son identifiant ; atteignable à la tabulation.
pub fn handle(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id.into(), cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

/// Le focus est-il là ET venu du clavier ? (`:focus-visible`)
pub fn shows_ring(handle: &FocusHandle, window: &Window) -> bool {
    handle.is_focused(window) && window.last_input_was_keyboard()
}

/// L'anneau en OMBRE INTÉRIEURE (2 de `--border-focus` sur le bord), pour un style de focus
/// (`.focus_visible(|style| style.shadow(focus::ring_shadow()))`) quand la boîte n'a pas d'enfant
/// à poser : GPUI peint une ombre extérieure SOUS la boîte (une boîte transparente la montrerait
/// pleine). Écart avec l'`outline-offset: 2px` de la base : sur le bord, pas décollé.
pub fn ring_shadow() -> Vec<gpui::BoxShadow> {
    vec![gpui::BoxShadow {
        color: theme::palette().border_focus.into(),
        offset: gpui::point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(2.0),
        inset: true,
    }]
}

/// L'anneau : 2 de `--border-focus`, à `offset` du bord (2 : l'`outline-offset` de la base ; 0 :
/// le `ring-2` d'un interrupteur). À poser en enfant d'une boîte `relative` de rayon `radius`.
pub fn ring(radius: Pixels, offset: f32) -> Div {
    let outset = px(-(offset + 2.0));
    div()
        .absolute()
        .top(outset)
        .left(outset)
        .right(outset)
        .bottom(outset)
        .rounded(radius + px(offset + 2.0))
        .border_2()
        .border_color(theme::palette().border_focus)
}

/// Les focus des lignes d'un menu reconstruit à chaque image : un réservoir, distribué dans l'ordre
/// des lignes (une ligne garde le sien tant que le menu garde sa forme). `start` à chaque rendu,
/// `take` par ligne, `taken` pour `menu_keys`.
pub struct MenuFocus {
    pool: Vec<FocusHandle>,
    next: Cell<usize>,
}

impl MenuFocus {
    pub fn new(size: usize, cx: &mut App) -> Self {
        Self {
            pool: (0..size).map(|_| cx.focus_handle().tab_stop(true)).collect(),
            next: Cell::new(0),
        }
    }

    pub fn start(&self) {
        self.next.set(0);
    }

    pub fn take(&self) -> Option<FocusHandle> {
        let index = self.next.get();
        self.next.set(index + 1);
        self.pool.get(index).cloned()
    }

    pub fn taken(&self) -> Vec<FocusHandle> {
        self.pool[..self.next.get().min(self.pool.len())].to_vec()
    }
}

/// Les entrées d'un menu ouvert, dans l'ordre : la touche qui les parcourt (↑ ↓ bouclent, Début /
/// Fin aux bouts). Rien d'autre n'est retenu : Échap et Entrée suivent leur chemin.
pub fn menu_keys(items: Vec<FocusHandle>) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    let items = Rc::new(items);
    move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
        let Some(next) = menu_step(&items, event.keystroke.key.as_str(), window) else {
            return;
        };
        cx.stop_propagation();
        window.focus(&items[next], cx);
    }
}

/// La place visée par la touche, s'il y en a une.
fn menu_step(items: &[FocusHandle], key: &str, window: &Window) -> Option<usize> {
    let current = items.iter().position(|item| item.is_focused(window));
    next_index(current, items.len(), key)
}

/// La règle de `useMenuKeyboard.ts`, seule (essayée).
pub fn next_index(current: Option<usize>, len: usize, key: &str) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match key {
        "home" => 0,
        "end" => len - 1,
        "down" => current.map_or(0, |index| (index + 1) % len),
        "up" => current.map_or(len - 1, |index| (index + len - 1) % len),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::next_index;

    #[test]
    fn les_fleches_bouclent_et_les_bouts_se_joignent() {
        assert_eq!(next_index(Some(0), 3, "down"), Some(1));
        assert_eq!(next_index(Some(2), 3, "down"), Some(0), "le bas boucle");
        assert_eq!(next_index(Some(0), 3, "up"), Some(2), "le haut boucle");
        assert_eq!(next_index(None, 3, "down"), Some(0));
        assert_eq!(next_index(Some(1), 3, "home"), Some(0));
        assert_eq!(next_index(Some(1), 3, "end"), Some(2));
        assert_eq!(next_index(Some(1), 3, "enter"), None);
        assert_eq!(next_index(None, 0, "down"), None);
    }
}
