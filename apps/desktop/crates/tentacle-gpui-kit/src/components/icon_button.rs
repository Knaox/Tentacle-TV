//! Le BOUTON ROND (`.btn.r`) : une icône seule. Sans fond d'office ; `variant` lui donne celui d'un
//! bouton simple, sur image, blanc ou gris sur vidéo. ALLUMÉ, son icône prend la couleur vive.
//! Socle commun : `button.rs`.
use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    prelude::FluentBuilder as _, px,
};

use super::button::{ButtonSize, ButtonVariant, Click, composed, keyboard, shell};
use super::button_colors::dressed;
use super::tooltip::Titled;
use crate::motion::gesture::{Gesture, played};
use crate::theme;
use crate::{Icon, icon};

/// Un bouton rond ; `on` = l'état allumé.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: Icon,
    size: ButtonSize,
    variant: ButtonVariant,
    on: bool,
    disabled: bool,
    /// La bulle du `title=` de la référence (H-6).
    title: Option<SharedString>,
    /// Ce qui se joue au clic qui l'allume.
    gesture: Option<Gesture>,
    on_click: Option<Click>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: Icon) -> Self {
        Self {
            id: id.into(),
            icon,
            size: ButtonSize::default(),
            variant: ButtonVariant::Ghost,
            on: false,
            disabled: false,
            title: None,
            gesture: None,
            on_click: None,
        }
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// L'habit du rond (`Ghost` d'office : sans fond).
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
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

    /// La bulle au survol (`title=` de la référence ; une icône seule a presque toujours la sienne).
    pub fn title(mut self, text: impl Into<SharedString>) -> Self {
        self.title = Some(text.into());
        self
    }

    /// Ce qui se joue au clic qui l'allume (`motion::gesture`).
    pub fn gesture(mut self, gesture: Gesture) -> Self {
        self.gesture = Some(gesture);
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
        let behind = p.surface_0;
        let rest = dressed(self.variant, false, behind).2;
        // Sur le blanc et sur le dégradé, l'état se lit au dessin de l'icône, pas à sa couleur.
        let keeps = matches!(
            self.variant,
            ButtonVariant::White | ButtonVariant::Play | ButtonVariant::Solid
        );
        let ink = if self.on && !keeps { p.accent } else { rest };
        let ink = if self.disabled { composed(ink, behind) } else { ink };
        let key = self.id.clone();
        let glyph = icon(self.icon, px(m.icon), ink).relative();
        let (glyph, on_click) = match self.gesture {
            Some(gesture) => window.with_id(key.clone(), |window| {
                let played = played(gesture, self.on, glyph, (m.icon, p.accent), window, cx);
                let act = self.on_click.map(|act| -> Click {
                    Box::new(move |event, window, cx| {
                        (played.arm)();
                        act(event, window, cx);
                    })
                });
                (played.icon, act)
            }),
            None => (glyph.into_any_element(), self.on_click),
        };
        let button = shell(self.id, self.variant, m.height, self.disabled, behind, on_click)
            .w(px(m.height))
            .child(glyph)
            .when_some(self.title, |button, text| button.title(text));
        keyboard(button, key, self.disabled, window, cx)
    }
}
