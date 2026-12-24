//! « Nouveau ticket » (`NewTicketSheet.tsx`) dans la feuille latérale : le sujet, la catégorie
//! (Général, Bug, Fonctionnalité, Compte), le message, « Créer le ticket » ; créé, sa fiche s'ouvre.
//! La catégorie est le SÉLECTEUR du kit, le message sa ZONE DE TEXTE (4 à 10 lignes).
//! Pas encore : « Média concerné » (recherche de titres) (`rapport.md`).
use gpui::{
    AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, WeakEntity, Window, div, px,
};
use tentacle_client::{Client, CommunityAnswer, CommunityIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, InputState, Select, TextArea, TextAreaState, toast};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, engine, i18n, icon, t};

use super::TicketsBoard;
use crate::sheet;

pub(crate) const CATEGORIES: [(&str, &str); 4] = [
    ("general", "tickets:categoryGeneral"),
    ("bug", "tickets:categoryBug"),
    ("feature", "tickets:categoryFeature"),
    ("account", "tickets:categoryAccount"),
];

pub struct NewTicket {
    board: WeakEntity<TicketsBoard>,
    subject: Entity<InputState>,
    body: Entity<TextAreaState>,
    category: &'static str,
    pending: bool,
}

pub fn open(board: WeakEntity<TicketsBoard>, window: &mut Window, cx: &mut gpui::App) {
    let view = cx.new(|cx| NewTicket {
        board,
        subject: cx.new(|cx| InputState::new(window, cx).placeholder(t!("tickets:subjectPlaceholder"))),
        body: cx.new(|cx| {
            TextAreaState::new(window, cx)
                .placeholder(t!("tickets:messagePlaceholder"))
                .auto_grow(4, 10)
        }),
        category: "general",
        pending: false,
    });
    sheet::open(view.into(), cx);
}

/// Crée le ticket ; son identifiant, ou `None` s'il n'est pas parti.
pub(crate) async fn send(client: Client, subject: String, body: String, category: &str) -> Option<String> {
    let intent = CommunityIntent::TicketCreate {
        subject,
        body,
        category: Some(category.to_owned()),
        media_item_id: None,
        media_item_name: None,
    };
    match client.ask(intent).await {
        Ok(CommunityAnswer::TicketCreate(ticket)) => Some(ticket.id.clone()),
        _ => None,
    }
}

impl NewTicket {
    fn create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let subject = self.subject.read(cx).value().trim().to_owned();
        let body = self.body.read(cx).value().trim().to_owned();
        if subject.is_empty() || body.is_empty() || self.pending {
            return;
        }
        self.pending = true;
        let category = self.category;
        let client = engine::client(cx);
        let board = self.board.clone();
        let window_handle = window.window_handle();
        cx.spawn(async move |dialog, cx| {
            let created = send(client, subject, body, category).await;
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match created {
                    Some(id) => {
                        sheet::close(cx);
                        let _ = board.update(cx, |board, cx| board.reload(cx));
                        let _ = window_handle.update(cx, |_, window, cx| super::detail::open(id, false, window, cx));
                    }
                    None => toast::failed(cx, i18n::tr("watchTogether:errorGeneric")),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

fn label(text: String) -> gpui::Div {
    div()
        .mb(px(6.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

impl Render for NewTicket {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let mut categories = Select::new("ticket-category", self.category);
        for (key, name) in CATEGORIES {
            categories = categories.option(key, i18n::tr(name));
        }
        let categories = categories.on_select(cx.listener(|dialog, key: &str, _, cx| {
            if let Some((known, _)) = CATEGORIES.iter().find(|(known, _)| *known == key) {
                dialog.category = known;
                cx.notify();
            }
        }));
        let close = div()
            .id("new-ticket-close")
            .size(px(32.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .hover(|style| style.bg(theme::palette().fill_subtle))
            .child(icon(Icon::X, px(16.0), p.text_secondary))
            .on_click(|_, _, cx: &mut gpui::App| sheet::close(cx));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(p.border_subtle)
                    .px(px(20.0))
                    .py(px(16.0))
                    .child(
                        div()
                            .text_scale(theme::HEADING_3)
                            .text_color(p.text_primary)
                            .child(t!("tickets:newTicket")),
                    )
                    .child(close),
            )
            .child(
                div()
                    .p(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        div()
                            .child(label(t!("tickets:subject")))
                            .child(Field::new(&self.subject)),
                    )
                    .child(div().child(label(t!("tickets:category"))).child(categories))
                    .child(
                        div()
                            .child(label(t!("tickets:message")))
                            .child(TextArea::new(&self.body)),
                    )
                    .child(
                        div().flex().child(
                            Button::new("new-ticket-create", t!("tickets:createTicket"))
                                .variant(ButtonVariant::Solid)
                                .disabled(self.pending)
                                .on_click(cx.listener(|dialog, _, window, cx| dialog.create(window, cx))),
                        ),
                    ),
            )
    }
}
