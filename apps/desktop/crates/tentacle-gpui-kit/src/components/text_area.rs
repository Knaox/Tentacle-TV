//! La ZONE DE TEXTE commune (`textarea.field` de `theme/overlays.css`) : l'habit du champ (rayon
//! md, `--fill-subtle`, liseré `--border-subtle` ; focus : liseré d'accent de 1,5 et halo à 0,22 ;
//! invalide : liseré d'erreur), 10 × 14 de marge, 14 / 1,45. La mécanique est celle de `gpui-base`
//! (IME, sélection, annulation) ; la hauteur suit le texte entre deux bornes (`auto_grow`).
//!
//! ```ignore
//! let message = cx.new(|cx| TextAreaState::new(window, cx).placeholder(t!("tickets:message")).auto_grow(4, 12));
//! TextArea::new(&message).label(t!("tickets:messageLabel")).invalid(self.empty)
//! ```
//! Entrée va à la ligne ; `InputEvent::PressEnter { secondary: true, .. }` (⌘ Entrée) peut envoyer.
use gpui::{App, Entity, Focusable, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px};
use gpui_base::input::Textarea;
pub use gpui_base::input::TextareaState as TextAreaState;

use crate::theme::{self, WEIGHT_MEDIUM};

#[derive(IntoElement)]
pub struct TextArea {
    state: Entity<TextAreaState>,
    label: Option<SharedString>,
    invalid: bool,
}

impl TextArea {
    pub fn new(state: &Entity<TextAreaState>) -> Self {
        Self {
            state: state.clone(),
            label: None,
            invalid: false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl RenderOnce for TextArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        // Les encres du thème, comme `Field` : sans elles, le curseur était noir sur le fond sombre.
        let style = super::field::ink_style(p.text_primary);
        self.state.update(cx, |state, _| state.set_editor_style(style));
        let focused = self.state.read(cx).focus_handle(cx).contains_focused(window, cx);
        let (edge, width) = if self.invalid {
            (p.status_error, 1.5)
        } else if focused {
            (p.accent, 1.5)
        } else {
            (p.border_subtle, 1.0)
        };
        let mut shadows = vec![theme::ShadowLayer {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: width,
            color: edge,
            inset: true,
        }];
        if focused && !self.invalid {
            shadows.push(theme::ShadowLayer {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: 3.0,
                color: gpui::Rgba { a: 0.22, ..p.accent },
                inset: false,
            });
        }
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .children(self.label.map(|label| {
                div()
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .child(label)
            }))
            .child(
                div()
                    .w_full()
                    .px(px(14.0))
                    .py(px(10.0))
                    .rounded(theme::RADIUS_MD)
                    .bg(p.fill_subtle)
                    .shadow(theme::box_shadow(&shadows))
                    .text_size(px(14.0))
                    .line_height(px(14.0 * 1.45))
                    .text_color(p.text_primary)
                    .child(Textarea::new(&self.state)),
            )
    }
}
