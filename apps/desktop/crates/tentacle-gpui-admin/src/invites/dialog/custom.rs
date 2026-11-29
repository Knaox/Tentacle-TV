//! « Autre » de « Nouvelle invitation » (`InviteForm.tsx`) : la saisie libre du nombre de personnes
//! (128 de large, « 1 – 100 »), de la durée (96) et de son unité (heures ou jours, 128). L'erreur
//! que le moteur rend (`admin.inviteDraft`) se dit sous le champ dès qu'il a du contenu, ou après
//! un envoi refusé.
use gpui::{Context, Div, ParentElement, Styled, div, px};
use tentacle_gpui_kit::components::{Field, Select};
use tentacle_gpui_kit::{t, theme};

use super::NewInvite;

/// `ERROR` : `mt-1.5 text-xs text-status-error-fg`.
fn error(text: String) -> Div {
    div()
        .mt(px(6.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(theme::palette().status_error_fg)
        .child(text)
}

impl NewInvite {
    /// L'erreur d'une saisie libre se montre-t-elle ? (Du contenu, ou un envoi déjà tenté.)
    fn shows(&self, typed: &str) -> bool {
        self.submitted || !typed.trim().is_empty()
    }

    /// Le champ du nombre de personnes, sous les pastilles, quand « Autre » est choisi.
    pub(super) fn custom_uses_field(&self) -> Option<Div> {
        if self.draft.uses.is_some() {
            return None;
        }
        let failed = self.result.get().is_some_and(|result| result.uses_error) && self.shows(&self.draft.custom_uses);
        Some(
            div()
                .child(
                    div()
                        .mt(px(8.0))
                        .w(px(128.0))
                        .child(Field::new(&self.custom_uses).invalid(failed)),
                )
                .children(failed.then(|| error(t!("adminInvites:errorUses")))),
        )
    }

    /// Le champ de la durée et son unité, quand « Autre » est choisi.
    pub(super) fn custom_expiry_field(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.draft.expiry_hours.is_some() {
            return None;
        }
        let said = self
            .result
            .get()
            .and_then(|result| result.expiry_error.as_deref())
            .filter(|_| self.shows(&self.draft.custom_expiry))
            .map(|kind| {
                t!(if kind == "tooLong" {
                    "adminInvites:errorExpiryTooLong"
                } else {
                    "adminInvites:errorExpiry"
                })
            });
        let dialog = cx.entity().downgrade();
        let unit = Select::new(
            "invite-custom-unit",
            if self.draft.custom_in_days { "days" } else { "hours" },
        )
        .option("hours", t!("adminInvites:unitHours"))
        .option("days", t!("adminInvites:unitDays"))
        .on_select(move |key, _, cx| {
            let days = key == "days";
            dialog
                .update(cx, |dialog, cx| {
                    dialog.draft.custom_in_days = days;
                    dialog.redraft(cx);
                })
                .ok();
        });
        Some(
            div()
                .child(
                    div()
                        .mt(px(8.0))
                        .flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(96.0))
                                .child(Field::new(&self.custom_expiry).invalid(said.is_some())),
                        )
                        .child(div().w(px(128.0)).child(unit)),
                )
                .children(said.map(error)),
        )
    }
}
