//! La FICHE d'un ticket (`TicketDetailSheet.tsx`) dans la feuille latérale : le sujet et son statut,
//! la catégorie, la date, l'auteur (administration), le titre concerné ; le statut à changer
//! (administration) ; le fil des messages ; la réponse, ou « Ticket fermé ».
use gpui::{
    App, AppContext, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_client::{Client, CommunityAnswer, CommunityIntent, Refused, TicketView};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Segmented, TextArea, TextAreaState, toast};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, engine, i18n, icon, t};

use crate::sheet;

mod chip;
mod close;
use chip::{message_card, status_chip};

const STATUSES: [(&str, &str); 4] = [
    ("open", "tickets:statusOpen"),
    ("in_progress", "tickets:statusInProgress"),
    ("resolved", "tickets:statusResolved"),
    ("closed", "tickets:statusClosed"),
];

pub struct TicketDetail {
    id: String,
    all: bool,
    ticket: Resource<TicketView>,
    reply: Entity<TextAreaState>,
    sending: bool,
    /// « Fermer le ticket » ouvert (côté auteur), son motif, son échec.
    closing: bool,
    reason: Entity<TextAreaState>,
    close_failed: bool,
    _live: Vec<gpui::Subscription>,
}

pub fn open(id: String, all: bool, window: &mut Window, cx: &mut App) {
    let view = cx.new(|cx| TicketDetail::new(id, all, window, cx));
    sheet::open(view.into(), cx);
}

async fn load(client: Client, id: String) -> Result<TicketView, Refused> {
    match client.ask(CommunityIntent::TicketDetail { id }).await? {
        CommunityAnswer::TicketDetail(view) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

impl TicketDetail {
    fn new(id: String, all: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let reply = cx.new(|cx| {
            TextAreaState::new(window, cx)
                .placeholder(t!("tickets:replyPlaceholder"))
                .auto_grow(3, 8)
        });
        let wanted = id.clone();
        Self {
            id,
            all,
            ticket: Resource::load(cx, |sheet| &mut sheet.ticket, move |client| load(client, wanted)),
            reply,
            sending: false,
            closing: false,
            reason: cx.new(|cx| {
                TextAreaState::new(window, cx)
                    .placeholder(t!("tickets:closeReasonPlaceholder"))
                    .auto_grow(3, 6)
            }),
            close_failed: false,
            // Un geste ici, sur le tableau, ou un ticket qui bouge sur le serveur : la fiche relit.
            _live: super::live::observe(cx, Self::reload),
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let id = self.id.clone();
        self.ticket
            .reload(cx, |sheet| &mut sheet.ticket, move |client| load(client, id));
    }

    fn act(&mut self, intent: CommunityIntent, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        self.sending = true;
        cx.spawn(async move |sheet, cx| {
            let ok = client.ask(intent).await.is_ok();
            let _ = sheet.update(cx, |sheet, cx| {
                sheet.sending = false;
                if !ok {
                    toast::failed(cx, t!("tickets:statusUpdateFailed"));
                }
                // Le tableau derrière et cette fiche relisent (`onSettled`).
                super::live::changed(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.reply.read(cx).value().trim().to_owned();
        if body.is_empty() || self.sending {
            return;
        }
        self.reply.update(cx, |state, cx| state.set_value("", window, cx));
        self.act(
            CommunityIntent::TicketReply {
                id: self.id.clone(),
                body,
            },
            cx,
        );
    }
}

impl Render for TicketDetail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let close = div()
            .id("ticket-sheet-close")
            .size(px(32.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .hover(|style| style.bg(theme::palette().fill_subtle))
            .child(icon(Icon::X, px(16.0), p.text_secondary))
            .on_click(|_, _, cx: &mut App| sheet::close(cx));
        let ticket = match self.ticket.state() {
            Loadable::Ready(view) => Some(view.clone()),
            _ => None,
        };
        let mut head = div().min_w_0().flex_1();
        if let Some(view) = &ticket {
            let ticket = &view.ticket;
            let mut meta = format!(
                "{} — {}",
                i18n::tr(view.category_label_key),
                ticket.created_at.get(..10).unwrap_or("")
            );
            if self.all {
                meta.push_str(&format!(" — {}", t!("tickets:by", username = ticket.username.clone())));
            }
            head = head
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_scale(theme::title_at(theme::TitleSize::D3, px(1440.0)))
                                .text_color(p.text_primary)
                                .child(ticket.subject.clone()),
                        )
                        .child(status_chip(&ticket.status, view.status_label_key)),
                )
                .child(
                    div()
                        .mt(px(4.0))
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(meta),
                )
                .children(
                    ticket
                        .media_item_name
                        .clone()
                        .map(|name| div().mt(px(4.0)).text_size(px(12.0)).text_color(p.accent).child(name)),
                );
        }
        let mut body = div()
            .id("ticket-thread")
            .flex_1()
            .overflow_y_scroll()
            .px(px(20.0))
            .py(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0));
        match (&ticket, self.ticket.state()) {
            (Some(view), _) => {
                for message in view.ticket.messages.iter().flatten() {
                    body = body.child(message_card(message));
                }
            }
            (None, Loadable::Failed(_)) => {
                body = body.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(t!("tickets:ticketNotFound")),
                )
            }
            _ => {}
        }
        let mut sheet_view = div().size_full().flex().flex_col().child(
            div()
                .flex()
                .items_start()
                .gap(px(12.0))
                .border_b_1()
                .border_color(p.border_subtle)
                .px(px(20.0))
                .py(px(16.0))
                .child(head)
                .when(self.all && ticket.is_some(), |row| row.child(self.delete_button()))
                .child(close),
        );
        if let (true, Some(view)) = (self.all, &ticket) {
            // Le statut (`ctl-segmented` du kit) : ouvert, en cours, résolu, fermé.
            let mut statuses = Segmented::new("ticket-status").selected(view.ticket.status.clone());
            for (status, label) in STATUSES {
                statuses = statuses.option(status, i18n::tr(label));
            }
            let (id, weak) = (self.id.clone(), cx.entity().downgrade());
            let statuses = statuses.on_select(move |status, _, cx| {
                let intent = CommunityIntent::TicketStatus {
                    id: id.clone(),
                    status: status.to_owned(),
                };
                let _ = weak.update(cx, |sheet, cx| sheet.act(intent, cx));
            });
            sheet_view = sheet_view.child(
                div()
                    .border_b_1()
                    .border_color(p.border_subtle)
                    .px(px(20.0))
                    .py(px(12.0))
                    .flex()
                    .child(statuses),
            );
        }
        sheet_view = sheet_view.child(body);
        if let Some(view) = &ticket {
            sheet_view = if view.ticket.status == "closed" {
                sheet_view.child(
                    div()
                        .border_t_1()
                        .border_color(p.border_subtle)
                        .px(px(20.0))
                        .py(px(16.0))
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(t!("tickets:ticketClosed")),
                )
            } else {
                sheet_view
                    .child(
                        div()
                            .border_t_1()
                            .border_color(p.border_subtle)
                            .p(px(20.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextArea::new(&self.reply))
                            .child(
                                div().flex().justify_end().child(
                                    Button::new(
                                        "ticket-reply-send",
                                        if self.sending {
                                            t!("common:sending")
                                        } else {
                                            t!("common:send")
                                        },
                                    )
                                    .variant(ButtonVariant::Solid)
                                    .disabled(self.sending)
                                    .on_click(cx.listener(|sheet, _, window, cx| sheet.send(window, cx))),
                                ),
                            ),
                    )
                    // L'auteur seul ferme son ticket (`scope === "mine"`).
                    .when(!self.all, |sheet_view| sheet_view.child(self.close_form(cx)))
            };
        }
        sheet_view
    }
}
