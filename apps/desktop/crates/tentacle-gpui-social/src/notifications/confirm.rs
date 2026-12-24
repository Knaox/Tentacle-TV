//! La confirmation « Tout supprimer » (`ConfirmDeleteModal.tsx`) : la modale du kit, 400 de large,
//! le titre, la phrase, « Annuler » et « Confirmer » (danger). Ouverte depuis le panneau : un clic
//! dedans ne le referme pas (`data-floating-keep`).
use gpui::{AppContext, Context, IntoElement, ParentElement, Render, Styled, WeakEntity, Window, div};
use tentacle_gpui_kit::components::{Button, ButtonVariant, dialog, modal};
use tentacle_gpui_kit::t;

use super::Bell;

/// La fenêtre.
const WIDTH: f32 = 400.0;

struct ConfirmDeleteAll {
    bell: WeakEntity<Bell>,
}

pub fn open(bell: &mut Bell, cx: &mut Context<Bell>) {
    bell.confirm_all = true;
    let weak = cx.entity().downgrade();
    modal::open(cx, WIDTH, move |_, cx| {
        cx.new(|_| ConfirmDeleteAll { bell: weak }).into()
    });
}

/// La modale se ferme (bouton, Échap, voile) : le panneau se remet à écouter les clics dehors.
fn settle(bell: &WeakEntity<Bell>, confirmed: bool, cx: &mut gpui::App) {
    modal::close(cx);
    let _ = bell.update(cx, |bell, cx| {
        bell.confirm_all = false;
        if confirmed {
            bell.delete_all(cx);
        }
    });
}

impl Render for ConfirmDeleteAll {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cancel = self.bell.clone();
        let confirm = self.bell.clone();
        let cancel = Button::new("notif-confirm-cancel", t!("notifications:cancel"))
            .variant(ButtonVariant::Soft)
            .on_click(move |_, _, cx| settle(&cancel, false, cx));
        let confirm = Button::new("notif-confirm-ok", t!("notifications:confirm"))
            .variant(ButtonVariant::Danger)
            .on_click(move |_, _, cx| settle(&confirm, true, cx));
        div()
            .p(dialog::PAD)
            .child(dialog::title(t!("notifications:deleteAll"), WIDTH))
            .child(dialog::text(t!("notifications:confirmDeleteAll")))
            .child(dialog::foot().child(cancel).child(confirm))
    }
}
