//! Le portillon de panne PAR LA PORTE : un lecteur ouvre le sien, lui dit ce
//! qui lui arrive, et le cœur tient son état et sa minuterie d'un appel à
//! l'autre — panne, erreurs tues, retour, flux rouvert.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::playback::recovery::{RETURN_STALL_MS, RETURN_WATCH_MS};

/// Un cœur, et ce qu'il a dit de lui-même au nom de la lecture.
pub(super) struct Player {
    pub host: TestHost,
    events: Rc<RefCell<Vec<Value>>>,
}

impl Player {
    pub fn new() -> Self {
        Self::on(TestHost::new())
    }

    /// Sur un cœur déjà préparé (une session ouverte, un réseau posé).
    pub fn on(host: TestHost) -> Self {
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = events.clone();
        host.core().subscribe(move |json| {
            let event: Value = serde_json::from_str(json).unwrap_or(Value::Null);
            if event["domain"] == "playback" {
                sink.borrow_mut().push(event);
            }
        });
        Self { host, events }
    }

    /// Une intention de la lecture ; rend ses données.
    pub fn ask(&self, mut intent: Value) -> Value {
        intent["domain"] = json!("playback");
        let reply = self.host.ask(intent);
        assert_eq!(reply["status"], "ok", "{reply}");
        reply["data"].clone()
    }

    pub fn open(&self) -> Value {
        self.ask(json!({ "type": "openOutageGate" }))["gate"].clone()
    }

    /// Un geste du lecteur sur son portillon, Jellyfin étant dans cet état.
    pub fn gate(&self, kind: &str, gate: &Value, state: &str, more: Value) -> Value {
        let mut intent = more;
        intent["type"] = json!(kind);
        intent["gate"] = gate.clone();
        intent["state"] = json!(state);
        self.ask(intent)
    }

    /// Ce que le cœur a dit depuis la dernière lecture, vidé.
    pub fn said(&self) -> Vec<Value> {
        std::mem::take(&mut self.events.borrow_mut())
    }
}

fn kind_of(step: &Value) -> &str {
    step["action"]["kind"].as_str().unwrap_or_default()
}

#[test]
fn errors_are_silenced_during_the_outage_and_the_lost_stream_reopens_on_return() {
    let player = Player::new();
    let gate = player.open();
    // Hors panne : une erreur suit son chemin ordinaire.
    assert_eq!(
        kind_of(&player.gate("outageGateReport", &gate, "up", json!({}))),
        "diagnose"
    );
    // Jellyfin redémarre : les erreurs sont tues, et retenues d'un appel à l'autre.
    for state in ["restarting", "down"] {
        let step = player.gate("outageGateReport", &gate, state, json!({}));
        assert_eq!(kind_of(&step), "silenced");
        assert_eq!(step["log"], Value::Null);
    }
    player.host.advance(20_000);
    // Jellyfin revenu : le flux mort pendant la panne est rouvert, et le dit.
    let back = player.gate("outageGateRecovered", &gate, "up", json!({ "started": true }));
    assert_eq!(
        back["action"],
        json!({ "kind": "reopen", "reason": "failedDuringOutage" })
    );
    assert_eq!(back["log"], "[panne] flux rouvert : flux perdu pendant la panne");
    // Une fois par retour : l'erreur suivante est un vrai problème.
    assert_eq!(
        kind_of(&player.gate("outageGateReport", &gate, "up", json!({}))),
        "diagnose"
    );
    assert!(player.said().is_empty(), "rien n'a été dit sans qu'on le demande");
}

#[test]
fn a_playback_that_held_is_kept_and_its_first_error_after_the_return_reopens_once() {
    let player = Player::new();
    let gate = player.open();
    player.ask(json!({ "type": "outageGateHealth", "state": "restarting" }));
    player.host.advance(8_000);
    let back = player.gate("outageGateRecovered", &gate, "up", json!({ "started": true }));
    assert_eq!(kind_of(&back), "kept");
    assert_eq!(
        back["log"],
        "[panne] Jellyfin revenu : lecture gardée, rien n'est rechargé"
    );
    player.host.advance(30_000);
    let first = player.gate("outageGateReport", &gate, "up", json!({}));
    assert_eq!(
        first["action"],
        json!({ "kind": "reopen", "reason": "errorAfterReturn" })
    );
    assert_eq!(
        kind_of(&player.gate("outageGateReport", &gate, "up", json!({}))),
        "diagnose"
    );

    // Une lecture pas encore démarrée se rouvre au retour.
    let other = player.open();
    let back = player.gate("outageGateRecovered", &other, "up", json!({ "started": false }));
    assert_eq!(back["action"], json!({ "kind": "reopen", "reason": "notStarted" }));
}

#[test]
fn a_picture_still_stalled_after_the_return_is_reopened_by_the_core_timer() {
    let player = Player::new();
    let gate = player.open();
    player.gate("outageGateStalled", &gate, "down", json!({ "on": true }));
    player.host.advance(12_000);
    let back = player.gate("outageGateRecovered", &gate, "up", json!({ "started": true }));
    assert_eq!(kind_of(&back), "kept");
    // La minuterie est celle du cœur : armée jusqu'à l'échéance de la règle.
    let now = player.host.now_ms() as f64;
    assert_eq!(back["wakeAt"], json!(now + RETURN_STALL_MS));
    player.host.advance(RETURN_STALL_MS as u64 - 1);
    assert!(player.said().is_empty(), "l'échéance n'est pas arrivée");
    player.host.advance(1);
    assert_eq!(
        player.said(),
        vec![json!({
            "domain": "playback", "type": "outageGateReopen", "gate": gate,
            "reason": "stalledAfterReturn", "log": "[panne] flux rouvert : image arrêtée après le retour",
        })]
    );
    // Une fois par retour : plus rien ensuite.
    player.host.advance(RETURN_WATCH_MS as u64);
    assert!(player.said().is_empty());
}

#[test]
fn a_picture_that_plays_again_or_a_second_outage_disarms_the_timer() {
    let player = Player::new();
    let gate = player.open();
    player.gate("outageGateRecovered", &gate, "up", json!({ "started": true }));
    let waiting = player.gate("outageGateStalled", &gate, "up", json!({ "on": true }));
    assert!(waiting["wakeAt"].is_number());
    // L'image repart d'elle-même : la minuterie tombe.
    let playing = player.gate("outageGateStalled", &gate, "up", json!({ "on": false }));
    assert_eq!(playing["wakeAt"], Value::Null);
    player.host.advance(RETURN_WATCH_MS as u64);
    assert!(player.said().is_empty());

    // Image arrêtée, puis Jellyfin retombe AVANT l'échéance : la fenêtre se referme.
    player.gate("outageGateRecovered", &gate, "up", json!({ "started": true }));
    player.gate("outageGateStalled", &gate, "up", json!({ "on": true }));
    player.host.advance(2_000);
    player.ask(json!({ "type": "outageGateHealth", "state": "down" }));
    player.host.advance(RETURN_WATCH_MS as u64);
    assert!(
        player.said().is_empty(),
        "la minuterie relit l'état de Jellyfin en tombant"
    );
}

#[test]
fn the_engine_is_asked_for_its_stream_and_a_late_answer_is_dropped() {
    let player = Player::new();
    let gate = player.open();
    let asked = json!({ "started": true, "engineChecksStream": true });
    let back = player.gate("outageGateRecovered", &gate, "up", asked.clone());
    assert_eq!(kind_of(&back), "checkStream");
    let check = back["action"]["check"].clone();
    let lost = player.gate(
        "outageGateStreamChecked",
        &gate,
        "up",
        json!({ "check": check, "lost": true }),
    );
    assert_eq!(
        lost["action"],
        json!({ "kind": "reopen", "reason": "engineStreamEnded" })
    );

    // Un autre retour est passé avant la réponse : elle arrive trop tard.
    let first = player.gate("outageGateRecovered", &gate, "up", asked.clone())["action"]["check"].clone();
    player.host.advance(1_000);
    player.gate("outageGateRecovered", &gate, "up", asked);
    let late = player.gate(
        "outageGateStreamChecked",
        &gate,
        "up",
        json!({ "check": first, "lost": true }),
    );
    assert_eq!(kind_of(&late), "none");
}

#[test]
fn each_player_has_its_own_gate_and_a_closed_gate_is_gone() {
    let player = Player::new();
    let idle = player.host.alive_tasks();
    let (first, second) = (player.open(), player.open());
    assert_ne!(first, second);
    // Le premier lecteur a perdu son flux pendant la panne, pas le second.
    player.gate("outageGateReport", &first, "down", json!({}));
    let started = json!({ "started": true });
    assert_eq!(
        kind_of(&player.gate("outageGateRecovered", &second, "up", started.clone())),
        "kept"
    );
    assert_eq!(
        kind_of(&player.gate("outageGateRecovered", &first, "up", started)),
        "reopen"
    );

    // Fermé avec une minuterie armée : elle tombe avec lui.
    player.gate("outageGateStalled", &second, "up", json!({ "on": true }));
    player.ask(json!({ "type": "closeOutageGate", "gate": second }));
    player.host.advance(RETURN_WATCH_MS as u64);
    assert!(player.said().is_empty());
    assert_eq!(player.host.alive_tasks(), idle, "aucune minuterie ne survit au lecteur");
    let refused = player
        .host
        .ask(json!({ "domain": "playback", "type": "outageGateReport", "gate": second, "state": "up" }));
    assert_eq!(refused, json!({ "status": "refused", "code": "outage_gate_unknown" }));
    // Fermer deux fois ne refuse rien.
    player.ask(json!({ "type": "closeOutageGate", "gate": second }));
}

#[test]
fn the_outage_notice_is_said_once_per_occasion_and_again_for_a_new_player() {
    let player = Player::new();
    let gate = player.open();
    let notice = |gate: &Value, state: &str, more: Value| player.gate("outageGateNotice", gate, state, more);
    let short = json!({ "phase": "outage", "recoveries": 0 });
    assert_eq!(
        notice(&gate, "up", json!({ "phase": "none", "recoveries": 0 })),
        Value::Null
    );
    let said = notice(&gate, "restarting", short.clone());
    assert_eq!(said["copy"]["titleKey"], "player:jellyfinOutage.restarting");
    assert_eq!(said["occasion"], "0:restarting:short");
    // Son compte à rebours fini : il ne reparaît qu'à la prochaine occasion.
    player.ask(json!({ "type": "outageGateNoticeDone", "gate": gate, "occasion": said["occasion"] }));
    assert_eq!(notice(&gate, "restarting", short.clone()), Value::Null);
    assert!(notice(&gate, "starting", short.clone()).is_object(), "un autre état");
    assert!(
        notice(&gate, "restarting", json!({ "phase": "long", "recoveries": 0 })).is_object(),
        "la panne devenue longue"
    );
    assert!(
        notice(&gate, "restarting", json!({ "phase": "outage", "recoveries": 1 })).is_object(),
        "la panne suivante"
    );
    // Un lecteur neuf n'a rien dit encore.
    assert!(notice(&player.open(), "restarting", short).is_object());
}
