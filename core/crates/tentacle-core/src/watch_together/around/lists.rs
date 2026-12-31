//! Deux listes que personne n'annonce : les groupes de Jellyfin en direct, et qui est en ligne parmi les gens à inviter. Elles se
//! relisent tant qu'on les regarde.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::lobby::model::Lobby;
use super::super::server::actions::InviteCandidate;
use super::super::{WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent, route};
use crate::context::CoreContext;
use crate::door::Event;

const LOBBY_EVERY_MS: u64 = 10_000;
/// Qui est en ligne change pendant qu'on regarde.
const PEOPLE_EVERY_MS: u64 = 30_000;
/// La recherche attend que le doigt se taise.
const TYPING_MS: u64 = 250;
/// Au-delà, on cherche un nom ; en deçà, tout se voit.
const SEARCH_FROM: usize = 8;

/// Les groupes de Jellyfin.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WtLobbyList")]
pub struct LobbyList {
    /// La dernière liste lue ; `null` : aucune encore.
    pub lobby: Option<Box<Lobby>>,
    pub failed: bool,
}

/// Les gens à inviter.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WtCandidates")]
pub struct Candidates {
    pub people: Option<Vec<InviteCandidate>>,
    /// Ils sont assez nombreux pour qu'on en cherche un.
    pub searchable: bool,
    pub failed: bool,
}

#[derive(Default)]
struct Lists {
    lobby_turn: u64,
    lobby: Option<LobbyList>,
    people_turn: u64,
    people: Option<Candidates>,
}

fn emit(context: &CoreContext, event: WatchTogetherEvent) {
    context.events.emit(&Event::WatchTogether(event));
}

async fn read_lobby(context: &CoreContext, turn: u64) -> bool {
    let answer = route::handle(context, WatchTogetherIntent::SyncplayLobby).await;
    let list = context.with_state(|lists: &mut Lists| {
        let held = lists.lobby.as_mut().filter(|_| lists.lobby_turn == turn)?;
        match answer {
            Ok(WatchTogetherAnswer::SyncplayLobby(lobby)) => {
                held.lobby = Some(lobby);
                held.failed = false;
            }
            _ => held.failed = true,
        }
        Some(held.clone())
    });
    let Some(list) = list else { return false };
    emit(context, WatchTogetherEvent::Lobby { list });
    true
}

pub(super) fn follow_lobby(context: &CoreContext) {
    let turn = context.with_state(|lists: &mut Lists| {
        lists.lobby_turn += 1;
        lists.lobby.get_or_insert_default();
        lists.lobby_turn
    });
    let context = context.clone();
    context.clone().tasks.spawn(async move {
        while read_lobby(&context, turn).await {
            context.timers.wait(LOBBY_EVERY_MS).await;
        }
    });
}

pub(super) fn leave_lobby(context: &CoreContext) {
    context.with_state(|lists: &mut Lists| lists.lobby = None);
}

async fn read_people(context: &CoreContext, turn: u64, query: &str) -> bool {
    let ask = WatchTogetherIntent::InviteCandidates {
        query: query.to_owned(),
    };
    let answer = route::handle(context, ask).await;
    let list = context.with_state(|lists: &mut Lists| {
        let held = lists.people.as_mut().filter(|_| lists.people_turn == turn)?;
        match answer {
            Ok(WatchTogetherAnswer::InviteCandidates(people)) => {
                held.searchable = !query.is_empty() || people.len() > SEARCH_FROM;
                held.people = Some(people);
                held.failed = false;
            }
            _ => held.failed = true,
        }
        Some(held.clone())
    });
    let Some(list) = list else { return false };
    emit(context, WatchTogetherEvent::Candidates { list });
    true
}

pub(super) fn follow_candidates(context: &CoreContext, query: String) {
    let turn = context.with_state(|lists: &mut Lists| {
        lists.people_turn += 1;
        lists.people.get_or_insert_default();
        lists.people_turn
    });
    let context = context.clone();
    context.clone().tasks.spawn(async move {
        if !query.is_empty() {
            context.timers.wait(TYPING_MS).await;
            // Une lettre de plus est venue, ou la feuille s'est fermée : cette recherche-là ne part pas.
            let current = |lists: &Lists| lists.people_turn == turn && lists.people.is_some();
            if !context.read_state(current) {
                return;
            }
        }
        while read_people(&context, turn, &query).await {
            context.timers.wait(PEOPLE_EVERY_MS).await;
        }
    });
}

pub(super) fn leave_candidates(context: &CoreContext) {
    context.with_state(|lists: &mut Lists| lists.people = None);
}
