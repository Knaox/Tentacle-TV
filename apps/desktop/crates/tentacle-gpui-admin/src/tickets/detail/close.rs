//! Les deux gestes de FIN d'un ticket dans sa fiche : l'auteur le FERME en disant pourquoi
//! (`TicketCloseForm` : motif obligatoire, envoyé dans le fil, les administrateurs prévenus) ;
//! l'administration le SUPPRIME (`TicketDeleteButton` : la corbeille, confirmée).
use gpui::{
    App, Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::CommunityIntent;
use tentacle_gpui_kit::components::{Button, ButtonVariant, ConfirmSpec, TextArea, confirm_dialog, modal};
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use super::TicketDetail;
use crate::sheet;

impl TicketDetail {
    fn send_close(&mut self, cx: &mut Context<Self>) {
        let reason = self.reason.read(cx).value().trim().to_owned();
        if reason.is_empty() || self.sending {
            return;
        }
        self.close_failed = false;
        let client = engine::client(cx);
        let id = self.id.clone();
        self.sending = true;
        cx.spawn(async move |sheet, cx| {
            let ok = client.ask(CommunityIntent::TicketClose { id, reason }).await.is_ok();
            let _ = sheet.update(cx, |sheet, cx| {
                sheet.sending = false;
                sheet.close_failed = !ok;
                if ok {
                    sheet.closing = false;
                }
                super::super::live::changed(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// « Fermer le ticket » (côté auteur), puis le motif.
    pub(super) fn close_form(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        if !self.closing {
            return div()
                .border_t_1()
                .border_color(p.border_subtle)
                .px(px(20.0))
                .py(px(12.0))
                .child(
                    div()
                        .id("ticket-close-open")
                        .flex()
                        .h(px(32.0))
                        .px(px(12.0))
                        .ml(px(-12.0))
                        .items_center()
                        .rounded(theme::RADIUS_PILL)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_secondary)
                        .cursor_pointer()
                        .hover(|style| style.text_color(theme::palette().status_error_fg))
                        .child(t!("tickets:closeTicket"))
                        .on_click(cx.listener(|sheet, _, _, cx| {
                            sheet.closing = true;
                            cx.notify();
                        })),
                );
        }
        let empty = self.reason.read(cx).value().trim().is_empty();
        div()
            .border_t_1()
            .border_color(p.border_subtle)
            .bg(p.surface_2)
            .px(px(20.0))
            .py(px(16.0))
            .child(
                div()
                    .mb(px(6.0))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(t!("tickets:closeReasonLabel")),
            )
            .child(TextArea::new(&self.reason))
            .when(self.close_failed, |form| {
                form.child(
                    div()
                        .mt(px(8.0))
                        .text_size(px(12.0))
                        .text_color(p.status_error_fg)
                        .child(t!("tickets:closeFailed")),
                )
            })
            .child(
                div()
                    .mt(px(8.0))
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("ticket-close-cancel", t!("common:cancel"))
                            .variant(ButtonVariant::Ghost)
                            .on_click(cx.listener(|sheet, _, _, cx| {
                                sheet.closing = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new(
                            "ticket-close-confirm",
                            if self.sending {
                                t!("common:sending")
                            } else {
                                t!("tickets:closeConfirm")
                            },
                        )
                        .variant(ButtonVariant::Danger)
                        .disabled(empty || self.sending)
                        .on_click(cx.listener(|sheet, _, _, cx| sheet.send_close(cx))),
                    ),
            )
    }

    /// La corbeille de l'en-tête (administration) : supprime CE ticket, confirmé.
    pub(super) fn delete_button(&self) -> impl gpui::IntoElement {
        let p = theme::palette();
        let id = self.id.clone();
        div()
            .id("ticket-delete")
            .size(px(32.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .hover(|style| style.bg(theme::palette().status_error_bg))
            .tooltip(tentacle_gpui_kit::components::tip(t!(
                "tickets:deleteTicket",
                count = 1
            )))
            .child(icon(Icon::Trash, px(16.0), p.text_secondary))
            .on_click(move |_, _, cx: &mut App| confirm_delete(id.clone(), cx))
    }
}

fn confirm_delete(id: String, cx: &mut App) {
    let spec = ConfirmSpec {
        title: t!("tickets:deleteConfirmTitle", count = 1).into(),
        message: t!("tickets:deleteConfirmBody").into(),
        confirm: t!("tickets:deleteTicket", count = 1).into(),
        cancel: t!("common:cancel").into(),
        danger: true,
    };
    confirm_dialog(cx, spec, move |dialog, _, cx| {
        let _ = dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx));
        let (client, ids) = (engine::client(cx), vec![id.clone()]);
        cx.spawn(async move |cx| {
            let ok = client.ask(CommunityIntent::TicketsDelete { ids }).await.is_ok();
            cx.update(|cx| {
                modal::close(cx);
                if ok {
                    sheet::close(cx);
                } else {
                    tentacle_gpui_kit::components::toast::failed(cx, t!("tickets:deleteFailed"));
                }
                super::super::live::changed(cx);
            });
        })
        .detach();
    });
}
