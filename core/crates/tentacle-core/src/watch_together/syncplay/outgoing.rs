//! Du moteur VERS SyncPlay : chaque message de séance devient zéro, un ou
//! plusieurs appels `POST /SyncPlay/…` (voir `mod.rs` pour ce que le serveur
//! en fait). Ce que SyncPlay ne sait pas dire ne part pas.

use serde_json::json;

use super::super::js_num::js_round;
use super::super::messages::WtClientMessage;
use super::adapter::SyncPlayAdapter;
use super::time::format_utc_ms;
use super::wire::{CommandKind, GroupState, SyncPlayCall};

/// Le délai d'une reprise planifiée par le serveur Tentacle : l'aller-retour
/// du membre le plus lent plus une marge, borné (`WT_SCHEDULE_*` du serveur).
const RESUME_LEAD_MARGIN_MS: f64 = 100.0;
const RESUME_LEAD_MIN_MS: f64 = 180.0;
const RESUME_LEAD_MAX_MS: f64 = 900.0;

/// La file du groupe devient ce titre.
pub const SET_NEW_QUEUE: &str = "/SyncPlay/SetNewQueue";

/// Au-delà, une commande reçue n'est plus tenue pour l'écho d'une demande (ms).
const OWN_REQUEST_ECHO_MS: f64 = 3_000.0;

/// Le groupe n'a plus de titre : qui le rejoint n'y est mené à rien.
pub fn empty_queue() -> SyncPlayCall {
    SyncPlayCall::new("/SyncPlay/Stop", json!({}))
}

/// « Ne m'attendez pas » (aucun lecteur ouvert ici), ou « attendez-moi ».
fn ignore_wait(ignore: bool) -> SyncPlayCall {
    SyncPlayCall::new("/SyncPlay/SetIgnoreWait", json!({ "IgnoreWait": ignore }))
}

impl SyncPlayAdapter {
    /// Lancer un titre pour le groupe. « Attendez-moi » part d'ABORD : le lecteur d'avant vient de se
    /// fermer (« ne m'attendez pas ») et ceux des autres se ferment à la réception ; sans personne à
    /// attendre, Jellyfin lançait la lecture avant que quiconque ait chargé.
    pub fn launch(&mut self, item_id: &str, start_position_ticks: f64) -> Vec<SyncPlayCall> {
        self.expect_queue();
        let queue = json!({ "PlayingQueue": [item_id], "PlayingItemPosition": 0, "StartPositionTicks": start_position_ticks as i64 });
        vec![ignore_wait(false), SyncPlayCall::new(SET_NEW_QUEUE, queue)]
    }

    /// Cette commande est-elle l'écho d'une de mes demandes ? (elle est alors soldée)
    pub(super) fn take_own_request(&mut self, kind: CommandKind, server_now_ms: f64) -> bool {
        self.own_requests
            .retain(|(_, at)| server_now_ms - at < OWN_REQUEST_ECHO_MS);
        match self.own_requests.iter().position(|(requested, _)| *requested == kind) {
            Some(index) => {
                self.own_requests.remove(index);
                true
            }
            None => false,
        }
    }

    /// Une file va arriver de Jellyfin. D'ici là, les rapports de ce lecteur se taisent : ils porteraient
    /// l'ANCIEN titre, et Jellyfin, qui les écarte, oublie au passage que le groupe devait reprendre —
    /// tous restaient en pause sur la première image (banc du 24/12). La file arrivée, le moteur se dit
    /// prêt de lui-même (barrière).
    pub fn expect_queue(&mut self) {
        self.queue_expected = true;
    }

    /// Jellyfin n'a pas répondu par une file : le titre est REFUSÉ au groupe (sans un mot de sa part).
    /// Vrai une seule fois par lancement.
    pub fn queue_refused(&mut self) -> bool {
        std::mem::take(&mut self.queue_expected)
    }

    /// Une file est attendue de Jellyfin, pas encore venue.
    pub fn queue_expected(&self) -> bool {
        self.queue_expected
    }

    /// Les appels qui font RETROUVER son groupe à un appareil que Jellyfin en a sorti (sa socket est
    /// tombée) ; `watching` : un lecteur est ouvert ici — sans quoi le groupe ne l'attend pas.
    pub fn restore(&mut self, watching: bool) -> Vec<SyncPlayCall> {
        let Some(group_id) = self.group_id.clone() else {
            return Vec::new();
        };
        self.restoring = true;
        self.queue_expected = true;
        let mut calls = vec![SyncPlayCall::new("/SyncPlay/Join", json!({ "GroupId": group_id }))];
        if !watching {
            calls.push(ignore_wait(true));
        }
        calls
    }

    /// Un message de séance du moteur → les appels SyncPlay qui le portent.
    /// Ce que SyncPlay ne sait pas dire (chat, refus partagés, décompte de
    /// saut…) ne donne rien. `server_now_ms` : l'heure du serveur estimée.
    pub fn translate(&mut self, message: &WtClientMessage, server_now_ms: f64) -> Vec<SyncPlayCall> {
        if self.group_id.is_none() {
            return Vec::new();
        }
        let when = || format_utc_ms(server_now_ms);
        match message {
            WtClientMessage::Buffering { .. } if self.queue_expected => Vec::new(),
            WtClientMessage::Buffering {
                buffering,
                position_ticks,
                ..
            } => {
                let Some(playlist_item_id) = self.playlist_item_id.clone() else {
                    return Vec::new();
                };
                let position = position_ticks.unwrap_or(self.position_ticks);
                if *buffering {
                    // « Je charge » AVEC une position veut dire : gelez la salle ICI et
                    // attendez-moi (le lecteur en difficulté ne bouge pas, les autres se
                    // recalent sur lui). SyncPlay le dit par un seek à cette position : tout
                    // le groupe s'y cale et attend les « prêt », le mien compris. Son
                    // `Buffering`, lui, gèle le groupe là où le SERVEUR en est.
                    if let Some(frozen) = position_ticks.filter(|_| self.state != GroupState::Waiting) {
                        self.own_requests.push((CommandKind::Seek, server_now_ms));
                        return vec![SyncPlayCall::new(
                            "/SyncPlay/Seek",
                            json!({ "PositionTicks": frozen as i64 }),
                        )];
                    }
                    return vec![SyncPlayCall::report(
                        "/SyncPlay/Buffering",
                        when(),
                        position,
                        &playlist_item_id,
                    )];
                }
                self.awaiting_ready = false;
                vec![SyncPlayCall::report(
                    "/SyncPlay/Ready",
                    when(),
                    position,
                    &playlist_item_id,
                )]
            }
            // Une attente qui reprendra d'elle-même : un `Unpause` y FORCERAIT le
            // départ sans les autres. La lecture aura lieu à la fin de l'attente.
            WtClientMessage::Play { .. } if self.state == GroupState::Waiting && self.resume => Vec::new(),
            WtClientMessage::Play { .. } => {
                self.own_requests.push((CommandKind::Unpause, server_now_ms));
                vec![SyncPlayCall::new("/SyncPlay/Unpause", json!({}))]
            }
            // La pause de Jellyfin fige le groupe là où le SERVEUR en est quand il la
            // reçoit ; chaque lecteur reste alors à quelques dizaines de ms de part et
            // d'autre, et repart de là (mesuré au banc : ~28 ms d'écart après une pause
            // brève). Avec le serveur Tentacle, la salle se met en pause à la position du
            // lecteur qui met en pause : un seek sur cette position, juste après, y cale
            // tout le groupe (il reste en pause : l'attente d'un groupe en pause ne reprend pas).
            WtClientMessage::Pause { position_ticks } => {
                self.own_requests.push((CommandKind::Pause, server_now_ms));
                self.own_requests.push((CommandKind::Seek, server_now_ms));
                vec![
                    SyncPlayCall::new("/SyncPlay/Pause", json!({})),
                    SyncPlayCall::new("/SyncPlay/Seek", json!({ "PositionTicks": *position_ticks as i64 })),
                ]
            }
            WtClientMessage::Seek { position_ticks, .. } => {
                self.own_requests.push((CommandKind::Seek, server_now_ms));
                self.seek_seq += 1.0;
                self.own_seeks.push((*position_ticks, self.seek_seq));
                if self.own_seeks.len() > 8 {
                    self.own_seeks.remove(0);
                }
                vec![SyncPlayCall::new(
                    "/SyncPlay/Seek",
                    json!({ "PositionTicks": *position_ticks as i64 }),
                )]
            }
            WtClientMessage::SetItem {
                item_id,
                start_position_ticks,
                ..
            } => self.launch(item_id, start_position_ticks.unwrap_or(0.0)),
            // Le « ping » de cet appareil : Jellyfin en tire le délai des reprises (deux
            // fois le plus grand). À la sortie d'une attente ce délai n'a pas de plancher :
            // mesuré au banc, il arrive sous le temps de démarrage d'un lecteur, qui part
            // alors en retard d'autant. L'appareil annonce donc le ping qui donne le délai
            // du serveur Tentacle : aller-retour + marge, borné.
            WtClientMessage::Tick { rtt_ms: Some(rtt), .. } => {
                let lead_ms = (*rtt + RESUME_LEAD_MARGIN_MS).clamp(RESUME_LEAD_MIN_MS, RESUME_LEAD_MAX_MS);
                vec![SyncPlayCall::new(
                    "/SyncPlay/Ping",
                    json!({ "Ping": js_round(lead_ms / 2.0) as i64 }),
                )]
            }
            // Hors de la lecture (lecteur fermé, titre illisible) : le groupe ne m'attend plus.
            WtClientMessage::Presence { in_playback, .. } => vec![ignore_wait(!*in_playback)],
            WtClientMessage::PlaybackError { .. } => vec![ignore_wait(true)],
            _ => Vec::new(),
        }
    }
}
