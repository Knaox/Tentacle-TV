//! Un mot de passe et son œil (`PasswordField` du web) : la saisie masquée, le bouton qui la
//! montre. La vue garde un `Secret` par champ et dit où il est (`field`).
use gpui::{App, Context, Entity, SharedString, Window, prelude::*};
use tentacle_gpui_kit::Icon;
use tentacle_gpui_kit::components::{IconButton, InputState};

pub struct Secret {
    pub state: Entity<InputState>,
    visible: bool,
}

impl Secret {
    pub fn new<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> Self {
        Self {
            state: cx.new(|cx| InputState::new(window, cx).masked(true)),
            visible: false,
        }
    }

    /// Le même, avec son texte indicatif (champs de connexion, I-15).
    pub fn with_placeholder<V: 'static>(
        placeholder: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Self {
        let placeholder = placeholder.into();
        Self {
            state: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder(placeholder)),
            visible: false,
        }
    }

    pub fn value(&self, cx: &App) -> String {
        self.state.read(cx).value().to_string()
    }

    /// Le bouton afficher / masquer (`.icon-btn`, 40 de côté) de CE champ.
    pub fn eye<V: 'static>(
        &self,
        id: &'static str,
        field: fn(&mut V) -> &mut Secret,
        cx: &mut Context<V>,
    ) -> IconButton {
        let glyph = if self.visible { Icon::EyeSlash } else { Icon::Eye };
        IconButton::new(id, glyph).on_click(cx.listener(move |view, _, window, cx| {
            let secret = field(view);
            secret.visible = !secret.visible;
            let (masked, state) = (!secret.visible, secret.state.clone());
            state.update(cx, |state, cx| state.set_masked(masked, window, cx));
            cx.notify();
        }))
    }
}
