//! Le dialogue de CONFIRMATION (`components/ui/ConfirmDialog.tsx`), sur la modale du kit : le titre
//! à l'étroite des affiches, le message, puis, calés à droite (`dialog.rs`) : « Annuler » (`btn-soft`) et l'action (`btn-solid`, ou `btn-danger` pour un geste qui
//! détruit). Pendant l'action (`set_pending`), les deux boutons sont désactivés. Échap et le voile
//! annulent (la modale) ; ENTRÉE confirme (`modal::open_with_primary`, I-21).
//!
//! ```ignore
//! components::confirm_dialog(cx, ConfirmSpec { title, message, confirm, cancel, danger: true },
//!     |dialog, window, cx| {
//!         dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
//!         // … le geste, puis `modal::close(cx)` à la réponse.
//!     });
//! ```
use std::rc::Rc;

use gpui::{App, Context, IntoElement, Render, SharedString, WeakEntity, Window, div, prelude::*};

use super::{Button, ButtonVariant, dialog, modal};

const WIDTH: f32 = 420.0;

/// Ce que dit le dialogue.
pub struct ConfirmSpec {
    pub title: SharedString,
    pub message: SharedString,
    pub confirm: SharedString,
    pub cancel: SharedString,
    /// Une action qui détruit : le bouton rouge.
    pub danger: bool,
}

type OnConfirm = Rc<dyn Fn(&WeakEntity<ConfirmDialog>, &mut Window, &mut App)>;

pub struct ConfirmDialog {
    spec: ConfirmSpec,
    pending: bool,
    on_confirm: OnConfirm,
}

impl ConfirmDialog {
    /// L'action est en cours : les boutons attendent.
    pub fn set_pending(&mut self, pending: bool, cx: &mut Context<Self>) {
        self.pending = pending;
        cx.notify();
    }
}

/// Ouvre le dialogue ; `on_confirm` reçoit le dialogue (pour `set_pending`) — à lui de fermer la
/// modale (`modal::close`) quand le geste a réussi.
pub fn confirm_dialog(
    cx: &mut App,
    spec: ConfirmSpec,
    on_confirm: impl Fn(&WeakEntity<ConfirmDialog>, &mut Window, &mut App) + 'static,
) {
    let on_confirm: OnConfirm = Rc::new(on_confirm);
    // Entrée confirme, comme un clic sur l'action — jamais pendant qu'elle est en cours (I-21).
    modal::open_with_primary(cx, WIDTH, move |_, cx| {
        let dialog = cx.new(|_| ConfirmDialog {
            spec,
            pending: false,
            on_confirm: on_confirm.clone(),
        });
        let me = dialog.downgrade();
        let primary: modal::Primary = Rc::new(move |window, cx| {
            if me.upgrade().is_some_and(|dialog| !dialog.read(cx).pending) {
                on_confirm(&me, window, cx);
            }
        });
        (dialog.into(), primary)
    });
}

impl Render for ConfirmDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.weak_entity();
        let on_confirm = self.on_confirm.clone();
        let cancel = Button::new("confirm-cancel", self.spec.cancel.clone())
            .variant(ButtonVariant::Soft)
            .disabled(self.pending)
            .on_click(|_, _, cx| modal::close(cx));
        let confirm = Button::new("confirm-action", self.spec.confirm.clone())
            .variant(if self.spec.danger {
                ButtonVariant::Danger
            } else {
                ButtonVariant::Solid
            })
            .disabled(self.pending)
            .on_click(move |_, window, cx| on_confirm(&me, window, cx));
        div()
            .p(dialog::PAD)
            .child(dialog::title(self.spec.title.clone(), WIDTH))
            .child(dialog::text(self.spec.message.clone()))
            .child(dialog::foot().child(cancel).child(confirm))
    }
}
