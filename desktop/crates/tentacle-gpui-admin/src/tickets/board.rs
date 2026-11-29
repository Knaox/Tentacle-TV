//! Les colonnes et les cartes du tableau (`TicketColumn.tsx`, `TicketCard.tsx`) : une colonne par
//! statut (`ui-panel p-3`, 70 % de la fenêtre au plus), son point, son nom, son compte ; une carte
//! (`ui-tile p-3`, survol `--surface-3`) : le sujet, le titre concerné, la catégorie, les messages,
//! l'âge ; l'auteur côté administration.
use gpui::{
    AppContext, Context, Div, FontWeight, InteractiveElement, ParentElement, Rgba, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};
use tentacle_client::TicketCard;
use tentacle_gpui_kit::components::{check, skeleton};
use tentacle_gpui_kit::{i18n, t, theme};

use super::TicketsBoard;
use super::drag::{DraggedTicket, Ghost};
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
        .px(px(4.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(div().size(px(10.0)).rounded(theme::RADIUS_PILL).bg(dot(status)))
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(i18n::tr(label)),
        )
        .child(
            div()
                .ml_auto()
                .h(px(24.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_soft)
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .child(count.to_string()),
        );
    let mut cards = div()
        .id(("ticket-column", status_index(status)))
        .min_h(px(64.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .overflow_y_scroll();
    match tickets {
        None => {
            for index in 0..3 {
                cards = cards.child(skeleton(
                    ("ticket-wait", status_index(status) * 10 + index),
                    px(280.0),
                    px(88.0),
                    theme::RADIUS_LG,
                ));
            }
        }
        Some([]) => {
            cards = cards.child(
                div()
                    .py(px(32.0))
                    .text_center()
                    .text_size(px(12.0))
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
    // `ui-panel p-3` ; le filet de dépôt (`shadow-[inset_0_0_0_1.5px_var(--accent)]`) est une
    // bordure de 1,5 toujours là, transparente au repos, prise sur la marge : rien ne bouge.
    let accent = p.accent;
    let surface = p.surface_2;
    let column = div()
        .id(("ticket-drop", status_index(status)))
        .rounded(theme::RADIUS_2XL)
        .bg(p.surface_1)
        .shadow(theme::box_shadow(theme::shadows().shadow_edge))
        .border(px(1.5))
        .border_color(gpui::transparent_black())
        .flex()
        .flex_col()
        .p(px(10.5))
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
                .px(px(4.0))
                .text_size(px(11.0))
                .line_height(px(14.0))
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

/// La face d'une carte (`TicketCard.tsx`, `ui-tile p-3`) : le sujet, le titre concerné, la
/// catégorie, les messages, l'âge ; l'auteur côté administration ; la coche en sélection.
pub(super) fn card_face(card: &TicketCard, all: bool, selecting: bool, selected: bool) -> Div {
    let p = theme::palette();
    let ticket = &card.ticket;
    let messages = ticket
        .count
        .as_ref()
        .and_then(|count| count.get("messages"))
        .and_then(serde_json::Value::as_u64);
    // `.ui-tile` du kit (`components::tile`), sans identifiant : la face sert aussi à l'image de glisser.
    let face = div().rounded(theme::RADIUS_XL);
    let face = if selected {
        face.bg(p.accent_soft).border_1().border_color(p.accent)
    } else {
        face.bg(p.surface_2).hover(|style| style.bg(theme::palette().surface_3))
    };
    face.relative()
        .p(px(12.0))
        .when(selecting, |tile| {
            tile.child(div().absolute().right(px(8.0)).top(px(8.0)).child(check(selected)))
        })
        .child(
            div()
                .when(selecting, |subject| subject.pr(px(24.0)))
                .line_clamp(2)
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(ticket.subject.clone()),
        )
        .children(ticket.media_item_name.clone().map(|name| {
            div()
                .mt(px(4.0))
                .truncate()
                .text_size(px(12.0))
                .text_color(p.accent)
                .child(name)
        }))
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(8.0))
                .gap_y(px(4.0))
                .text_size(px(11.0))
                .text_color(p.text_tertiary)
                .child(
                    div()
                        .rounded(theme::RADIUS_SM)
                        .bg(p.fill_soft)
                        .px(px(6.0))
                        .py(px(2.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_secondary)
                        .child(i18n::tr(card.category_label_key)),
                )
                .children(messages.map(|count| t!("tickets:messagesCount", count = count)))
                .child(div().ml_auto().child(ago_text(&card.updated_ago))),
        )
        .when(all, |tile| {
            tile.child(
                div()
                    .mt(px(4.0))
                    .text_size(px(11.0))
                    .text_color(p.text_tertiary)
                    .child(t!("tickets:by", username = ticket.username.clone())),
            )
        })
}
