//! Le MODÈLE du groupe SyncPlay de Jellyfin pour le banc de précision —
//! transcrit du code du serveur (10.11.11, commit `1fbd8739`) :
//! `Emby.Server.Implementations/SyncPlay/Group.cs` et
//! `MediaBrowser.Controller/SyncPlay/GroupStates/{Waiting,Playing,Paused}GroupState.cs`.
//!
//! Transcrit : pause, reprise (et ses deux délais), seek, « je charge »,
//! « prêt » (avec sa correction à 500 ms et son plancher comparé à des ticks),
//! ping, « ne m'attendez pas ». NON modélisé : l'état Idle, la file de lecture
//! (le titre est posé au départ), l'entrée et la sortie d'une session en cours
//! de séance, le balayage des groupes. Ses messages sont écrits en JSON comme
//! le serveur les écrit : le banc éprouve aussi leur lecture.

use serde_json::{Value, json};

use super::super::constants::TICKS_PER_MS;
use super::super::syncplay::{SyncPlayCall, format_utc_ms};

pub(super) const DEFAULT_PING_MS: f64 = 500.0;
pub(super) const TIME_SYNC_OFFSET_MS: f64 = 2_000.0;
pub(super) const MAX_PLAYBACK_OFFSET_MS: f64 = 500.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Waiting,
    Paused,
    Playing,
}

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Waiting => "Waiting",
            Self::Paused => "Paused",
            Self::Playing => "Playing",
        }
    }
}

pub(super) struct Session {
    pub(super) ping: f64,
    pub(super) buffering: bool,
    pub(super) ignore_wait: bool,
}

#[derive(Clone, Copy)]
pub(super) enum To {
    All,
    Current,
    AllExceptCurrent,
    AllReady,
}

/// Ce que le serveur envoie : (session destinataire, message du WebSocket).
pub type Outbox = Vec<(usize, Value)>;

pub struct SyncPlayServer {
    pub(super) sessions: Vec<Session>,
    pub(super) kind: Kind,
    /// `WaitingGroupState.ResumePlaying` et `InitialState` (posé au premier évènement de l'attente).
    pub(super) resume: bool,
    pub(super) initial: Option<Kind>,
    /// `PlayingGroupState.IgnoreBuffering` (après un départ forcé).
    pub(super) ignore_buffering: bool,
    pub(super) position_ticks: f64,
    /// `LastActivity` (ms) — dans le futur pendant le délai d'une reprise.
    pub(super) last_activity: f64,
    pub(super) run_time_ticks: f64,
    pub(super) playlist_item_id: String,
}

impl SyncPlayServer {
    /// Un groupe dont le titre vient d'être lancé à `start_ticks` : il attend
    /// que toutes ses sessions soient prêtes, puis jouera.
    pub fn new(sessions: usize, start_ticks: f64, now: f64) -> Self {
        Self {
            sessions: (0..sessions)
                .map(|_| Session {
                    ping: DEFAULT_PING_MS,
                    buffering: true,
                    ignore_wait: false,
                })
                .collect(),
            kind: Kind::Waiting,
            resume: true,
            initial: Some(Kind::Playing),
            ignore_buffering: false,
            position_ticks: start_ticks,
            last_activity: now,
            run_time_ticks: 3.0 * 3_600.0 * 10_000_000.0,
            playlist_item_id: "pl-1".to_owned(),
        }
    }

    pub fn is_playing(&self) -> bool {
        self.kind == Kind::Playing
    }

    pub(super) fn highest_ping(&self) -> f64 {
        self.sessions
            .iter()
            .map(|session| session.ping)
            .fold(f64::MIN, f64::max)
    }

    pub(super) fn is_buffering(&self) -> bool {
        self.sessions
            .iter()
            .any(|session| session.buffering && !session.ignore_wait)
    }

    fn set_all_buffering(&mut self, buffering: bool) {
        for session in &mut self.sessions {
            session.buffering = buffering;
        }
    }

    /// Entre dans un état : une attente neuve ne reprend pas et n'a pas d'origine.
    pub(super) fn enter(&mut self, kind: Kind) {
        if kind == Kind::Waiting && self.kind != Kind::Waiting {
            self.resume = false;
            self.initial = None;
        }
        if kind == Kind::Playing {
            self.ignore_buffering = false;
        }
        self.kind = kind;
    }

    fn targets(&self, from: usize, to: To) -> Vec<usize> {
        (0..self.sessions.len())
            .filter(|index| match to {
                To::All => true,
                To::Current => *index == from,
                To::AllExceptCurrent => *index != from,
                To::AllReady => !self.sessions[*index].buffering,
            })
            .collect()
    }

    /// `NewSyncPlayCommand` : `When` vaut `LastActivity`, sauf heure donnée.
    pub(super) fn command(&self, out: &mut Outbox, from: usize, to: To, kind: &str, now: f64, when: Option<f64>) {
        let data = json!({
            "GroupId": "g", "PlaylistItemId": self.playlist_item_id, "When": format_utc_ms(when.unwrap_or(self.last_activity)),
            "PositionTicks": self.position_ticks as i64, "Command": kind, "EmittedAt": format_utc_ms(now)
        });
        for session in self.targets(from, to) {
            out.push((session, json!({ "MessageType": "SyncPlayCommand", "Data": data })));
        }
    }

    pub(super) fn state_update(&self, out: &mut Outbox, reason: &str) {
        let data =
            json!({ "GroupId": "g", "Type": "StateUpdate", "Data": { "State": self.kind.name(), "Reason": reason } });
        for session in 0..self.sessions.len() {
            out.push((session, json!({ "MessageType": "SyncPlayGroupUpdate", "Data": data })));
        }
    }

    /// Fige le groupe à sa position extrapolée (rien si la reprise n'a pas encore eu lieu).
    pub(super) fn freeze(&mut self, now: f64) {
        self.position_ticks += (now - self.last_activity).max(0.0) * TICKS_PER_MS;
        self.last_activity = now;
    }

    /// `PlayingGroupState.HandleRequest(UnpauseGroupRequest)` : la reprise planifiée.
    fn unpause(&mut self, out: &mut Outbox, from: usize, now: f64, prev: Kind) {
        if prev == Kind::Playing {
            self.command(out, from, To::Current, "Unpause", now, None);
            return;
        }
        let delay_ms = (self.highest_ping() * 2.0).max(DEFAULT_PING_MS);
        self.last_activity = now + delay_ms;
        self.command(out, from, To::All, "Unpause", now, None);
        self.state_update(out, "Unpause");
    }

    /// Une demande d'une session → ce que le serveur envoie.
    pub fn handle(&mut self, from: usize, call: &SyncPlayCall, now: f64) -> Outbox {
        let mut out = Outbox::new();
        let prev = self.kind;
        let note_initial = |server: &mut Self| {
            if server.initial.is_none() {
                server.initial = Some(prev);
            }
        };
        match call.path {
            "/SyncPlay/Ping" => self.sessions[from].ping = call.body["Ping"].as_f64().unwrap_or(DEFAULT_PING_MS),
            "/SyncPlay/SetIgnoreWait" => {
                self.sessions[from].ignore_wait = call.body["IgnoreWait"].as_bool().unwrap_or(false)
            }
            "/SyncPlay/Unpause" => match prev {
                Kind::Paused | Kind::Playing => {
                    self.enter(Kind::Playing);
                    self.unpause(&mut out, from, now, prev);
                }
                // Une attente qui reprendra : le départ est FORCÉ, sans attendre les autres.
                Kind::Waiting if self.resume => {
                    self.set_all_buffering(false);
                    self.enter(Kind::Playing);
                    self.ignore_buffering = true;
                    self.unpause(&mut out, from, now, prev);
                }
                Kind::Waiting => {
                    self.resume = true;
                    self.state_update(&mut out, "Unpause");
                }
            },
            "/SyncPlay/Pause" => match prev {
                Kind::Playing => {
                    self.enter(Kind::Paused);
                    self.freeze(now);
                    self.command(&mut out, from, To::All, "Pause", now, None);
                    self.state_update(&mut out, "Pause");
                }
                Kind::Paused => self.command(&mut out, from, To::Current, "Pause", now, None),
                Kind::Waiting => {
                    self.resume = false;
                    self.state_update(&mut out, "Pause");
                }
            },
            "/SyncPlay/Seek" => {
                self.enter(Kind::Waiting);
                note_initial(self);
                match prev {
                    Kind::Playing => self.resume = true,
                    Kind::Paused => self.resume = false,
                    Kind::Waiting => {}
                }
                self.position_ticks = call.body["PositionTicks"]
                    .as_f64()
                    .unwrap_or(0.0)
                    .clamp(0.0, self.run_time_ticks);
                self.last_activity = now;
                self.command(&mut out, from, To::All, "Seek", now, None);
                self.set_all_buffering(true);
                self.state_update(&mut out, "Seek");
            }
            "/SyncPlay/Buffering" => {
                if prev == Kind::Playing && self.ignore_buffering {
                    return out;
                }
                self.enter(Kind::Waiting);
                note_initial(self);
                match prev {
                    Kind::Playing => {
                        self.resume = true;
                        self.sessions[from].buffering = true;
                        self.freeze(now);
                        self.command(&mut out, from, To::AllReady, "Pause", now, None);
                    }
                    Kind::Paused => {
                        self.resume = false;
                        self.sessions[from].buffering = true;
                        self.command(&mut out, from, To::Current, "Pause", now, None);
                    }
                    Kind::Waiting => {
                        self.sessions[from].buffering = true;
                        if !self.resume {
                            self.command(&mut out, from, To::Current, "Pause", now, None);
                        }
                    }
                }
                self.state_update(&mut out, "Buffer");
            }
            "/SyncPlay/Ready" => match prev {
                Kind::Playing => self.command(&mut out, from, To::Current, "Unpause", now, None),
                Kind::Paused => self.command(&mut out, from, To::Current, "Pause", now, None),
                Kind::Waiting => {
                    note_initial(self);
                    self.ready(&mut out, from, call, now);
                }
            },
            _ => {}
        }
        out
    }
}
