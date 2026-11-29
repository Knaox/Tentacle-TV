//! Le TABLEAU des tickets — portage de `apps/web/src/components/support/
//! useTicketBoard.ts` : une colonne par statut (un statut inconnu va dans
//! « Ouvert »), le filtre texte (sujet, média, et l'auteur pour l'admin), le
//! compte des plus anciens au-delà du plafond, et les mots de chaque statut.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::notification_view::{NotificationAgo, ago};
use super::tickets::{Ticket, TicketsPage};

/// Le tableau charge tout d'un coup : le plafond du serveur.
pub const BOARD_LIMIT: u32 = 200;
pub const STATUSES: [&str; 4] = ["open", "in_progress", "resolved", "closed"];

/// Une carte du tableau : le ticket, sa catégorie en mots, « mis à jour il y a… ».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TicketCard {
    pub ticket: Ticket,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub category_label_key: crate::wire::FixedStr,
    pub updated_ago: NotificationAgo,
}

/// Un ticket ouvert dans sa fiche : le ticket et les mots de son statut et de sa catégorie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TicketView {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub status_label_key: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub category_label_key: crate::wire::FixedStr,
    pub ticket: Ticket,
}

impl TicketView {
    pub fn of(ticket: Ticket) -> Self {
        Self {
            status_label_key: status_label_key(&ticket.status),
            category_label_key: category_label_key(&ticket.category),
            ticket,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TicketColumn {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub status: crate::wire::FixedStr,
    /// Le statut en mots (`tickets:status…`).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label_key: crate::wire::FixedStr,
    pub tickets: Vec<TicketCard>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TicketBoard {
    pub columns: Vec<TicketColumn>,
    /// Les plus anciens, au-delà du plafond, non montrés.
    pub hidden_count: f64,
    /// La première colonne non vide (l'onglet d'arrivée d'une fenêtre étroite).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub first_filled: crate::wire::FixedStr,
}

pub fn category_label_key(category: &str) -> &'static str {
    match category {
        "bug" => "tickets:categoryBug",
        "feature" => "tickets:categoryFeature",
        "account" => "tickets:categoryAccount",
        _ => "tickets:categoryGeneral",
    }
}

pub fn status_label_key(status: &str) -> &'static str {
    match status {
        "in_progress" => "tickets:statusInProgress",
        "resolved" => "tickets:statusResolved",
        "closed" => "tickets:statusClosed",
        _ => "tickets:statusOpen",
    }
}

/// `all` : le tableau de l'administration (l'auteur se cherche aussi).
pub fn board_of(page: TicketsPage, search: &str, all: bool, now: f64) -> TicketBoard {
    let hidden_count = (page.total - page.results.len() as f64).max(0.0);
    let needle = crate::text::js_trim(search).to_lowercase();
    let matches = |ticket: &Ticket| {
        needle.is_empty()
            || [
                ticket.subject.as_str(),
                ticket.media_item_name.as_deref().unwrap_or(""),
                if all { ticket.username.as_str() } else { "" },
            ]
            .iter()
            .any(|field| field.to_lowercase().contains(&needle))
    };
    let mut columns: Vec<TicketColumn> = STATUSES
        .iter()
        .map(|status| TicketColumn {
            status,
            label_key: status_label_key(status),
            tickets: Vec::new(),
        })
        .collect();
    for ticket in page.results.into_iter().filter(|ticket| matches(ticket)) {
        let index = STATUSES.iter().position(|status| *status == ticket.status).unwrap_or(0);
        columns[index].tickets.push(TicketCard {
            category_label_key: category_label_key(&ticket.category),
            updated_ago: ago(&ticket.updated_at, now),
            ticket,
        });
    }
    let first_filled = columns
        .iter()
        .find(|column| !column.tickets.is_empty())
        .map_or("open", |column| column.status);
    TicketBoard {
        columns,
        hidden_count,
        first_filled,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn columns_by_status_with_the_search_and_the_hidden_older_ones() {
        let ticket = |id: &str, status: &str, subject: &str, user: &str| {
            json!({ "id": id, "jellyfinUserId": "u", "username": user, "subject": subject, "category": "bug",
                "status": status, "createdAt": "a", "updatedAt": "b" })
        };
        let page: TicketsPage = serde_json::from_value(json!({ "results": [
            ticket("1", "open", "Son absent", "Alice"), ticket("2", "resolved", "Image floue", "Bob"),
            ticket("3", "planète", "Inconnu", "Carole"), ticket("4", "closed", "Sous-titres", "Alice") ],
            "total": 210, "page": 1, "totalPages": 2 }))
        .unwrap();
        let board = board_of(page.clone(), "", false, 0.0);
        assert_eq!(
            board.columns[0].tickets.len(),
            2,
            "un statut inconnu va dans « Ouvert »"
        );
        assert_eq!(board.hidden_count, 206.0);
        assert_eq!(board.first_filled, "open");
        let mine = board_of(page.clone(), "  alice ", false, 0.0);
        assert_eq!(mine.columns.iter().map(|c| c.tickets.len()).sum::<usize>(), 0);
        let admin = board_of(page, "alice", true, 0.0);
        assert_eq!(admin.columns.iter().map(|c| c.tickets.len()).sum::<usize>(), 2);
    }
}
