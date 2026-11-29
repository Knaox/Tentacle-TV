//! Le portillon par la porte face au TypeScript : les SUITES d'évènements des
//! cas communs (`outageGate.parity.test.ts`) rejouées en intentions, comme un
//! lecteur les enverrait — et la minuterie du cœur à la place de celle du banc.

use serde_json::{Value, json};

use super::door_outage_tests::Player;
use super::door_testing::same_json;
use crate::parity;

/// Ce qu'un évènement a fait : les effets, et les lignes du journal.
#[derive(Default)]
struct Step {
    effects: Vec<&'static str>,
    logs: Vec<Value>,
}

/// Le banc d'un cas : un portillon neuf, l'état de Jellyfin et le moteur du cas.
struct Replay<'a> {
    player: &'a Player,
    gate: Value,
    /// L'heure du cœur au début du cas : celle du banc commence à zéro.
    origin: f64,
    state: String,
    started: bool,
    mode: String,
    /// Les bons que le moteur n'a pas encore rendus (`streamLost` : plus tard).
    checks: Vec<Option<Value>>,
    armed: Option<f64>,
}

impl Replay<'_> {
    fn note(&mut self, step: &mut Step, answer: &Value) {
        match answer["action"]["kind"].as_str() {
            Some("reopen") => step.effects.push("rouvre"),
            Some("diagnose") => step.effects.push("diagnostic"),
            _ => {}
        }
        if answer["log"].is_string() {
            step.logs.push(answer["log"].clone());
        }
        self.armed = answer["wakeAt"].as_f64();
    }

    fn gesture(&self, kind: &str, more: Value) -> Value {
        self.player.gate(kind, &self.gate, &self.state, more)
    }

    fn checked(&mut self, step: &mut Step, check: &Value, lost: bool) {
        let answer = self.gesture("outageGateStreamChecked", json!({ "check": check, "lost": lost }));
        self.note(step, &answer);
    }

    /// Joue un évènement ; faux : le lecteur s'est fermé, le cas s'arrête là.
    fn play(&mut self, event: &Value, step: &mut Step) -> bool {
        match event["t"].as_str().unwrap_or_default() {
            "state" => {
                self.state = event["state"].as_str().unwrap_or_default().to_owned();
                self.player
                    .ask(json!({ "type": "outageGateHealth", "state": self.state }));
            }
            "started" => self.started = event["on"] == true,
            "advance" => {
                // L'horloge du banc SAUTE, puis sert les minuteries échues : de même ici.
                let host = &self.player.host;
                let ms = event["ms"].as_f64().unwrap_or_default() as u64;
                host.time.jump_to(host.elapsed_ms() + ms);
                host.settle();
                for said in self.player.said() {
                    assert_eq!(said["type"], "outageGateReopen");
                    assert_eq!(said["gate"], self.gate);
                    step.effects.push("rouvre");
                    step.logs.push(said["log"].clone());
                }
                if self.armed.is_some_and(|at| at <= host.now_ms() as f64) {
                    self.armed = None;
                }
            }
            "report" => {
                let answer = self.gesture("outageGateReport", json!({}));
                self.note(step, &answer);
            }
            "stalled" => {
                let answer = self.gesture("outageGateStalled", json!({ "on": event["on"] }));
                self.note(step, &answer);
            }
            "recovered" => {
                let asked = json!({ "started": self.started, "engineChecksStream": self.mode != "none" });
                let answer = self.gesture("outageGateRecovered", asked);
                if answer["action"]["kind"] != "checkStream" {
                    self.note(step, &answer);
                } else if self.mode == "later" {
                    self.checks.push(Some(answer["action"]["check"].clone()));
                } else {
                    self.checked(step, &answer["action"]["check"], self.mode == "true");
                }
            }
            "answer" => {
                let index = event["index"].as_u64().unwrap_or_default() as usize;
                if let Some(check) = self.checks.get_mut(index).and_then(Option::take) {
                    self.checked(step, &check, event["lost"] == true);
                }
            }
            "dispose" => {
                self.player.ask(json!({ "type": "closeOutageGate", "gate": self.gate }));
                return false;
            }
            other => panic!("évènement inconnu : {other}"),
        }
        true
    }
}

#[test]
fn the_gate_held_by_the_core_does_what_the_typescript_gate_does_on_the_shared_sequences() {
    let cases = parity::load::<Value, Vec<Value>>("playback/recovery.outageGate.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    let player = Player::new();
    let mut steps_played = 0;
    for case in &cases {
        let events = case.input["events"].as_array().cloned().unwrap_or_default();
        // L'horloge du cœur compte en millisecondes ENTIÈRES (comme `Date.now()`) : les
        // suites qui avancent d'une fraction ne se jouent que sur la règle pure.
        let whole = |event: &Value| event["ms"].as_f64().is_none_or(|ms| ms.fract() == 0.0);
        if !events.iter().all(whole) {
            continue;
        }
        player.ask(json!({ "type": "outageGateHealth", "state": "up" }));
        let mut replay = Replay {
            player: &player,
            gate: player.open(),
            origin: player.host.now_ms() as f64,
            state: "up".to_owned(),
            started: case.input["started"] == true,
            mode: case.input["streamLost"].as_str().unwrap_or_default().to_owned(),
            checks: Vec::new(),
            armed: None,
        };
        for (index, event) in events.iter().enumerate() {
            let mut step = Step::default();
            let open = replay.play(event, &mut step);
            let armed = if open { replay.armed } else { None };
            let got = json!({
                "effects": step.effects, "logs": step.logs,
                "wakeAt": armed.map(|at| at - replay.origin),
            });
            assert!(
                same_json(&got, &case.expected[index]),
                "{} — évènement {index}\n  porte   : {got}\n  attendu : {}",
                case.name,
                case.expected[index]
            );
            steps_played += 1;
            if !open {
                break;
            }
        }
        // Le lecteur du cas se démonte : rien ne déborde sur le suivant.
        player.ask(json!({ "type": "closeOutageGate", "gate": replay.gate }));
        assert!(player.said().is_empty(), "{}", case.name);
    }
    assert!(steps_played >= 1_200, "trop peu d'évènements rejoués : {steps_played}");
}
