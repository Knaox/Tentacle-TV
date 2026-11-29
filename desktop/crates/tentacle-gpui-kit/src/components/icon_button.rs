//! Le BOUTON D'ICÔNE — `.icon-btn` de `buttons.css` : un carré en pilule, l'habit fantôme, l'encre
//! secondaire (l'accent quand il est ALLUMÉ : `aria-pressed`). Socle commun : `button.rs`.
use gpui::{App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Styled, Window, px};

use super::button::{ButtonSize, ButtonVariant, Click, composed, keyboard, shell};
use crate::theme;
use crate::{Icon, icon};

/// Un bouton d'icône (`.icon-btn`) : un carré en pilule ; `on` = l'état allumé (`aria-pressed`).
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: Icon,
    size: ButtonSize,
    on: bool,
    disabled: bool,
    on_click: Option<Click>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: Icon) -> Self {
        Self {
            id: id.into(),
            icon,
            size: ButtonSize::default(),
            on: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let m = self.size.metrics();
        let p = theme::palette();
        let ink = if self.on { p.accent } else { p.text_secondary };
        let behind = p.surface_0;
        let ink = if self.disabled { composed(ink, behind) } else { ink };
        let key = self.id.clone();
        let button = shell(
            self.id,
            ButtonVariant::Ghost,
            m.height,
            self.disabled,
            behind,
            self.on_click,
        )
        .w(px(m.height))
        .child(icon(self.icon, px(m.icon), ink));
        keyboard(button, key, self.disabled, window, cx)
    }
}
