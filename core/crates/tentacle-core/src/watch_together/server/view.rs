//! La VUE de la séance d'un appareil — la même forme quel que soit le canal
//! (serveur Tentacle ou SyncPlay en direct) : c'est ce que les écrans lisent.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::direct::invites;
use super::super::direct::state as direct;
use super::super::hall::{WtHallWords, WtPlace};
use super::super::model::{WtElsewhere, WtInvite, WtRoomState};
use super::super::presentation::{WtAccess, may_create, may_join};
use super::super::program::choice_waits;
use super::super::ui_model::{WtLabel, WtMemberRow, elsewhere_label, room_member_rows, waiting_notice};
use super::state::{PendingInvite, WtServer};
use crate::context::CoreContext;

/// Par quel canal passe la séance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtTransport")]
pub enum Transport {
    /// Le canal du serveur Tentacle (`wt:*`) : invitations, chat, réactions.
    Tentacle,
    /// SyncPlay de Jellyfin, en direct : groupes du serveur Jellyfin, ni chat ni invitation.
    Syncplay,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtSessionView")]
pub struct SessionView {
    /// `null` : pas de séance possible ici (personne de connecté, séance fermée).
    pub transport: Option<Transport>,
    pub self_id: Option<String>,
    /// Le nom du compte (le nom par défaut d'un groupe créé, en direct).
    pub self_name: Option<String>,
    pub room: Option<WtRoomState>,
    /// Les invitations REÇUES.
    pub invites: Vec<WtInvite>,
    /// Les invitations ENVOYÉES sans réponse encore.
    pub pending_invites: Vec<PendingInvite>,
    /// Le visage de chaque invitation de `pendingInvites`, dans le même ordre (photo comprise).
    pub pending_faces: Vec<super::super::presentation::WtAvatarFace>,
    /// La salle du compte vue d'un appareil qui n'y est pas lié.
    pub elsewhere: Option<WtElsewhere>,
    pub is_in_group: bool,
    pub is_host: bool,
    /// `null` tant que l'accès n'est pas connu : rien ne s'ouvre.
    pub access: Option<WtAccess>,
    pub may_join: bool,
    pub may_create: bool,
    /// « Inviter » s'offre : l'hôte d'une salle du serveur ; en direct, tout membre qui a le droit de
    /// créer un groupe (SyncPlay n'a pas d'hôte, et l'invitation se porte par un groupe).
    pub may_invite: bool,
    /// Les membres dans l'ordre et avec les mots de l'écran (`ui_model`).
    pub member_rows: Vec<WtMemberRow>,
    /// Le visage de chaque ligne de `memberRows`, dans le même ordre.
    pub member_faces: Vec<super::super::presentation::WtAvatarFace>,
    /// Le voile d'attente du lecteur, ou rien.
    pub waiting: Option<WtLabel>,
    /// Ce que dit l'avis « groupe sur un autre appareil ».
    pub elsewhere_label: Option<WtLabel>,
    /// Le titre choisi, qui attend dans la salle qu'on le lance ; rien : la salle montre `room.itemId`.
    #[serde(default)]
    pub waiting_item_id: Option<String>,
    /// Un titre attend, que ce compte n'a pas le droit de voir : la salle le dit sans le nommer.
    #[serde(default)]
    pub waiting_hidden: bool,
    /// Un titre choisi ici ATTEND dans la salle au lieu de se lancer : on y est seul (`program`).
    #[serde(default)]
    pub choice_waits: bool,
    /// La salle à dessiner (`hall`) : les membres, puis les invitations sans réponse.
    #[serde(default)]
    pub places: Vec<WtPlace>,
    /// Le titre que la salle montre : celui qui attend, sinon celui du groupe.
    #[serde(default)]
    pub shown_item_id: Option<String>,
    /// Quelqu'un le regarde déjà : on rejoint, on ne lance pas.
    #[serde(default)]
    pub live: bool,
    /// Ce que la salle dit (`hall`).
    #[serde(default)]
    pub hall: WtHallWords,
}

impl SessionView {
    fn of(transport: Transport, self_id: Option<String>, room: Option<WtRoomState>, access: Option<WtAccess>) -> Self {
        let is_host = match (&room, &self_id) {
            (Some(room), Some(self_id)) => &room.host_user_id == self_id,
            _ => false,
        };
        let member_rows = room
            .as_ref()
            .map(|room| room_member_rows(room, self_id.as_deref()))
            .unwrap_or_default();
        let waiting = waiting_notice(room.as_ref(), self_id.as_deref());
        let member_faces = member_rows
            .iter()
            .map(|row| super::super::presentation::WtAvatarFace::of(&row.member.username))
            .collect();
        Self {
            transport: Some(transport),
            member_faces,
            member_rows,
            waiting,
            elsewhere_label: None,
            waiting_item_id: None,
            waiting_hidden: false,
            choice_waits: false,
            places: Vec::new(),
            shown_item_id: None,
            live: false,
            hall: WtHallWords::default(),
            self_name: None,
            is_in_group: room.is_some(),
            is_host,
            may_join: access.is_some_and(may_join),
            may_create: access.is_some_and(may_create),
            may_invite: room.is_some()
                && access.is_some_and(may_create)
                && (is_host || transport == Transport::Syncplay),
            access,
            self_id,
            room,
            invites: Vec::new(),
            pending_invites: Vec::new(),
            pending_faces: Vec::new(),
            elsewhere: None,
        }
    }

    /// Aucune séance : la valeur inerte (rien à montrer, aucun geste).
    pub fn idle(self_id: Option<String>) -> Self {
        Self {
            transport: None,
            self_id,
            self_name: None,
            room: None,
            invites: Vec::new(),
            pending_invites: Vec::new(),
            pending_faces: Vec::new(),
            elsewhere: None,
            is_in_group: false,
            is_host: false,
            access: None,
            may_join: false,
            may_create: false,
            may_invite: false,
            member_rows: Vec::new(),
            member_faces: Vec::new(),
            waiting: None,
            elsewhere_label: None,
            waiting_item_id: None,
            waiting_hidden: false,
            choice_waits: false,
            places: Vec::new(),
            shown_item_id: None,
            live: false,
            hall: WtHallWords::default(),
        }
        .with_hall()
    }
}

/// La vue de la séance AVEC serveur, telle que le cœur la tient.
pub fn server_view(context: &CoreContext) -> SessionView {
    let self_id = context.session.user_id();
    let self_name = context.session.current().map(|session| session.user.name.clone());
    context
        .read_state(|server: &WtServer| {
            if !server.running {
                return SessionView::idle(self_id.clone());
            }
            // « Interdit » : aucune trace — ni salle, ni invitation.
            let allowed = server.access.is_some_and(may_join);
            let mut view = SessionView::of(
                Transport::Tentacle,
                self_id.clone(),
                server.state.room.clone().filter(|_| allowed),
                server.access,
            );
            view.self_name.clone_from(&self_name);
            let mine = |room: &WtRoomState| room.member(self_id.as_deref()?).map(|member| member.in_playback);
            let watching = view.room.as_ref().and_then(mine).unwrap_or(false);
            view.choice_waits = choice_waits(view.room.as_ref(), self_id.as_deref(), watching);
            view.waiting_item_id = server.program.clone().filter(|_| view.is_in_group);
            view.waiting_hidden = server.program_hidden && view.is_in_group;
            if allowed {
                view.invites = server.state.invites.clone();
                view.pending_invites = server.pending.clone();
                view.elsewhere = server.elsewhere.clone().filter(|_| !view.is_in_group);
                view.elsewhere_label = view
                    .elsewhere
                    .as_ref()
                    .map(|elsewhere| elsewhere_label(elsewhere, self_id.as_deref()));
            }
            view
        })
        .with_photos(context)
}

impl SessionView {
    /// Les photos des membres et des invités qui en ont une.
    fn with_photos(mut self, context: &CoreContext) -> Self {
        for (row, face) in self.member_rows.iter().zip(self.member_faces.iter_mut()) {
            let member = &row.member;
            face.photo = super::super::presentation::member_photo(
                context,
                &member.user_id,
                member.has_avatar,
                member.avatar_tag.as_deref(),
            );
        }
        self.pending_faces = self
            .pending_invites
            .iter()
            .map(|pending| {
                super::super::presentation::face_of(
                    context,
                    &pending.user_id,
                    &pending.username,
                    pending.has_avatar,
                    pending.avatar_tag.as_deref(),
                )
            })
            .collect();
        self.with_hall()
    }
}

/// Le voile d'attente EN DIRECT quand le groupe attend un AUTRE que moi : SyncPlay ne dit pas qui —
/// « Synchronisation… ». (Mon propre chargement a déjà son indicateur ; une pause voulue ne dit rien.)
fn direct_waiting(room: &WtRoomState) -> Option<WtLabel> {
    let waits_for_others = room.paused && room.pause_reason_is("buffering") && room.waiting_for_user_ids.is_empty();
    waits_for_others.then_some(WtLabel {
        key: "syncing",
        params: None,
    })
}

/// La vue de la séance EN DIRECT : la salle de l'adaptateur SyncPlay ; l'accès, s'il est su.
pub fn direct_view(context: &CoreContext, access: Option<WtAccess>) -> SessionView {
    // Rien de lancé encore : le titre choisi en créant le groupe se montre au programme.
    let mut room = direct::room(context);
    let self_id = context.session.user_id();
    let waits = choice_waits(room.as_ref(), self_id.as_deref(), direct::watches(context));
    let waiting = direct::program(context).filter(|_| room.is_some());
    if let Some(room) = room.as_mut().filter(|room| room.item_id.is_none()) {
        room.item_id.clone_from(&waiting);
    }
    let mut view = SessionView::of(Transport::Syncplay, self_id, room, access);
    (view.waiting_item_id, view.choice_waits) = (waiting, waits);
    // Le nom du compte : celui du groupe qu'il crée (« Groupe de … »).
    view.self_name = context.session.current().map(|session| session.user.name.clone());
    // Les invitations en direct : reçues (lues dans la liste des groupes), envoyées (portées par un groupe).
    if view.may_join {
        view.invites = invites::received(context);
        view.pending_invites = invites::pending(context);
    }
    view.waiting = view
        .waiting
        .take()
        .or_else(|| view.room.as_ref().and_then(direct_waiting));
    // SyncPlay ne nomme ses participants que par leur nom : l'annuaire leur rend leur photo.
    for row in &mut view.member_rows {
        if let Some(person) = invites::people::by_name(context, &row.member.username) {
            row.member.has_avatar = person.has_avatar();
            if !row.is_self {
                row.member.user_id = person.id;
            }
        }
    }
    view.with_photos(context)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_direct_a_group_that_waits_for_someone_else_says_it_is_synchronising() {
        let waiting = |reason: &str, for_me: bool| WtRoomState {
            paused: true,
            pause_reason: Some(reason.to_owned()),
            waiting_for_user_ids: if for_me { vec!["moi".to_owned()] } else { Vec::new() },
            ..WtRoomState::default()
        };
        assert_eq!(
            direct_waiting(&waiting("buffering", false)).map(|label| label.key),
            Some("syncing")
        );
        // Le groupe m'attend, MOI : mon chargement a son propre indicateur.
        assert_eq!(direct_waiting(&waiting("buffering", true)), None);
        // Une pause voulue, ou la lecture : rien à dire.
        assert_eq!(direct_waiting(&waiting("user", false)), None);
        assert_eq!(direct_waiting(&WtRoomState::default()), None);
    }
}
