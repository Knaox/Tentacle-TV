//! La PARITÉ du lecteur : la trace d'`octavePlayer.ts` sur des suites de pas
//! (`core/parity/octave/player-trace.cases.json`, écrite par
//! `octavePlayer.parity.test.ts`), rejouée par le lecteur du cœur — les ordres
//! au moteur et tout ce qui en sort, ordre pour ordre, pas après pas.

use serde::Deserialize;
use serde_json::Value;

use super::trace_rig::TraceRig;
use crate::parity;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TraceInput {
    uid_seq: u64,
    draws: Vec<f64>,
    steps: Vec<Value>,
    /// Le volume du moteur à la naissance du lecteur, s'il sort de l'ordinaire.
    engine: Option<Value>,
}

/// Le premier pas où le cœur sort autre chose que le TypeScript, s'il y en a un.
fn first_gap(input: &TraceInput, expected: &[Value]) -> Option<String> {
    let mut rig = TraceRig::new(input.uid_seq, input.draws.clone(), input.engine.as_ref());
    for (index, step) in input.steps.iter().enumerate() {
        let got = rig.step(step);
        if got != expected[index] {
            let before = index.saturating_sub(3);
            let lead: Vec<String> = input.steps[before..index].iter().map(Value::to_string).collect();
            return Some(format!(
                "pas n° {index} : {step}\n  avant    : {}\n  attendu  : {}\n  obtenu   : {got}",
                lead.join(" · "),
                expected[index]
            ));
        }
    }
    None
}

#[test]
fn the_core_player_replays_the_typescript_trace_step_for_step() {
    let cases = parity::load::<TraceInput, Vec<Value>>("octave/player-trace.cases.json");
    assert!(cases.len() >= 60, "la trace est trop mince : {} scénarios", cases.len());
    let mut gaps = Vec::new();
    let mut steps = 0;
    for case in &cases {
        assert_eq!(case.input.steps.len(), case.expected.len(), "{}", case.name);
        steps += case.input.steps.len();
        if let Some(gap) = first_gap(&case.input, &case.expected) {
            gaps.push(format!("« {} » — {gap}", case.name));
        }
    }
    assert!(steps >= 2_000, "la trace est trop courte : {steps} pas");
    assert!(
        gaps.is_empty(),
        "{} scénario(s) sur {} s'écartent du TypeScript :\n\n{}",
        gaps.len(),
        cases.len(),
        gaps.iter().take(6).cloned().collect::<Vec<_>>().join("\n\n")
    );
}
