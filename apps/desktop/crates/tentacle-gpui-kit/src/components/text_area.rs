//! La ZONE DE TEXTE (`.fld textarea`) : l'habit du champ (`field.rs`), 14 × 16 de marge, 16 / 1,45.
//! La mécanique est celle de `gpui-base`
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
        let shadows = super::field::outline(super::FieldLook::theme(), focused, self.invalid);
        div()
            .flex()
            .flex_col()
            .gap(px(7.0))
            .children(self.label.map(super::field::caption))
            .child(
                div()
                    .w_full()
                    .px(px(16.0))
                    .py(px(14.0))
                    .rounded(super::field::RADIUS)
                    .bg(p.fill_medium)
                    .shadow(shadows)
                    .text_size(px(16.0))
                    .line_height(px(16.0 * 1.45))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_primary)
                    .child(Textarea::new(&self.state)),
            )
    }
}
