//! Le TABLEAU des tickets (`TicketBoard.tsx`), façon Jira : une colonne par statut. La page d'aide
//! (`mine`, `/support`) et l'administration (`all`, `/admin/tickets`) rendent le même tableau ;
//! seule l'administration sélectionne et supprime. Tout vient du moteur (`community.ticketBoard`).
mod board;
pub(crate) mod compose;
pub(crate) mod detail;
mod drag;
pub(crate) mod live;
mod selection;

pub use selection::init;

use std::collections::HashSet;
use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{Client, CommunityAnswer, CommunityIntent, Refused, TicketBoard};
use tentacle_gpui_kit::components::{Button, ButtonVariant, InputEvent, InputState, SearchField};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{bench, page, t};

use crate::pan;

/// Le tableau d'une visite sert à la suivante, qui le relit derrière.
const FRESH: Duration = Duration::from_secs(2);

/// Les statuts, dans l'ordre des colonnes, et leur nom.
const STATUSES: [(&str, &str); 4] = [
    ("open", "tickets:statusOpen"),
    ("in_progress", "tickets:statusInProgress"),
    ("resolved", "tickets:statusResolved"),
    ("closed", "tickets:statusClosed"),
];

pub struct TicketsBoard {
    pub(crate) all: bool,
    search: Entity<InputState>,
    board: Resource<TicketBoard>,
    pub(crate) selecting: bool,
    pub(crate) selected: HashSet<String>,
    /// La suppression de la sélection est en cours.
    pub(crate) deleting: bool,
    /// La carte saisie (estompée tant que le glisser dure).
    pub(crate) dragging: Option<String>,
    /// La largeur d'une carte (l'image de glisser), relevée au rendu.
    pub(crate) card_width: gpui::Pixels,
    _search: Subscription,
    _live: Vec<Subscription>,
}

pub fn board(all: bool, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| TicketsBoard::new(all, window, cx)).into()
}

pub(crate) async fn load(client: Client, all: bool, search: String) -> Result<TicketBoard, Refused> {
    match client.ask(CommunityIntent::TicketBoard { all, search }).await? {
        CommunityAnswer::TicketBoard(board) => Ok(*board),
        _ => Err(Refused::internal()),
    }
}

impl TicketsBoard {
    fn new(all: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(t!("tickets:searchPlaceholder")));
        let _search = cx.subscribe_in(
            &search,
            window,
            |board: &mut TicketsBoard, state, event: &InputEvent, _, cx| {
                if let InputEvent::Change = event {
                    let text = state.read(cx).value().to_string();
                    let all = board.all;
                    board
                        .board
                        .reload(cx, |board| &mut board.board, move |client| load(client, all, text));
                }
            },
        );
        Self {
            all,
            search,
            board: Resource::cached(
                cx,
                QueryKey::new("admin.tickets", &all),
                FRESH,
                |board| &mut board.board,
                move |client| load(client, all, String::new()),
            ),
            selecting: false,
            selected: HashSet::new(),
            deleting: false,
            dragging: None,
            card_width: px(280.0),
            _search,
            _live: live::observe(cx, Self::reload),
        }
    }

    /// Les tickets affichés (« Tout sélectionner »).
    pub(crate) fn all_ids(&self) -> Vec<String> {
        self.board.get().map_or_else(Vec::new, |board| {
            board
                .columns
                .iter()
                .flat_map(|column| column.tickets.iter().map(|card| card.ticket.id.clone()))
                .collect()
        })
    }

    pub(crate) fn leave_selection(&mut self, cx: &mut Context<Self>) {
        self.selecting = false;
        self.selected.clear();
        selection::set(None, cx);
        cx.notify();
    }

    /// Déplace un ticket (`useUpdateTicketStatus`) : OPTIMISTE — la carte change de colonne à
    /// l'instant du lâcher, en tête ; le serveur confirme, sinon l'avis et le tableau relu.
    pub(crate) fn move_ticket(&mut self, id: &str, status: &'static str, cx: &mut Context<Self>) {
        let Some(mut next) = self.board.get().cloned() else {
            return;
        };
        let mut moved = None;
        for column in &mut next.columns {
            if let Some(at) = column.tickets.iter().position(|card| card.ticket.id == id) {
                moved = Some(column.tickets.remove(at));
            }
        }
        let (Some(mut card), Some(target)) = (moved, next.columns.iter().position(|c| c.status == status)) else {
            return;
        };
        card.ticket.status = status.to_owned();
        next.columns[target].tickets.insert(0, card);
        self.board.set(next);
        cx.notify();
        let (client, id) = (tentacle_gpui_kit::engine::client(cx), id.to_owned());
        cx.spawn(async move |_, cx| {
            let intent = tentacle_client::CommunityIntent::TicketStatus {
                id,
                status: status.to_owned(),
            };
            let ok = client.ask(intent).await.is_ok();
            cx.update(|cx| {
                if !ok {
                    tentacle_gpui_kit::components::toast::failed(cx, t!("tickets:statusUpdateFailed"));
                }
                // `onSettled` : le tableau et la fiche ouverte relisent.
                live::changed(cx);
            });
        })
        .detach();
    }

    pub(crate) fn reload(&mut self, cx: &mut Context<Self>) {
        let text = self.search.read(cx).value().to_string();
        let all = self.all;
        self.board
            .reload(cx, |board| &mut board.board, move |client| load(client, all, text));
    }

    /// Un clic sur une carte : cochée en sélection, sinon sa fiche (à venir : `rapport.md`).
    pub(crate) fn activate(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.selecting {
            if !self.selected.remove(id) {
                self.selected.insert(id.to_owned());
            }
            cx.notify();
            return;
        }
        detail::open(id.to_owned(), self.all, window, cx);
    }
}

impl Render for TicketsBoard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        // Le glisser fini (lâché n'importe où) : plus rien d'estompé.
        if !cx.has_active_drag() {
            self.dragging = None;
        }
        let room = if self.all {
            crate::screen::room(window)
        } else {
            page::width(window) - px(96.0)
        };
        // Page étroite : deux colonnes, puis deux dessous.
        let across: u16 = if room < px(760.0) { 2 } else { 4 };
        self.card_width = drag::card_width(room, f32::from(across), pan::BETWEEN);
        let toolbar = div()
            .mb(px(20.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .when(!self.all, |bar| bar.child(crate::pan::heading(t!("tickets:myTickets"))))
            .child(div().w(px(288.0)).child(SearchField::new(&self.search)))
            .child(div().flex_1())
            .when(!self.all, |bar| {
                bar.child(
                    Button::new("tickets-new", t!("tickets:newTicket"))
                        .variant(ButtonVariant::Solid)
                        .on_click(cx.listener(|_, _, window, cx| compose::open(cx.entity().downgrade(), window, cx))),
                )
            })
            .when(self.all && !self.selecting, |bar| {
                bar.child(
                    Button::new("tickets-select", t!("tickets:select"))
                        .variant(ButtonVariant::Soft)
                        .on_click(cx.listener(|board, _, _, cx| {
                            board.selecting = true;
                            selection::set(Some(cx.entity().downgrade()), cx);
                            cx.notify();
                        })),
                )
            });
        let state = self.board.state().clone();
        let mut body = div().children(bench::probe("tickets.board")).child(toolbar);
        match &state {
            Loadable::Failed(_) => {
                body = body.child(tentacle_gpui_kit::components::empty_state(
                    t!("tickets:loadFailed"),
                    String::new(),
                ));
            }
            Loadable::Ready(board) if board.hidden_count > 0.0 => {
                body = body.child(
                    div()
                        .mb(px(12.0))
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(t!("tickets:olderHidden", count = board.hidden_count)),
                );
            }
            _ => {}
        }
        let ready = match &state {
            Loadable::Ready(board) => Some(board),
            _ => None,
        };
        // Une colonne pleine défile pour elle-même : la page garde ses quatre titres à l'écran.
        let tallest = (page::height(window) - px(290.0)).max(px(360.0));
        let mut columns = pan::columns(across);
        for (status, label) in STATUSES {
            // `None` : en attente ; une colonne absente de la réponse : vide.
            let tickets = ready.map(|board| {
                board
                    .columns
                    .iter()
                    .find(|column| column.status == status)
                    .map_or(&[][..], |column| column.tickets.as_slice())
            });
            columns = columns.child(board::column(self, tickets, status, label, cx).max_h(tallest));
        }
        // Le cycle de vie, dit une fois, sous le tableau.
        let cycle = format!(
            "{} : {}. {} : {}.",
            t!("tickets:statusResolved"),
            lower_first(&t!("tickets:resolvedAutoClose")),
            t!("tickets:statusClosed"),
            lower_first(&t!("tickets:closedAutoHide")),
        );
        body.child(columns)
            .child(pan::hint(cycle).text_size(px(13.0)).mt(px(16.0)))
    }
}

fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_lowercase().chain(chars).collect())
        .unwrap_or_default()
}
