//! La PARITÉ DE TRACE du moteur : les traces consignées par le banc
//! TypeScript (`engineTrace.parity.test.ts` — le VRAI crochet
//! `useGroupSyncEngine`, deux clients, horloges décalées, réseau à gigue)
//! sont rejouées ici. Le moteur porté reçoit les mêmes entrées aux mêmes
//! heures et doit adresser au lecteur les mêmes lectures et les mêmes
//! commandes, dans le même ordre, et envoyer les mêmes messages.
//!
//! Forme d'une entrée : voir `engineRig.parity.test.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::clock_sync::ClockSync;
use super::super::js_num::to_wire_json;
use super::super::messages::WtServerMessage;
use super::super::model::WtRoomState;
use super::super::room_state::is_stale_room_state;
use super::super::{close, parity_eq};
use super::{EngineOutput, EngineProps, Env, PlayerPort, Precision, Step, SyncEngine};
use crate::parity;

#[derive(Serialize, Deserialize)]
struct Recorded {
    traces: Vec<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mount {
    room: WtRoomState,
    item_id: String,
    self_id: String,
    device: String,
    precision: Precision,
    bare: bool,
    claim_start_seconds: Option<f64>,
}

/// Le lecteur du rejeu : il rend ce que le lecteur d'origine a rendu, et
/// vérifie que le moteur lui demande la même chose, dans le même ordre.
struct ReplayPlayer<'a> {
    /// Les lectures et commandes consignées pour cette entrée, dans l'ordre.
    calls: std::slice::Iter<'a, Vec<Value>>,
    precision: Precision,
    bare: bool,
    errors: Vec<String>,
}

impl ReplayPlayer<'_> {
    fn next(&mut self, kind: &str, method: &str, arg: Option<f64>) -> Option<Value> {
        let Some(entry) = self.calls.next() else {
            self.errors.push(format!("appel en trop : {kind} {method} {arg:?}"));
            return None;
        };
        let value_index = if kind == "r" { 3 } else { 2 };
        let same_arg = match (arg, entry.get(value_index).and_then(Value::as_f64)) {
            (Some(got), Some(recorded)) => close(got, recorded),
            (None, None) => true,
            _ => false,
        };
        if entry[0] != kind || entry[1] != method || !same_arg {
            self.errors
                .push(format!("attendu {entry:?}, le moteur fait : {kind} {method} {arg:?}"));
            return None;
        }
        entry.get(2).cloned()
    }

    fn read_bool(&mut self, method: &str, arg: Option<f64>) -> bool {
        self.next("r", method, arg)
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }
}

impl PlayerPort for ReplayPlayer<'_> {
    fn precision(&mut self) -> Precision {
        self.precision
    }
    fn play(&mut self) {
        self.next("c", "play", None);
    }
    fn pause(&mut self) {
        self.next("c", "pause", None);
    }
    fn seek_to(&mut self, seconds: f64) {
        self.next("c", "seek", Some(seconds));
    }
    fn position_seconds(&mut self) -> f64 {
        self.next("r", "pos", None)
            .and_then(|value| value.as_f64())
            .unwrap_or(f64::NAN)
    }
    fn is_paused(&mut self) -> bool {
        self.read_bool("paused", None)
    }
    fn set_rate(&mut self, rate: f64) {
        self.next("c", "rate", Some(rate));
    }
    fn cancel_auto_next(&mut self) {
        if !self.bare {
            self.next("c", "cancelAutoNext", None);
        }
    }
    fn is_media_ready(&mut self) -> Option<bool> {
        (!self.bare).then(|| self.read_bool("ready", None))
    }
    fn is_seeking(&mut self) -> Option<bool> {
        (!self.bare).then(|| self.read_bool("seeking", None))
    }
    fn is_settled_at(&mut self, target_seconds: f64) -> Option<bool> {
        (!self.bare).then(|| self.read_bool("settled", Some(target_seconds)))
    }
    fn prime_gesture(&mut self) {
        if !self.bare {
            self.next("c", "prime", None);
        }
    }
}

/// Ce que le moteur a sorti, sous la forme consignée par le banc.
fn recorded_form(output: &EngineOutput) -> Value {
    match output {
        EngineOutput::Send(message) => {
            let wire: Value = serde_json::from_str(&to_wire_json(message).unwrap()).unwrap();
            serde_json::json!(["o", "send", wire])
        }
        EngineOutput::SampleClock => serde_json::json!(["o", "sampleClock"]),
        EngineOutput::SetClockSampling(cadence) => serde_json::json!(["o", "clockSampling", cadence]),
    }
}

/// Rejoue la trace d'UN client ; rend le nombre d'entrées jouées.
fn replay(name: &str, trace: &[String]) -> usize {
    let entries: Vec<Vec<Value>> = trace.iter().map(|line| serde_json::from_str(line).unwrap()).collect();
    let mut engine: Option<SyncEngine> = None;
    let mut mount: Option<Mount> = None;
    let mut clock = ClockSync::default();
    let mut socket_open = true;
    let mut index = 0;
    while index < entries.len() {
        let entry = &entries[index];
        assert_eq!(
            entry[0], "i",
            "{name} : entrée {index} hors d'une entrée du moteur : {entry:?}"
        );
        let end = entries[index + 1..]
            .iter()
            .position(|next| next[0] == "i")
            .map_or(entries.len(), |at| index + 1 + at);
        let segment = &entries[index + 1..end];
        let calls: Vec<Vec<Value>> = segment.iter().filter(|e| e[0] == "r" || e[0] == "c").cloned().collect();
        let expected_out: Vec<&Vec<Value>> = segment.iter().filter(|e| e[0] == "o" && e[1] != "ret").collect();
        let expected_ret = segment
            .iter()
            .find(|e| e[0] == "o" && e[1] == "ret")
            .and_then(|e| e[2].as_bool());

        let (now, kind, payload) = (entry[1].as_f64().unwrap(), entry[3].as_str().unwrap(), entry.get(4));
        if kind == "mount" {
            let mounted: Mount = serde_json::from_value(payload.unwrap().clone()).unwrap();
            engine = Some(SyncEngine::new(mounted.device.clone()));
            mount = Some(mounted);
        }
        if kind == "status" {
            socket_open = payload.unwrap().as_bool().unwrap();
        }
        if kind == "claim" {
            mount.as_mut().unwrap().claim_start_seconds = payload.unwrap().as_f64();
        }
        let (engine, mounted) = (engine.as_mut().unwrap(), mount.as_mut().unwrap());
        let mut player = ReplayPlayer {
            calls: calls.iter(),
            precision: mounted.precision,
            bare: mounted.bare,
            errors: Vec::new(),
        };
        let mut out = Vec::new();
        let env = Env {
            now,
            perf_now: entry[2].as_f64().unwrap(),
            socket_open,
            clock_offset_ms: clock.offset_ms(now),
            clock_rtt_ms: clock.rtt_ms(now),
        };
        let props = |room: &WtRoomState| EngineProps {
            room: Some(room.clone()),
            is_in_group: true,
            self_id: Some(mounted.self_id.clone()),
            item_id: Some(mounted.item_id.clone()),
            claim_start_seconds: mounted.claim_start_seconds,
        };
        let mut step = Step {
            env,
            player: Some(&mut player),
            out: &mut out,
        };
        let mut ret = None;
        match kind {
            "mount" | "claim" => engine.render(props(&mounted.room), &mut step),
            "fatal" => engine.notify_fatal_error(&mut step),
            "autoNextDismiss" => engine.notify_auto_next_dismiss(&mut step),
            "skipDismiss" => engine.notify_skip_intro_dismiss(payload.unwrap().as_str().unwrap(), &mut step),
            "timer" => {
                let due = engine.next_due();
                assert_eq!(
                    due,
                    Some(now),
                    "{name} : minuterie à {now} côté TypeScript, échéance {due:?} ici (entrée {index})"
                );
                engine.advance_one(&mut step);
            }
            "pong" => {
                let pong = payload.unwrap();
                clock.record(pong[0].as_f64().unwrap(), pong[1].as_f64().unwrap(), now);
            }
            "msg" => {
                let message = WtServerMessage::parse(payload.unwrap());
                engine.on_socket_message(&message, &mut step);
                if let WtServerMessage::State { state, .. } = message
                    && !is_stale_room_state(Some(&mounted.room), &state)
                {
                    mounted.room = *state;
                    engine.render(props(&mounted.room), &mut step);
                }
            }
            "buffering" => {
                let args = payload.unwrap();
                engine.notify_buffering(args[0].as_bool().unwrap(), args[1].as_f64(), &mut step);
            }
            "playState" => engine.notify_play_state(payload.unwrap().as_bool().unwrap(), false, &mut step),
            "seeked" => {
                let args = payload.unwrap();
                engine.notify_seek(args[0].as_f64().unwrap(), args[1].as_bool().unwrap(), &mut step);
            }
            "status" => engine.on_socket_status(socket_open, &mut step),
            "requestPlay" => ret = Some(engine.request_play(&mut step)),
            "unmount" => engine.unmount(&mut step),
            other => panic!("{name} : entrée inconnue « {other} »"),
        }
        let left: Vec<_> = player.calls.collect();
        assert!(
            player.errors.is_empty(),
            "{name}, entrée {index} ({kind} à {now}) : {:?}",
            player.errors
        );
        assert!(
            left.is_empty(),
            "{name}, entrée {index} ({kind} à {now}) : le moteur n'a pas fait {left:?}"
        );
        let got_out: Vec<Value> = out.iter().map(recorded_form).collect();
        let same_out = got_out.len() == expected_out.len()
            && got_out
                .iter()
                .zip(&expected_out)
                .all(|(got, expected)| parity_eq(got, &Value::Array((*expected).clone())));
        assert!(
            same_out,
            "{name}, entrée {index} ({kind} à {now}) : sorti {got_out:?}, attendu {expected_out:?}"
        );
        assert_eq!(
            ret, expected_ret,
            "{name}, entrée {index} : réponse de la lecture demandée"
        );
        index = end;
    }
    entries.len()
}

#[test]
fn the_engine_replays_the_typescript_traces_step_for_step() {
    let cases = parity::load::<Value, Recorded>("watch_together/engine_trace.cases.json");
    assert!(cases.len() >= 9, "le jeu de scénarios est trop mince");
    let mut played = 0;
    for case in &cases {
        for (client, trace) in case.expected.traces.iter().enumerate() {
            played += replay(&format!("{} — client {client}", case.name), trace);
        }
    }
    assert!(played > 12_000, "trop peu d'entrées rejouées : {played}");
}
