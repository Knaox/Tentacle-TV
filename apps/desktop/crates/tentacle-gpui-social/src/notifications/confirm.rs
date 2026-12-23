//! La confirmation « Tout supprimer » (`ConfirmDeleteModal.tsx`) : la modale du kit, 400 de large,
//! le titre, la phrase, « Annuler » et « Confirmer » (danger). Ouverte depuis le panneau : un clic
//! dedans ne le referme pas (`data-floating-keep`).
use gpui::{AppContext, Context, IntoElement, ParentElement, Render, Styled, WeakEntity, Window, div, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, modal, title};
use tentacle_gpui_kit::{t, theme};

use super::Bell;

struct ConfirmDeleteAll {
    bell: WeakEntity<Bell>,
}

pub fn open(bell: &mut Bell, cx: &mut Context<Bell>) {
    bell.confirm_all = true;
    let weak = cx.entity().downgrade();
    modal::open(cx, 400.0, move |_, cx| {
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
        div()
            .p(px(26.0))
            .child(title(t!("notifications:deleteAll"), TitleSize::D2).max_width(px(348.0)))
            .child(
                div()
                    .mt(px(10.0))
                    .text_size(px(15.0))
                    .line_height(px(22.0))
                    .text_color(theme::palette().text_secondary)
                    .child(t!("notifications:confirmDeleteAll")),
            )
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .justify_end()
                    .gap(px(12.0))
                    .child(
                        Button::new("notif-confirm-cancel", t!("notifications:cancel"))
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_, _, cx| settle(&cancel, false, cx)),
                    )
                    .child(
                        Button::new("notif-confirm-ok", t!("notifications:confirm"))
                            .variant(ButtonVariant::Danger)
                            .on_click(move |_, _, cx| settle(&confirm, true, cx)),
                    ),
            )
    }
}
