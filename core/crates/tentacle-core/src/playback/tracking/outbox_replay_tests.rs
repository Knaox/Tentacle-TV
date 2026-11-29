//! La file persistée des rapports contre le TypeScript : les scénarios des
//! cas communs sont rejoués geste par geste, et le TEXTE du stockage doit
//! être le même après chacun.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::parity;
use crate::playback::trickplay::testing::assert_json;

const START: f64 = 1_000_000.0;

/// Un geste d'un scénario des cas communs.
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Op {
    Configure,
    Owner {
        owner: Option<OutboxOwner>,
    },
    Advance {
        ms: f64,
    },
    Store {
        raw: Option<String>,
    },
    Live {
        state: TrackingPlaybackState,
        edge: bool,
    },
    Stop {
        state: TrackingPlaybackState,
    },
    #[serde(rename_all = "camelCase")]
    Settle {
        item_id: String,
        recorded_at: f64,
    },
    #[serde(rename_all = "camelCase")]
    Flush {
        last_played_at: BTreeMap<String, Value>,
        send_stop: BTreeMap<String, bool>,
        during: BTreeMap<String, Vec<Op>>,
    },
}

/// L'hôte du scénario : la file, le stockage, la session, l'horloge.
struct Rig {
    outbox: PlaybackOutbox,
    storage: Option<String>,
    owner: Option<OutboxOwner>,
    now: f64,
}

impl Rig {
    /// Joue un geste simple ; rend ce que le TypeScript en rend.
    fn apply(&mut self, op: &Op) -> Value {
        let before = self.outbox.stored();
        let ret = match op {
            Op::Configure => {
                self.outbox = PlaybackOutbox::new();
                self.outbox.read(self.storage.as_deref());
                return Value::Null;
            }
            Op::Store { raw } => {
                self.storage = raw.clone();
                self.outbox.read(raw.as_deref());
                return Value::Null;
            }
            Op::Owner { owner } => {
                self.owner = owner.clone();
                Value::Null
            }
            Op::Advance { ms } => {
                self.now += ms;
                Value::Null
            }
            Op::Live { state, edge } => {
                let owner = self.owner.as_ref();
                self.outbox.note_live(state.clone(), owner, *edge, self.now);
                Value::Null
            }
            Op::Stop { state } => json!(self.outbox.note_stop(state.clone(), self.owner.as_ref(), self.now)),
            Op::Settle { item_id, recorded_at } => {
                self.outbox.settle(item_id, *recorded_at);
                Value::Null
            }
            Op::Flush { .. } => panic!("un vidage ne se joue pas pendant un vidage"),
        };
        self.write_if_changed(before);
        ret
    }

    /// Le TypeScript n'écrit le stockage que quand la file change.
    fn write_if_changed(&mut self, before: Option<String>) {
        let after = self.outbox.stored();
        if after != before {
            self.storage = after;
        }
    }

    /// Ce qu'on relève après un geste : ce qu'il rend, le stockage, les titres.
    fn outcome(&self, ret: Value, external: bool) -> Value {
        // Un contenu écrit de l'extérieur n'est pas celui de la file : pas comparé.
        let stored = if external {
            json!("(écrit de l'extérieur)")
        } else {
            json!(self.storage)
        };
        json!({ "ret": ret, "stored": stored, "keys": self.outbox.entries().keys() })
    }

    fn flush(
        &mut self,
        last_played_at: &BTreeMap<String, Value>,
        send_stop: &BTreeMap<String, bool>,
        during: &BTreeMap<String, Vec<Op>>,
    ) -> Value {
        let mut asked = Vec::new();
        let mut sent = Vec::new();
        let before = self.outbox.stored();
        let mut flush = OutboxFlush::start(&self.outbox, self.owner.as_ref());
        let mut step = flush.advance(&mut self.outbox, self.now);
        self.write_if_changed(before);
        let result = loop {
            let (key, item_id) = match &step {
                OutboxFlushStep::Done { result } => break *result,
                OutboxFlushStep::LastPlayedAt { item_id } => (format!("lastPlayedAt:{item_id}"), item_id.clone()),
                OutboxFlushStep::SendStop { item_id, .. } => (format!("sendStop:{item_id}"), item_id.clone()),
            };
            // Ce qui arrive pendant que le vidage attend le serveur.
            for nested in during.get(&key).map(Vec::as_slice).unwrap_or_default() {
                self.apply(nested);
            }
            let before = self.outbox.stored();
            step = if matches!(step, OutboxFlushStep::LastPlayedAt { .. }) {
                asked.push(item_id.clone());
                flush.last_played(&mut self.outbox, answer_of(last_played_at.get(&item_id)), self.now)
            } else {
                sent.push(item_id.clone());
                let taken = send_stop.get(&item_id).copied().unwrap_or(true);
                flush.stop_sent(&mut self.outbox, taken, self.now)
            };
            self.write_if_changed(before);
        };
        let mut outcome = self.outcome(json!(result), false);
        outcome["asked"] = json!(asked);
        outcome["sent"] = json!(sent);
        outcome
    }
}

/// La réponse du scénario : un instant, `null` (jamais lu), « gone », « throw ».
fn answer_of(answer: Option<&Value>) -> OutboxLastPlayed {
    match answer {
        None | Some(Value::Null) => OutboxLastPlayed::Never,
        Some(Value::String(text)) if text == "gone" => OutboxLastPlayed::Gone,
        Some(Value::String(_)) => OutboxLastPlayed::Unreachable,
        Some(at) => OutboxLastPlayed::At {
            at: at.as_f64().unwrap(),
        },
    }
}

#[test]
fn the_outbox_matches_the_typescript_rule_on_the_shared_scenarios() {
    let cases = parity::load::<Vec<Op>, Value>("playback/tracking.outbox.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    let mut steps = 0;
    for case in cases {
        let mut rig = Rig {
            outbox: PlaybackOutbox::new(),
            storage: None,
            owner: Some(OutboxOwner {
                user_id: "u1".to_owned(),
                device_id: "tv1".to_owned(),
            }),
            now: START,
        };
        let outcomes: Vec<Value> = case
            .input
            .iter()
            .map(|op| match op {
                Op::Flush {
                    last_played_at,
                    send_stop,
                    during,
                } => rig.flush(last_played_at, send_stop, during),
                _ => {
                    let ret = rig.apply(op);
                    rig.outcome(ret, matches!(op, Op::Store { .. }))
                }
            })
            .collect();
        steps += outcomes.len();
        assert_json(&outcomes, &case.expected, &case.name);
    }
    assert!(steps >= 400, "trop peu de gestes rejoués : {steps}");
}

#[test]
fn the_constants_are_those_of_the_typescript() {
    let cases = parity::load::<Value, Value>("playback/tracking.outboxConstants.cases.json");
    let actual = json!({
        "key": OUTBOX_KEY,
        "liveNoteMs": LIVE_NOTE_MS,
        "maxAgeMs": OUTBOX_MAX_AGE_MS,
        "maxAttempts": OUTBOX_MAX_ATTEMPTS,
    });
    assert_eq!(cases.len(), 1);
    assert_json(&actual, &cases[0].expected, &cases[0].name);
}
