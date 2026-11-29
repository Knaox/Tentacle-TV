//! Relances et retenue, éprouvées seules puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::parity;

fn cut(retry_after_ms: Option<f64>) -> OfflineAttemptEnd {
    OfflineAttemptEnd {
        kind: "failed".to_owned(),
        code: Some("network".to_owned()),
        retry_after_ms,
    }
}

#[test]
fn the_ladder_climbs_then_repeats_its_last_step_and_never_gives_up() {
    let delay = |attempt| network_retry_delay(attempt, &NETWORK_RETRY_DELAYS_MS, 0.0);
    assert_eq!(delay(0.0), Some(5_000.0));
    assert_eq!(delay(1.0), Some(15_000.0));
    assert_eq!(delay(500.0), Some(300_000.0));
    assert_eq!(delay(-3.0), Some(5_000.0));
    // Les premières tentatives peuvent repartir sans délai (iPhone derrière).
    assert_eq!(network_retry_delay(1.0, &NETWORK_RETRY_DELAYS_MS, 2.0), Some(0.0));
    assert_eq!(network_retry_delay(2.0, &NETWORK_RETRY_DELAYS_MS, 2.0), Some(30_000.0));
    assert_eq!(network_retry_delay(0.0, &[], 0.0), None);
}

#[test]
fn a_server_that_says_when_to_come_back_is_obeyed_without_climbing_a_step() {
    let mut ladder = OfflineNetworkRetryLadder::new(vec![10.0, 40.0, 90.0]);
    assert_eq!(ladder.due_at(1.0, &cut(None), false, false, 0.0, 0.0), Some(10.0));
    assert_eq!(ladder.due_at(1.0, &cut(None), false, false, 0.0, 0.0), Some(40.0));
    let said = ladder.due_at(1.0, &cut(Some(120_000.0)), false, false, 1_000.0, 0.0);
    assert_eq!(said, Some(121_000.0));
    // La vraie coupure suivante repart de la première marche.
    assert_eq!(ladder.due_at(1.0, &cut(None), false, false, 0.0, 0.0), Some(10.0));
    // Jamais une relance immédiate quand le serveur a dit quand revenir.
    let mut behind = OfflineNetworkRetryLadder::new(vec![10.0]);
    assert_eq!(
        behind.due_at(1.0, &cut(Some(60_000.0)), false, false, 0.0, 3.0),
        Some(60_000.0)
    );
}

#[test]
fn retry_after_is_seconds_or_an_http_date_and_is_bounded() {
    assert_eq!(server_wait_ms(503.0, Some("120"), 0.0), Some(120_000.0));
    let date = "Thu, 01 Jan 1970 00:01:30 GMT";
    assert_eq!(server_wait_ms(503.0, Some(date), 30_000.0), Some(60_000.0));
    assert_eq!(server_wait_ms(503.0, Some("0"), 0.0), Some(1_000.0));
    assert_eq!(server_wait_ms(503.0, Some("999999"), 0.0), Some(21_600_000.0));
    assert_eq!(server_wait_ms(502.0, Some("120"), 0.0), None);
    assert_eq!(server_wait_ms(503.0, None, 0.0), None);
    assert_eq!(server_wait_ms(503.0, Some("bientôt"), 0.0), None);
    // Sans fuseau : lue en UTC, ou dans le fuseau donné (ici UTC+1 : une heure plus tôt).
    let asctime = Some("Thu Jan  1 03:00:00 1970");
    assert_eq!(server_wait_ms(503.0, asctime, 0.0), Some(10_800_000.0));
    assert_eq!(
        server_wait_ms_in_zone(503.0, asctime, 0.0, 3_600_000.0),
        Some(7_200_000.0)
    );
}

#[test]
fn a_server_wait_holds_the_platform_and_a_plain_cut_does_not_pass_for_one() {
    let held = |transferring, awaiting_retry, awaiting_server| OfflineHoldState {
        transferring,
        awaiting_retry,
        awaiting_server,
    };
    let mut tracker = OfflineHoldTracker::default();
    assert_eq!(tracker.current(), IDLE_HOLD);
    tracker.note_end(1.0, &cut(Some(1_800_000.0)));
    assert_eq!(tracker.update(false, true), Some(held(false, true, true)));
    assert_eq!(tracker.update(false, true), None);
    // Plus aucune relance programmée : les attentes retenues ne tiennent plus rien.
    assert_eq!(tracker.update(false, false), Some(IDLE_HOLD));
    tracker.note_end(2.0, &cut(None));
    assert_eq!(tracker.update(false, true), Some(held(false, true, false)));
}

#[derive(Deserialize)]
struct DelayInput {
    attempt: f64,
    delays: Option<Vec<f64>>,
    immediate: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DelayExpected {
    delay: Option<f64>,
    default_ladder: Vec<f64>,
}

#[test]
fn the_delay_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<DelayInput, DelayExpected>("offline/retry.networkRetryDelay.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        let delays = case.input.delays.as_deref().unwrap_or(&NETWORK_RETRY_DELAYS_MS);
        let delay = network_retry_delay(case.input.attempt, delays, case.input.immediate.unwrap_or(0.0));
        assert_eq!(delay, case.expected.delay, "{}", case.name);
        assert_eq!(case.expected.default_ladder, NETWORK_RETRY_DELAYS_MS, "échelle");
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LadderStep {
    file_id: f64,
    end: OfflineAttemptEnd,
    moved: bool,
    system_suspended: bool,
    now_ms: f64,
    immediate: f64,
}

#[derive(Deserialize)]
struct LadderInput {
    delays: Option<Vec<f64>>,
    steps: Vec<LadderStep>,
}

#[test]
fn the_ladder_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<LadderInput, Vec<Option<f64>>>("offline/retry.networkLadder.cases.json");
    assert!(cases.len() >= 70, "le jeu de cas communs est trop mince");
    for case in cases {
        let mut ladder = match &case.input.delays {
            Some(delays) => OfflineNetworkRetryLadder::new(delays.clone()),
            None => OfflineNetworkRetryLadder::default(),
        };
        let due: Vec<Option<f64>> = case
            .input
            .steps
            .iter()
            .map(|step| {
                ladder.due_at(
                    step.file_id,
                    &step.end,
                    step.moved,
                    step.system_suspended,
                    step.now_ms,
                    step.immediate,
                )
            })
            .collect();
        assert_eq!(due, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WaitInput {
    status: f64,
    header: Option<String>,
    now_ms: f64,
}

#[derive(Deserialize)]
struct WaitExpected {
    ms: Option<f64>,
}

#[test]
fn retry_after_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<WaitInput, WaitExpected>("offline/retry.retryAfter.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let ms = server_wait_ms(case.input.status, case.input.header.as_deref(), case.input.now_ms);
        assert_eq!(ms, case.expected.ms, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum HoldStep {
    #[serde(rename_all = "camelCase")]
    End { file_id: f64, end: OfflineAttemptEnd },
    #[serde(rename_all = "camelCase")]
    Forget { file_id: f64 },
    #[serde(rename_all = "camelCase")]
    Update { transferring: bool, awaiting_retry: bool },
}

#[derive(Deserialize)]
struct HoldInput {
    steps: Vec<HoldStep>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct HoldAfter {
    state: OfflineHoldState,
    notified: Option<OfflineHoldState>,
}

#[derive(Deserialize)]
struct HoldExpected {
    initial: OfflineHoldState,
    idle: OfflineHoldState,
    after: Vec<HoldAfter>,
}

#[test]
fn the_hold_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<HoldInput, HoldExpected>("offline/retry.engineHold.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    for case in cases {
        let mut tracker = OfflineHoldTracker::default();
        assert_eq!(tracker.current(), case.expected.initial, "départ — {}", case.name);
        assert_eq!(IDLE_HOLD, case.expected.idle, "repos — {}", case.name);
        let after: Vec<HoldAfter> = case
            .input
            .steps
            .iter()
            .map(|step| {
                let notified = match step {
                    HoldStep::End { file_id, end } => {
                        tracker.note_end(*file_id, end);
                        None
                    }
                    HoldStep::Forget { file_id } => {
                        tracker.forget(*file_id);
                        None
                    }
                    HoldStep::Update {
                        transferring,
                        awaiting_retry,
                    } => tracker.update(*transferring, *awaiting_retry),
                };
                HoldAfter {
                    state: tracker.current(),
                    notified,
                }
            })
            .collect();
        assert_eq!(after, case.expected.after, "{}", case.name);
    }
}
