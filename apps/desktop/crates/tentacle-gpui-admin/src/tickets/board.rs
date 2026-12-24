//! Les colonnes et les cartes du tableau : une colonne par statut, son nom, son compte ; une carte, un
//! panneau : qui demande, la catégorie, le sujet, le titre concerné, les messages, l'âge.
use gpui::{
    AppContext, Context, Div, InteractiveElement, ParentElement, Rgba, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::TicketCard;
use tentacle_gpui_kit::components::{Tone, check, panel, skeleton, tag};
use tentacle_gpui_kit::{i18n, t, theme};

use super::TicketsBoard;
use super::drag::{DraggedTicket, Ghost};
use crate::pan;
use crate::text::ago_text;

/// Le point d'une colonne (`STATUS_STYLE[…].dot`).
fn dot(status: &str) -> Rgba {
    let p = theme::palette();
    match status {
        "open" => p.status_success_fg,
        "in_progress" => p.status_info_fg,
        "resolved" => p.accent,
        _ => p.text_quaternary,
    }
}

/// Le rappel du cycle de vie sous l'en-tête.
fn hint(status: &str) -> Option<String> {
    match status {
        "resolved" => Some(t!("tickets:resolvedAutoClose")),
        "closed" => Some(t!("tickets:closedAutoHide")),
        _ => None,
    }
}

pub fn column(
    board: &TicketsBoard,
    tickets: Option<&[TicketCard]>,
    status: &'static str,
    label: &str,
    cx: &mut Context<TicketsBoard>,
) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let count = tickets.map_or(0, <[TicketCard]>::len);
    let header = div()
        .mb(px(12.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .size(px(8.0))
                .flex_none()
                .rounded(theme::RADIUS_PILL)
                .bg(dot(status)),
        )
        .child(pan::heading(i18n::tr(label)).truncate())
        .child(
            div()
                .text_size(px(16.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(count.to_string()),
        );
    let mut cards = div()
        .id(("ticket-column", status_index(status)))
        .min_h(px(64.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .overflow_y_scroll();
    match tickets {
        None => {
            for index in 0..3 {
                cards = cards.child(skeleton(
                    ("ticket-wait", status_index(status) * 10 + index),
                    px(180.0),
                    px(112.0),
                    px(18.0),
                ));
            }
        }
        Some([]) => {
            cards = cards.child(
                div()
                    .py(px(28.0))
                    .rounded(px(18.0))
                    .bg(p.fill_faint)
                    .text_center()
                    .text_size(px(13.0))
                    .text_color(p.text_tertiary)
                    .child(t!("tickets:noTicketsInColumn")),
            );
        }
        Some(list) => {
            for card in list {
                cards = cards.child(ticket_card(board, card, cx));
            }
        }
    }
    // La colonne n'a pas de fond : ses cartes sont des panneaux. Le filet de dépôt est une bordure
    // toujours là, transparente au repos, prise sur la marge : rien ne bouge.
    let accent = p.accent;
    let surface = p.fill_subtle;
    let column = div()
        .id(("ticket-drop", status_index(status)))
        .rounded(px(20.0))
        .border(px(1.5))
        .border_color(gpui::transparent_black())
        .flex()
        .flex_col()
        .m(px(-7.5))
        .p(px(6.0))
        .min_w_0()
        .flex_1();
    let column = if board.all {
        column
            .drag_over::<DraggedTicket>(move |style, _, _, _| style.bg(surface).border_color(accent))
            .on_drop(cx.listener(move |board, dragged: &DraggedTicket, _, cx| {
                board.dragging = None;
                if dragged.from != status {
                    board.move_ticket(&dragged.id, status, cx);
                }
                cx.notify();
            }))
    } else {
        column
    };
    column
        .child(header)
        .children(hint(status).map(|hint| {
            div()
                .mt(px(-8.0))
                .mb(px(12.0))
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(p.text_tertiary)
                .child(hint)
        }))
        .child(cards)
}

fn status_index(status: &str) -> usize {
    match status {
        "open" => 0,
        "in_progress" => 1,
        "resolved" => 2,
        _ => 3,
    }
}

/// Une carte du tableau : sa face, puis le geste — cochée en sélection, sinon sa fiche ; saisie et
/// glissée vers une autre colonne (administration, hors sélection).
fn ticket_card(board: &TicketsBoard, card: &TicketCard, cx: &mut Context<TicketsBoard>) -> impl gpui::IntoElement {
    let ticket = &card.ticket;
    let selecting = board.selecting;
    let selected = board.selected.contains(&ticket.id);
    let draggable = board.all && !selecting;
    let id = ticket.id.clone();
    let face = card_face(card, board.all, selecting, selected)
        .id(gpui::ElementId::Name(format!("ticket-{}", ticket.id).into()))
        .when(board.dragging.as_deref() == Some(ticket.id.as_str()), |face| {
            face.opacity(0.5)
        })
        .on_click(cx.listener(move |board, _, window, cx| board.activate(&id, window, cx)));
    if !draggable {
        return face.cursor_pointer();
    }
    let dragged = DraggedTicket {
        id: ticket.id.clone(),
        from: ticket.status.clone(),
        card: card.clone(),
        all: board.all,
        width: board.card_width,
    };
    let me = cx.entity().downgrade();
    face.cursor_grab().on_drag(dragged, move |dragged, _, _, cx| {
        let id = dragged.id.clone();
        let _ = me.update(cx, |board, cx| {
            board.dragging = Some(id);
            cx.notify();
        });
        cx.new(|_| Ghost(dragged.clone()))
    })
}

/// La face d'une carte : qui demande et la catégorie, le sujet, le titre concerné, les messages et l'âge ;
/// la coche en sélection.
pub(super) fn card_face(card: &TicketCard, all: bool, selecting: bool, selected: bool) -> Div {
    let p = theme::palette();
    let ticket = &card.ticket;
    let messages = ticket
        .count
        .as_ref()
        .and_then(|count| count.get("messages"))
        .and_then(serde_json::Value::as_u64)
        .map(|count| t!("tickets:messagesCount", count = count));
    let face = panel().p(px(16.0));
    let face = if selected {
        // Le trait de la choisie prend sur la marge : rien ne bouge.
        face.p(px(14.0)).border_2().border_color(p.accent)
    } else {
        face.hover(|style| style.bg(theme::palette().surface_2))
    };
    let author = ticket.username.clone();
    let head = div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .when(all, |head| {
            head.child(crate::kit::face(&author, 28.0))
                .child(pan::hint(author.clone()).min_w_0().truncate())
        })
        .child(
            div()
                .ml_auto()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.0))
                .child(tag(i18n::tr(card.category_label_key), Tone::Neutral))
                .when(selecting, |right| right.child(check(selected))),
        );
    let when = [messages, Some(ago_text(&card.updated_ago))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
    face.child(head)
        .child(
            div()
                .mt(px(10.0))
                .mb(px(2.0))
                .line_clamp(3)
                .text_size(px(16.0))
                .line_height(px(22.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(p.text_primary)
                .child(ticket.subject.clone()),
        )
        .children(
            ticket
                .media_item_name
                .clone()
                .map(|name| pan::hint(name).truncate().text_color(p.accent)),
        )
        .child(pan::hint(when))
}
