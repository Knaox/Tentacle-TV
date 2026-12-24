//! La confirmation d'un geste qui ne se défait pas (`ConfirmDialog.tsx`) : la modale du kit, le
//! titre, la phrase, « Annuler » et le geste en rouge.
use gpui::{App, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, modal, title};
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
                title(self.title.clone(), TitleSize::D3)
                    .max_width(px(340.0))
                    .lines(3)
                    .color(p.text_primary),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(15.0))
                    .line_height(px(22.0))
                    .text_color(p.text_secondary)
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
