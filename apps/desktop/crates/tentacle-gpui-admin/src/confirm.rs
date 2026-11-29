//! La confirmation d'un geste qui ne se défait pas (`ConfirmDialog.tsx`) : la modale du kit, le
//! titre, la phrase, « Annuler » et le geste en rouge.
use gpui::{App, Context, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal};
use tentacle_gpui_kit::{t, theme};

pub struct Confirm {
    pub title: String,
    pub body: String,
    pub confirm: String,
    pub on_confirm: Box<dyn Fn(&mut App)>,
}

impl Render for Confirm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        div()
            .p(px(24.0))
            .child(
                div()
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(self.title.clone()),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(self.body.clone()),
            )
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .justify_end()
                    .gap(px(12.0))
                    .child(
                        Button::new("confirm-cancel", t!("common:cancel"))
                            .variant(ButtonVariant::Ghost)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new("confirm-ok", self.confirm.clone())
                            .variant(ButtonVariant::Danger)
                            .on_click(cx.listener(|confirm, _, _, cx| {
                                modal::close(cx);
                                (confirm.on_confirm)(cx);
                            })),
                    ),
            )
    }
}
