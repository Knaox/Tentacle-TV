//! La VUE de l'affinité que l'écran dessine (modale, pilule, entrée) — rien ne s'y décide :
//! quelle vue montre la modale (`AffinityModal.tsx`), la pilule (`AffinityPill.tsx`), la pile
//! (`useAffinityDeck`), le choix du type.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::model::{AffinityKind, AffinityKinds, AffinityMatch, AffinityState};
use super::state::{AffinityRuntime, Answering};
use super::store::{ModalView, Notice, Said};
use crate::watch_together::model::WtRoomState;
use crate::watch_together::presentation::WtAvatarFace;

/// Cartes rendues : celle du dessus et deux en attente (`VISIBLE`).
const VISIBLE: usize = 3;

/// Ce que montre la modale : le choix du type, la pile, ou le match (chez tous à la fois).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityScreen")]
pub enum AffinityScreen {
    Kinds,
    Deck,
    Match,
}

/// Un membre de la salle tel que l'en-tête de la pile le montre (`AffinityParticipants`).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityMember")]
pub struct AffinityMember {
    pub user_id: String,
    pub name: String,
    pub has_avatar: bool,
    /// L'initiale et sa couleur (`WtAvatar`).
    pub face: WtAvatarFace,
    pub is_self: bool,
    /// Ce qu'il a jugé ; `None` : pas encore rejoint.
    pub judged: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityDeckView")]
pub struct AffinityDeckView {
    /// Les trois premières cartes (la carte du dessus en tête), `posterUrl` posé.
    #[ts(type = "unknown[]")]
    pub cards: Vec<Value>,
    pub loading: bool,
    pub error: bool,
    pub empty: bool,
    pub can_undo: bool,
    pub save_failed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityKindsView")]
pub struct AffinityKindsView {
    /// `None` : on compte encore.
    pub counts: Option<AffinityKinds>,
    pub failed: bool,
    /// Un refus du choix, dit sous la liste.
    pub problem: Option<Said>,
    pub busy: Option<AffinityKind>,
}

/// La pilule d'invitation : une séance tourne et je n'y participe pas.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityPill")]
pub struct AffinityPill {
    pub kind: AffinityKind,
    pub started_by: String,
    pub session_id: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityView")]
pub struct AffinityView {
    /// L'affinité existe ici : un serveur Tentacle, une salle.
    pub available: bool,
    /// Seul dans la salle : l'entrée reste, inactive, et dit pourquoi.
    pub alone: bool,
    pub state: Option<AffinityState>,
    pub participant: bool,
    pub open: bool,
    pub screen: Option<AffinityScreen>,
    pub proposal: Option<AffinityMatch>,
    /// L'affiche du match (Jellyfin, `Primary`, 240 de large).
    pub proposal_poster: Option<String>,
    /// Les noms de ceux qui l'aiment, dans la langue (« Alice, Bob et Chloé ») — sans moi s'il
    /// m'inclut (`withYou`).
    pub proposal_names: String,
    pub proposal_with_you: bool,
    pub notice: Option<Notice>,
    pub pill: Option<AffinityPill>,
    pub members: Vec<AffinityMember>,
    pub deck: AffinityDeckView,
    pub kinds: AffinityKindsView,
    pub answering: Option<Answering>,
}

/// Ce que la modale montre (`view` de `AffinityModal`), modale ouverte ou non.
pub(super) fn screen_of(runtime: &AffinityRuntime, self_id: &str) -> AffinityScreen {
    let Some(state) = &runtime.store.state else {
        return AffinityScreen::Kinds;
    };
    if state.has_participant(self_id) && !state.proposals.is_empty() {
        return AffinityScreen::Match;
    }
    match runtime.store.view {
        ModalView::Kinds => AffinityScreen::Kinds,
        ModalView::Deck => AffinityScreen::Deck,
    }
}

/// Les adresses d'images que la vue pose : l'affiche d'une carte, celle d'un titre de la
/// bibliothèque (le match), la photo d'un compte.
/// L'adresse de la photo d'un membre : son identifiant, s'il en a une, et son repère (`member_photo`).
pub(super) type MemberPhoto<'a> = dyn Fn(&str, bool, Option<&str>) -> Option<String> + 'a;

pub(super) struct Images<'a> {
    pub poster: &'a dyn Fn(&Value) -> Option<String>,
    pub item_poster: &'a dyn Fn(&str) -> Option<String>,
    pub photo: &'a MemberPhoto<'a>,
}

pub(super) fn build(
    runtime: &AffinityRuntime,
    room: Option<&WtRoomState>,
    self_id: &str,
    server: bool,
    images: &Images,
    language: &str,
) -> AffinityView {
    let Images {
        poster,
        item_poster,
        photo,
    } = images;
    let Some(room) = room.filter(|_| server) else {
        return AffinityView::default();
    };
    let store = &runtime.store;
    let participant = store.is_participant(self_id);
    let members = room
        .members
        .iter()
        .map(|member| AffinityMember {
            user_id: member.user_id.clone(),
            name: member.username.clone(),
            has_avatar: member.has_avatar,
            face: WtAvatarFace {
                photo: photo(&member.user_id, member.has_avatar, member.avatar_tag.as_deref()),
                ..WtAvatarFace::of(&member.username)
            },
            is_self: member.user_id == self_id,
            judged: store.state.as_ref().and_then(|state| {
                state
                    .participants
                    .iter()
                    .find(|participant| participant.user_id == member.user_id)
                    .map(|participant| participant.judged)
            }),
        })
        .collect();
    let pill = store
        .state
        .as_ref()
        .filter(|state| {
            !store.open && !runtime.watching && store.pill_dismissed != Some(state.session_id) && !participant
        })
        .map(|state| AffinityPill {
            kind: state.kind,
            started_by: state.started_by.clone(),
            session_id: state.session_id,
        });
    let deck = &runtime.deck;
    let cards = deck
        .queue
        .iter()
        .take(VISIBLE)
        .map(|card| {
            let mut card = card.clone();
            if let (Some(url), Some(object)) = (poster(&card), card.as_object_mut()) {
                object.insert("posterUrl".to_owned(), Value::from(url));
            }
            card
        })
        .collect();
    let proposal = store
        .state
        .as_ref()
        .filter(|_| participant)
        .and_then(|state| state.proposals.first().cloned());
    let with_you = proposal
        .as_ref()
        .is_some_and(|proposal| proposal.liked_by.iter().any(|id| id == self_id));
    let proposal_names = proposal.as_ref().map_or_else(String::new, |proposal| {
        let names: Vec<String> = proposal
            .liked_by
            .iter()
            .filter(|id| !with_you || id.as_str() != self_id)
            .map(|id| {
                room.members
                    .iter()
                    .find(|member| &member.user_id == id)
                    .map_or_else(|| "…".to_owned(), |member| member.username.clone())
            })
            .collect();
        format_names(&names, language)
    });
    AffinityView {
        available: true,
        alone: room.members.len() < 2,
        state: store.state.clone(),
        participant,
        open: store.open,
        screen: store.open.then(|| screen_of(runtime, self_id)),
        proposal_poster: proposal.as_ref().and_then(|proposal| item_poster(&proposal.item_id)),
        proposal,
        proposal_names,
        proposal_with_you: with_you,
        notice: store.notice.clone(),
        pill,
        members,
        deck: AffinityDeckView {
            cards,
            loading: !deck.loaded && !runtime.error,
            error: runtime.error && deck.queue.is_empty(),
            empty: deck.loaded && deck.exhausted && deck.queue.is_empty(),
            can_undo: !deck.history.is_empty(),
            save_failed: runtime.save_failed,
        },
        kinds: AffinityKindsView {
            counts: runtime.kinds.clone(),
            failed: runtime.kinds_failed,
            problem: runtime.problem.clone(),
            busy: runtime.busy_kind,
        },
        answering: runtime.answering,
    }
}

/// « Alice, Bob et Chloé » — `Intl.ListFormat` (conjonction longue) : virgules, puis « et » en
/// français, « , and » en anglais (deux noms : « A and B »).
pub fn format_names(names: &[String], language: &str) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first, second] if !language.starts_with("fr") => format!("{first} and {second}"),
        [head @ .., last] if language.starts_with("fr") => format!("{} et {last}", head.join(", ")),
        [head @ .., last] => format!("{}, and {last}", head.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::format_names;

    #[test]
    fn dit_une_liste_de_noms_comme_intl_list_format() {
        let names = |list: &[&str]| list.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
        assert_eq!(format_names(&names(&["Alice"]), "fr"), "Alice");
        assert_eq!(format_names(&names(&["Alice", "Bob"]), "fr"), "Alice et Bob");
        assert_eq!(
            format_names(&names(&["Alice", "Bob", "Chloé"]), "fr-FR"),
            "Alice, Bob et Chloé"
        );
        assert_eq!(format_names(&names(&["Alice", "Bob"]), "en"), "Alice and Bob");
        assert_eq!(
            format_names(&names(&["Alice", "Bob", "Chloé"]), "en"),
            "Alice, Bob, and Chloé"
        );
    }
}
