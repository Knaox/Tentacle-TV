//! La phase de préparation contre le TypeScript (cas communs, sur une vraie base côté TypeScript).

use serde::Deserialize;

use super::*;
use crate::parity;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PhaseInput {
    phase: Option<String>,
    status: f64,
    end: OfflineAttemptEnd,
    last_status: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PhaseExpected {
    stored_source_path: Option<String>,
    prepared_by_server: bool,
    after_enter: Option<String>,
    left_returned: bool,
    after_leave: Option<String>,
    answered_returned: bool,
    after_response: Option<String>,
    after_settle: Option<String>,
}

#[test]
fn the_prepare_phase_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<PhaseInput, PhaseExpected>("offline/retry.preparePhase.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    let prepare = || Some(PREPARE_PHASE.to_owned());
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        // Le chemin tel que la base le range : c'est lui que la règle lit.
        let source = expected.stored_source_path.as_deref();
        let phase = input.phase.as_deref();
        assert_eq!(
            prepared_by_server(source),
            expected.prepared_by_server,
            "source — {name}"
        );
        let entered = if enters_prepare(source, phase) {
            prepare()
        } else {
            input.phase.clone()
        };
        assert_eq!(entered, expected.after_enter, "demande — {name}");
        assert_eq!(leaves_prepare(phase), expected.left_returned, "tombe — {name}");
        let left = if leaves_prepare(phase) {
            None
        } else {
            input.phase.clone()
        };
        assert_eq!(left, expected.after_leave, "après la chute — {name}");
        let answered = prepare_response_leaves(phase, input.status);
        assert_eq!(answered, expected.answered_returned, "réponse — {name}");
        let after_response = if answered { None } else { input.phase.clone() };
        assert_eq!(after_response, expected.after_response, "après la réponse — {name}");
        let falls = !settle_keeps_prepare(&input.end, input.last_status) && leaves_prepare(phase);
        let settled = if falls { None } else { input.phase.clone() };
        assert_eq!(settled, expected.after_settle, "fin — {name}");
    }
}
