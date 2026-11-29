//! Le « PRÊT » du modèle SyncPlay — transcription de
//! `WaitingGroupState.HandleRequest(ReadyGroupRequest)` (Jellyfin 10.11.11) —
//! et ce qu'une session reçoit en entrant (`GroupJoined`, `PlayQueue`) ou en
//! demandant l'heure (`GET /GetUtcTime`).

use serde_json::{Value, json};

use super::super::constants::TICKS_PER_MS;
use super::super::syncplay::{SyncPlayCall, format_utc_ms, parse_utc_ms};
use super::syncplay_server::{
    DEFAULT_PING_MS, Kind, MAX_PLAYBACK_OFFSET_MS, Outbox, SyncPlayServer, TIME_SYNC_OFFSET_MS, To,
};

impl SyncPlayServer {
    /// Ce qu'une session reçoit en entrant : le groupe, puis la file de lecture.
    pub fn welcome(&self, names: &[&str], item_id: &str) -> Vec<Value> {
        let update = |kind: &str, data: Value| json!({ "MessageType": "SyncPlayGroupUpdate", "Data": { "GroupId": "g", "Type": kind, "Data": data } });
        vec![
            update(
                "GroupJoined",
                json!({ "GroupId": "g", "GroupName": "banc", "State": self.kind.name(), "Participants": names }),
            ),
            update(
                "PlayQueue",
                json!({
                    "Reason": "NewPlaylist", "PlayingItemIndex": 0, "StartPositionTicks": self.position_ticks as i64, "IsPlaying": self.is_playing(),
                    "Playlist": [{ "ItemId": item_id, "PlaylistItemId": self.playlist_item_id }]
                }),
            ),
        ]
    }

    /// `GET /GetUtcTime`.
    pub fn utc_time(now: f64) -> Value {
        json!({ "RequestReceptionTime": format_utc_ms(now), "ResponseTransmissionTime": format_utc_ms(now) })
    }

    /// `WaitingGroupState.HandleRequest(ReadyGroupRequest)`.
    pub(super) fn ready(&mut self, out: &mut Outbox, from: usize, call: &SyncPlayCall, now: f64) {
        let is_playing = call.body["IsPlaying"].as_bool().unwrap_or(false);
        let when = call.body["When"].as_str().and_then(parse_utc_ms).unwrap_or(now);
        // Le temps écoulé depuis l'heure dite par le client : ignoré si son horloge est trop loin, ou s'il est en pause.
        let mut elapsed_ms = now - when;
        if elapsed_ms.abs() > TIME_SYNC_OFFSET_MS || !is_playing {
            elapsed_ms = 0.0;
        }
        let request_ticks = call.body["PositionTicks"]
            .as_f64()
            .unwrap_or(0.0)
            .clamp(0.0, self.run_time_ticks);
        let mut delay_ticks = self.position_ticks - (request_ticks + elapsed_ms * TICKS_PER_MS);
        let max_offset_ticks = MAX_PLAYBACK_OFFSET_MS * TICKS_PER_MS;
        if self.resume {
            if !is_playing && delay_ticks.abs() > max_offset_ticks {
                // « Perdu » : la session reste en chargement, le serveur la recale.
                self.sessions[from].buffering = true;
                self.command(out, from, To::Current, "Seek", now, None);
                self.state_update(out, "Ready");
                return;
            }
            self.sessions[from].buffering = false;
            if self.is_buffering() {
                // D'autres chargent encore : « mets-toi en pause quand tu y seras ».
                self.command(
                    out,
                    from,
                    To::Current,
                    "Pause",
                    now,
                    Some(now + delay_ticks / TICKS_PER_MS),
                );
                return;
            }
            let ping_ticks = self.highest_ping() * 2.0 * TICKS_PER_MS;
            let to = if delay_ticks > ping_ticks {
                if is_playing { To::AllExceptCurrent } else { To::All }
            } else {
                // Tel que le serveur l'écrit : des TICKS comparés à 500 — le plancher de 500 ms ne joue pas.
                delay_ticks = ping_ticks.max(DEFAULT_PING_MS);
                To::All
            };
            self.last_activity = now + delay_ticks / TICKS_PER_MS;
            self.command(out, from, to, "Unpause", now, None);
            self.enter(Kind::Playing);
            self.state_update(out, "Ready");
            return;
        }
        if (self.position_ticks - request_ticks).abs() > max_offset_ticks {
            self.sessions[from].buffering = true;
            self.command(out, from, To::Current, "Seek", now, None);
            self.state_update(out, "Ready");
            return;
        }
        self.sessions[from].buffering = false;
        if self.is_buffering() {
            return;
        }
        let initial = self.initial;
        self.enter(Kind::Paused);
        if initial == Some(Kind::Playing) {
            // Tel que le serveur l'écrit : la position avance de la durée de l'attente.
            self.freeze(now);
            self.command(out, from, To::All, "Pause", now, None);
            self.state_update(out, "Pause");
        } else {
            self.command(out, from, To::All, "Pause", now, None);
            self.state_update(out, "Ready");
        }
    }
}
