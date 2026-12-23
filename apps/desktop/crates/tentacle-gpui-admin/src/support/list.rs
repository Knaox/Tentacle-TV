//! « Un souci ? » › « Mes tickets » : la recherche, les tickets les plus récents d'abord — sujet, catégorie,
//! messages, âge, statut —, ce qui n'est pas montré ; dessous, l'aide aux bandes-annonces.
use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::{TicketBoard, TicketCard};
use tentacle_gpui_kit::components::{SearchField, Tone, panel, tag};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route, t, theme};

use super::SupportPage;
use crate::text::ago_text;
use crate::tickets::detail;

/// Le ton du statut d'un ticket.
fn tone(status: &str) -> Tone {
    match status {
        "open" => Tone::Info,
        "in_progress" => Tone::Warning,
        "resolved" => Tone::Success,
        _ => Tone::Neutral,
    }
}

fn status_words(status: &str) -> String {
    t!(match status {
        "open" => "tickets:statusOpen",
        "in_progress" => "tickets:statusInProgress",
        "resolved" => "tickets:statusResolved",
        _ => "tickets:statusClosed",
    })
}

/// Les tickets des quatre colonnes en une liste, les plus récents d'abord. PUR.
fn latest(board: &TicketBoard) -> Vec<&TicketCard> {
    let mut all: Vec<&TicketCard> = board.columns.iter().flat_map(|column| &column.tickets).collect();
    // Des dates ISO : l'ordre des lettres est celui du temps.
    all.sort_by(|a, b| b.ticket.updated_at.cmp(&a.ticket.updated_at));
    all
}

impl SupportPage {
    fn ticket(card: &TicketCard, first: bool) -> AnyElement {
        let p = theme::palette();
        let ticket = &card.ticket;
        let messages = ticket
            .count
            .as_ref()
            .and_then(|count| count.get("messages"))
            .and_then(serde_json::Value::as_u64);
        let mut said = vec![i18n::tr(card.category_label_key)];
        said.extend(ticket.media_item_name.clone());
        said.extend(messages.map(|count| t!("tickets:messagesCount", count = count)));
        said.push(ago_text(&card.updated_ago));
        let id = ticket.id.clone();
        div()
            .id(SharedString::from(format!("support-ticket-{id}")))
            .relative()
            .children(bench::probe(format!("support.ticket.{id}")))
            .tab_index(0)
            .mx(px(-10.0))
            .px(px(10.0))
            .rounded(px(12.0))
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_subtle))
            .child(
                div()
                    .py(px(14.0))
                    .flex()
                    .items_center()
                    .gap(px(16.0))
                    .when(!first, |row| row.border_t_1().border_color(p.border_subtle))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .line_clamp(2)
                                    .text_size(px(15.0))
                                    .line_height(px(22.0))
                                    .font_weight(theme::WEIGHT_SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(ticket.subject.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(14.0))
                                    .line_height(px(20.0))
                                    .text_color(p.text_tertiary)
                                    .child(said.join(" · ")),
                            ),
                    )
                    .child(tag(status_words(&ticket.status), tone(&ticket.status))),
            )
            .on_click(move |_, window, cx| detail::open(id.clone(), false, window, cx))
            .into_any_element()
    }

    /// « Mes tickets » : la recherche dès qu'il y en a, la liste, ce qui n'est pas montré.
    pub(super) fn list(&self, cx: &App) -> gpui::Div {
        let p = theme::palette();
        let searching = !self.search.read(cx).value().trim().is_empty();
        let note = |text: String| {
            div()
                .py(px(12.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_tertiary)
                .child(text)
                .into_any_element()
        };
        let (rows, hidden): (Vec<AnyElement>, _) = match self.board.state() {
            Loadable::Loading => (Vec::new(), None),
            Loadable::Failed(_) => (vec![note(t!("tickets:loadFailed"))], None),
            Loadable::Ready(board) => {
                let all = latest(board);
                let rows = if all.is_empty() {
                    let said = if searching {
                        t!("mueSettings:support.noMatch")
                    } else {
                        t!("mueSettings:support.empty")
                    };
                    vec![note(said)]
                } else {
                    all.iter()
                        .enumerate()
                        .map(|(index, card)| Self::ticket(card, index == 0))
                        .collect()
                };
                let hidden = (board.hidden_count > 0.0)
                    .then(|| note(t!("tickets:olderHidden", count = board.hidden_count as i64)));
                (rows, hidden)
            }
        };
        let some = self
            .board
            .get()
            .is_some_and(|board| board.columns.iter().any(|column| !column.tickets.is_empty()));
        panel()
            .px(px(22.0))
            .pt(px(20.0))
            .pb(px(10.0))
            .child(
                div()
                    .mb(px(6.0))
                    .text_size(px(16.0))
                    .line_height(px(22.0))
                    .font_weight(theme::WEIGHT_650)
                    .text_color(p.text_primary)
                    .child(t!("tickets:myTickets")),
            )
            .children((some || searching).then(|| div().my(px(8.0)).child(SearchField::new(&self.search))))
            .children(rows)
            .children(hidden)
    }

    /// L'aide aux bandes-annonces.
    pub(super) fn guide() -> impl IntoElement {
        let p = theme::palette();
        panel()
            .id("support-guide-trailers")
            .relative()
            .children(bench::probe("support.guide"))
            .tab_index(0)
            .mt(px(14.0))
            .px(px(22.0))
            .py(px(20.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .cursor_pointer()
            .hover(move |style| style.bg(p.surface_2))
            .child(icon(Icon::MonitorPlay, px(20.0), p.text_primary))
            .child(
                div()
                    .min_w_0()
                    .text_size(px(15.0))
                    .line_height(px(22.0))
                    .font_weight(theme::WEIGHT_650)
                    .text_color(p.text_primary)
                    .child(t!("mueSettings:support.trailers")),
            )
            .on_click(|_, _, cx| route::navigate("/help/trailers", cx))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tentacle_client::TicketBoard;

    use super::latest;

    #[test]
    fn the_latest_ticket_comes_first_whatever_its_status() {
        let card = |id: &str, status: &str, at: &str| {
            json!({
                "ticket": { "id": id, "jellyfinUserId": "u", "username": "Nora", "subject": id, "category": "bug",
                    "status": status, "createdAt": at, "updatedAt": at },
                "categoryLabelKey": "tickets:categoryBug",
                "updatedAgo": { "unit": "now" },
            })
        };
        let board: Result<TicketBoard, _> = serde_json::from_value(json!({
            "columns": [
                { "status": "open", "labelKey": "tickets:statusOpen", "tickets": [card("a", "open", "2026-12-01T10:00:00Z")] },
                { "status": "closed", "labelKey": "tickets:statusClosed", "tickets": [card("b", "closed", "2026-12-20T10:00:00Z")] },
            ],
            "hiddenCount": 0, "firstFilled": "open",
        }));
        let board = board.expect("le tableau");
        let ids: Vec<&str> = latest(&board).iter().map(|card| card.ticket.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
    }
}
