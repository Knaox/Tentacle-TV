//! L'ADAPTATEUR SyncPlay ↔ moteur : le groupe de Jellyfin vu comme une salle.
//!
//! Dans un sens, chaque commande et chaque mise à jour de groupe fait un
//! NOUVEL état de salle (`epoch + 1`, compteur local : SyncPlay n'en a pas).
//! Dans l'autre, chaque message de séance du moteur devient zéro, un ou
//! plusieurs appels SyncPlay. Module pur : ni horloge ni réseau.

use super::super::constants::TICKS_PER_MS;
use super::super::model::{WtMember, WtRoomState};
use super::wire::{CommandKind, GroupState, GroupUpdate, SendCommand};

/// Un nouvel état de salle, et pourquoi (les causes du canal Tentacle).
#[derive(Clone, Debug, PartialEq)]
pub struct RoomChange {
    pub state: WtRoomState,
    pub cause: &'static str,
    /// Ce changement répond à une demande de CET appareil (SyncPlay ne nomme
    /// pas l'auteur d'une commande : il est reconnu à ce qui a été demandé).
    pub own: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SyncPlayAdapter {
    /// Le compte de cet appareil : son identifiant (celui du moteur) et son
    /// nom (le groupe ne nomme ses participants que par leur nom).
    pub(super) self_id: String,
    pub(super) self_name: String,
    /// L'appareil des jetons de seek (SyncPlay n'en a pas : ils sont rendus
    /// à l'écho d'un seek que cet appareil a demandé).
    pub(super) device: String,
    pub(super) group_id: Option<String>,
    pub(super) group_name: String,
    pub(super) participants: Vec<String>,
    pub(super) state: GroupState,
    /// Le groupe reprendra la lecture quand tous seront prêts.
    pub(super) resume: bool,
    pub(super) item_id: Option<String>,
    pub(super) playlist_item_id: Option<String>,
    pub(super) position_ticks: f64,
    pub(super) when_ms: f64,
    pub(super) paused: bool,
    /// Le serveur attend MON « prêt » : la salle m'attend sur sa position.
    pub(super) awaiting_ready: bool,
    pub(super) barrier_id: f64,
    pub(super) wait_cause: Option<&'static str>,
    pub(super) seek_token: Option<String>,
    /// Mes seeks demandés, du plus ancien au plus récent : (position, numéro).
    pub(super) own_seeks: Vec<(f64, f64)>,
    pub(super) seek_seq: f64,
    pub(super) epoch: f64,
    /// Mes demandes en attente d'écho : (sorte de commande, heure du serveur).
    pub(super) own_requests: Vec<(CommandKind, f64)>,
    /// Une file est attendue de Jellyfin (titre lancé ici, groupe retrouvé) : d'ici là, ce lecteur
    /// ne dit ni « je charge » ni « prêt » (voir `expect_queue`).
    pub(super) queue_expected: bool,
    /// Le groupe vient d'être retrouvé après une coupure : sa file redit un titre déjà connu.
    pub(super) restoring: bool,
}

impl SyncPlayAdapter {
    pub fn new(self_id: impl Into<String>, self_name: impl Into<String>, device: impl Into<String>) -> Self {
        Self {
            self_id: self_id.into(),
            self_name: self_name.into(),
            device: device.into(),
            paused: true,
            ..Self::default()
        }
    }

    /// Le nom du groupe de l'appareil (celui que son créateur lui a donné) ; rien hors d'un groupe.
    pub fn group_name(&self) -> Option<&str> {
        self.group_id.as_ref().map(|_| self.group_name.as_str())
    }

    /// La salle telle que le moteur la voit ; rien hors d'un groupe.
    pub fn room(&self) -> Option<WtRoomState> {
        let group_id = self.group_id.clone()?;
        let waiting = self.state == GroupState::Waiting || self.awaiting_ready;
        let members = self.participants.iter().map(|name| WtMember {
            // Le groupe ne dit que des noms : le mien porte mon identifiant.
            user_id: if *name == self.self_name {
                self.self_id.clone()
            } else {
                name.clone()
            },
            username: name.clone(),
            online: true,
            // Le groupe ne dit pas qui regarde : tous, dès qu'un titre est lancé ; personne avant.
            in_playback: self.item_id.is_some(),
            protocol_version: Some(2.0),
            ..WtMember::default()
        });
        Some(WtRoomState {
            group_id,
            // SyncPlay n'a pas d'hôte : personne ne l'est.
            host_user_id: String::new(),
            epoch: self.epoch,
            item_id: self.item_id.clone(),
            paused: self.paused,
            position_ticks: self.position_ticks,
            state_at_server_time: self.when_ms,
            pause_reason: self
                .paused
                .then(|| if waiting { "buffering" } else { "user" }.to_owned()),
            waiting_for_user_ids: if self.awaiting_ready {
                vec![self.self_id.clone()]
            } else {
                Vec::new()
            },
            members: members.collect(),
            barrier_id: self.awaiting_ready.then_some(self.barrier_id),
            wait_cause: self.wait_cause.filter(|_| waiting).map(str::to_owned),
            all_ready: self.item_id.as_ref().map(|_| !waiting),
            seek_token: self.seek_token.clone(),
            ..WtRoomState::default()
        })
    }

    fn changed(&mut self, cause: &'static str) -> Option<RoomChange> {
        self.epoch += 1.0;
        self.room().map(|state| RoomChange {
            state,
            cause,
            own: false,
        })
    }

    /// Le serveur attend mon « prêt » sur la position du groupe.
    fn expect_ready(&mut self, cause: &'static str) {
        self.awaiting_ready = true;
        self.barrier_id += 1.0;
        self.wait_cause = Some(cause);
        self.paused = true;
    }

    /// Une commande datée du serveur. `server_now_ms` : l'heure du serveur
    /// estimée à la réception.
    pub fn on_command(&mut self, command: &SendCommand, server_now_ms: f64) -> Option<RoomChange> {
        self.group_id.as_ref()?;
        let own = self.take_own_request(command.kind, server_now_ms);
        let change = self.apply_command(command, server_now_ms)?;
        Some(RoomChange { own, ..change })
    }

    fn apply_command(&mut self, command: &SendCommand, server_now_ms: f64) -> Option<RoomChange> {
        if let Some(position) = command.position_ticks {
            self.position_ticks = position;
        }
        self.when_ms = command.when_ms;
        match command.kind {
            CommandKind::Unpause => {
                self.paused = false;
                self.awaiting_ready = false;
                self.wait_cause = None;
                self.seek_token = None;
                self.state = GroupState::Playing;
                self.changed(if command.when_ms > server_now_ms {
                    "schedule"
                } else {
                    "play"
                })
            }
            CommandKind::Pause => {
                self.paused = true;
                self.seek_token = None;
                // Une pause datée dans le futur (« quand tu y seras ») vaut tout de suite :
                // ce lecteur ne dit jamais « prêt » en lecture.
                self.when_ms = command.when_ms.min(server_now_ms);
                self.changed("pause")
            }
            CommandKind::Seek => {
                // Tout le groupe se cale sur la cible, puis chacun dit « prêt ».
                self.resume = self.state == GroupState::Playing || (self.state == GroupState::Waiting && self.resume);
                self.state = GroupState::Waiting;
                // Le groupe attend mon « prêt » sur SON titre : une file qui n'est pas venue ne le retient plus.
                self.queue_expected = false;
                self.expect_ready("seek");
                let target = command.position_ticks.unwrap_or(self.position_ticks);
                self.seek_token = self
                    .own_seeks
                    .iter()
                    .rev()
                    .find(|(ticks, _)| *ticks == target)
                    .map(|(_, seq)| format!("{}:{seq}", self.device));
                self.changed("seek")
            }
            CommandKind::Stop => {
                self.item_id = None;
                self.playlist_item_id = None;
                self.paused = true;
                self.awaiting_ready = false;
                self.state = GroupState::Idle;
                (self.queue_expected, self.restoring) = (false, false);
                self.changed("sync")
            }
        }
    }

    /// Une mise à jour de groupe. `server_now_ms` : l'heure du serveur estimée.
    pub fn on_group_update(&mut self, update: &GroupUpdate, server_now_ms: f64) -> Option<RoomChange> {
        match update {
            GroupUpdate::GroupJoined {
                group_id,
                group_name,
                state,
                participants,
            } => {
                self.group_id = Some(group_id.clone());
                self.group_name.clone_from(group_name);
                self.participants.clone_from(participants);
                self.state = *state;
                self.paused = *state != GroupState::Playing;
                self.changed("join")
            }
            GroupUpdate::UserJoined { username } => {
                if !self.participants.contains(username) {
                    self.participants.push(username.clone());
                }
                self.changed("join")
            }
            GroupUpdate::UserLeft { username } => {
                // Mon compte, parti d'un AUTRE appareil (son téléphone, l'interface web) : moi, j'y suis toujours
                // — mon départ à moi se dit par `GroupLeft`.
                let self_name = &self.self_name;
                self.participants.retain(|name| name != username || name == self_name);
                self.changed("leave")
            }
            GroupUpdate::StateUpdate { state, reason } => {
                let before = self.state;
                let room_before = self.room();
                match (*state, reason.as_str()) {
                    (GroupState::Waiting, "Unpause") => self.resume = true,
                    (GroupState::Waiting, "Pause") => self.resume = false,
                    (GroupState::Waiting, _) if before != GroupState::Waiting => {
                        self.resume = before == GroupState::Playing;
                        self.wait_cause
                            .get_or_insert(if reason == "Seek" { "seek" } else { "buffering" });
                    }
                    _ => {}
                }
                self.state = *state;
                // Le groupe attend : il ne joue plus. Jellyfin n'envoie sa pause qu'aux
                // appareils PRÊTS — celui qui charge ne la reçoit pas. Sans ce gel, son
                // moteur poursuivrait une salle fantôme en lecture (et sauterait pour la
                // rattraper). La position est celle où le groupe en est à l'instant ;
                // une commande datée, si elle vient, dira l'exacte.
                if *state == GroupState::Waiting && !self.paused {
                    self.position_ticks += (server_now_ms - self.when_ms).max(0.0) * TICKS_PER_MS;
                    self.when_ms = server_now_ms;
                    self.paused = true;
                    return self.changed("buffering");
                }
                // Jellyfin fait suivre chaque commande d'une mise à jour d'état. Si elle ne
                // change RIEN à la salle, elle n'est pas rediffusée : un état de plus, reçu
                // pendant qu'un lecteur démarre sa reprise planifiée, la lui ferait reprendre
                // de zéro (pause, puis lecture en retard).
                (self.room() != room_before).then(|| self.changed("presence")).flatten()
            }
            GroupUpdate::PlayQueue {
                item_id,
                playlist_item_id,
                start_position_ticks,
                new_playlist,
                ..
            } => {
                // Le même titre relancé est un lancement ; redit après une coupure, non.
                let launched = *item_id != self.item_id || (*new_playlist && !self.restoring);
                (self.queue_expected, self.restoring) = (false, false);
                self.item_id.clone_from(item_id);
                self.playlist_item_id.clone_from(playlist_item_id);
                self.position_ticks = *start_position_ticks;
                self.when_ms = server_now_ms;
                self.seek_token = None;
                if item_id.is_some() {
                    // Nouveau titre, ou mon arrivée : le groupe attend que je sois chargé.
                    self.resume = true;
                    self.state = GroupState::Waiting;
                    self.expect_ready("buffering");
                }
                self.changed(if launched { "setItem" } else { "sync" })
            }
            GroupUpdate::Gone => {
                self.group_id = None;
                self.participants.clear();
                self.item_id = None;
                self.awaiting_ready = false;
                self.state = GroupState::Idle;
                (self.queue_expected, self.restoring) = (false, false);
                None
            }
        }
    }
}
