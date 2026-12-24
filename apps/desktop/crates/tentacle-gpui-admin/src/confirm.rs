//! La confirmation d'un geste qui ne se défait pas (`ConfirmDialog.tsx`) : la modale du kit, le
//! titre, la phrase, « Annuler » et le geste en rouge.
use gpui::{App, Context, IntoElement, ParentElement, Render, Styled, Window, div};
use tentacle_gpui_kit::components::{Button, ButtonVariant, dialog, modal};
use tentacle_gpui_kit::t;

/// Sa largeur, celle que donnent ses appelants.
const WIDTH: f32 = 400.0;

pub struct Confirm {
    pub title: String,
    pub body: String,
    pub confirm: String,
    pub on_confirm: Box<dyn Fn(&mut App)>,
}

impl Render for Confirm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel = Button::new("confirm-cancel", t!("common:cancel"))
            .variant(ButtonVariant::Soft)
            .on_click(|_, _, cx| modal::close(cx));
        let confirm = Button::new("confirm-ok", self.confirm.clone())
            .variant(ButtonVariant::Danger)
            .on_click(cx.listener(|confirm, _, _, cx| {
                modal::close(cx);
                (confirm.on_confirm)(cx);
            }));
        div()
            .p(dialog::PAD)
            .child(dialog::title(self.title.clone(), WIDTH))
            .child(dialog::text(self.body.clone()))
            .child(dialog::foot().child(cancel).child(confirm))
    }
}
