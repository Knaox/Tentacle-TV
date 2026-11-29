//! Le rapporteur de lecture contre le TypeScript : les cas communs
//! (`playback/tracking.reporter.cases.json`) portent des scénarios — ce que
//! fait un lecteur, geste par geste, le temps qui passe — et ce que le crochet
//! d'origine a envoyé après chaque geste : la route et le texte du corps. Le
//! cœur, par la porte, doit envoyer la même chose au même moment, dans les
//! deux modes.

use serde::Deserialize;
use serde_json::{Value, json};

use super::door_net_testing::{Mode, both_modes};
use crate::parity;

#[derive(Deserialize)]
struct Scenario {
    playback: Value,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Step {
    Start { initial: Option<f64> },
    Position { seconds: Option<f64>, paused: bool },
    Seek { seconds: Option<f64>, paused: bool },
    Advance { ms: u64 },
    Stop,
}

/// Ce qui est parti après un geste.
#[derive(Debug, Deserialize, PartialEq)]
struct Sent {
    step: usize,
    path: String,
    body: String,
}

fn play(mode: &Mode, step: &Step) {
    match step {
        Step::Start { initial } => {
            mode.ask(json!({ "type": "reportStart", "initialPositionSeconds": initial }));
        }
        Step::Position { seconds, paused } => {
            mode.ask(json!({ "type": "reportPosition", "seconds": seconds, "isPaused": paused }));
        }
        Step::Seek { seconds, paused } => {
            mode.ask(json!({ "type": "reportSeek", "seconds": seconds, "isPaused": paused }));
        }
        Step::Advance { ms } => mode.host.advance(*ms),
        Step::Stop => {
            mode.ask(json!({ "type": "reportStop" }));
        }
    }
}

/// Une requête relevée, dans les mots du relevé TypeScript : l'encodage arrêté
/// y est noté par sa session de lecture.
fn told(step: usize, line: &str, body: String) -> Sent {
    match line.strip_prefix("DELETE /Videos/ActiveEncodings?") {
        Some(query) => Sent {
            step,
            path: "/Videos/ActiveEncodings".to_owned(),
            body: query
                .rsplit_once("playSessionId=")
                .map(|(_, id)| id.to_owned())
                .unwrap_or_default(),
        },
        None => Sent {
            step,
            path: line.strip_prefix("POST ").unwrap_or(line).to_owned(),
            body,
        },
    }
}

#[test]
fn the_reporter_sends_what_the_hook_sent_after_each_gesture() {
    let cases = parity::load::<Scenario, Vec<Sent>>("playback/tracking.reporter.cases.json");
    assert!(cases.len() >= 60, "{} cas", cases.len());
    for case in &cases {
        for mode in both_modes() {
            mode.accept_reports();
            mode.ask(json!({ "type": "reportPlayback", "playback": case.input.playback }));
            let mut sent = Vec::new();
            for (index, step) in case.input.steps.iter().enumerate() {
                let from = mode.sent().len();
                play(&mode, step);
                let fresh = mode.sent().into_iter().skip(from);
                sent.extend(fresh.map(|(line, body)| told(index, &line, body)));
            }
            assert_eq!(sent, case.expected, "{} — {}", mode.name, case.name);
            // Une lecture laissée en cours : son battement s'éteint avec elle.
            mode.ask(json!({ "type": "reportStop" }));
        }
    }
}
