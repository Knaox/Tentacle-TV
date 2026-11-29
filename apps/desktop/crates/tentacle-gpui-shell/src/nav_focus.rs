//! Le CLAVIER du menu du compte (`useMenuKeyboard.ts`) : à l'ouverture, le focus entre sur la
//! première entrée (« Changer de profil » en tête, s'il est là) ; ↑ ↓ bouclent, Début / Fin vont aux
//! bouts ; Échap ferme (`DismissMenu`) et le focus revient au rond du compte. La ligne atteinte au
//! clavier se voit comme survolée (`focus-visible:bg-fill-subtle`).
use gpui::{App, FocusHandle, KeyDownEvent, Window};
use tentacle_gpui_kit::focus::{MenuFocus, menu_keys};

/// Assez de place pour le menu le plus long (identité, compte, appareil, pied).
const ROWS: usize = 16;

pub struct NavFocus {
    /// Les focus des lignes du menu ouvert (réservoir).
    pub rows: MenuFocus,
    /// Le focus du rond du compte : le menu fermé au clavier le lui rend.
    pub avatar: FocusHandle,
    entering: bool,
    shown: Vec<FocusHandle>,
}

impl NavFocus {
    pub fn new(cx: &mut App) -> Self {
        Self {
            rows: MenuFocus::new(ROWS, cx),
            avatar: cx.focus_handle().tab_stop(true),
            entering: false,
            shown: Vec::new(),
        }
    }

    /// Le menu du compte s'ouvre : son focus entrera à la première image.
    pub fn opened(&mut self) {
        self.entering = true;
    }

    /// Après la construction du menu (`rows` distribués) : le focus y entre, ou en revient s'il
    /// s'est fermé alors que le focus y était. La touche qui parcourt ses lignes, s'il est ouvert.
    pub fn settle(
        &mut self,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static> {
        if !open {
            self.entering = false;
            if self.shown.iter().any(|row| row.is_focused(window)) {
                window.focus(&self.avatar, cx);
            }
            self.shown.clear();
            return None;
        }
        self.shown = self.rows.taken();
        if self.entering
            && let Some(first) = self.shown.first()
        {
            self.entering = false;
            window.focus(first, cx);
        }
        Some(menu_keys(self.shown.clone()))
    }
}
