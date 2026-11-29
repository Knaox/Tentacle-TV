//! Le catalogue local, éprouvé seul puis contre le TypeScript (cas communs).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::*;
use crate::offline::rules::parity_exact::assert_exact;
use crate::parity;

fn entry(id: f64, status: &str, bytes_done: f64, expected_size: Option<f64>) -> OfflineOverviewEntry {
    OfflineOverviewEntry {
        id,
        status: status.to_owned(),
        bytes_done,
        expected_size,
        paused_by_user: None,
    }
}

fn no_live(_: f64) -> Option<OfflineLiveReading> {
    None
}

#[test]
fn a_season_is_its_number_and_falls_back_on_its_identifier() {
    let episode = |parent_index_number, season_id: Option<&str>| OfflineSeasonKeyEpisode {
        parent_index_number,
        season_id: season_id.map(str::to_owned),
    };
    assert_eq!(season_key(&episode(Some(3.0), Some("s3"))), "n3");
    assert_eq!(season_key(&episode(None, Some("s3"))), "s3");
    assert_eq!(season_key(&episode(None, None)), "n?");
}

#[test]
fn a_partial_selection_completes_itself_and_an_empty_list_is_never_total() {
    assert_eq!(selection_state(&[1.0, 2.0], &[]), OfflineSelectionState::Aucune);
    assert_eq!(selection_state(&[1.0], &[1.0, 2.0]), OfflineSelectionState::Partielle);
    assert_eq!(toggle_all_selection(&[1.0], &[1.0, 2.0]), [1.0, 2.0]);
    assert_eq!(toggle_all_selection(&[2.0, 1.0], &[1.0, 2.0]), Vec::<f64>::new());
    assert_eq!(prune_selection(&[5.0, 1.0, 3.0], &[1.0, 3.0]), [1.0, 3.0]);
    assert_eq!(toggle_selection(&[1.0, 2.0], 1.0), [2.0]);
}

#[test]
fn a_finished_title_stays_in_its_lot_until_the_queue_is_empty() {
    let first = [
        entry(1.0, "downloading", 500.0, Some(1_000.0)),
        entry(2.0, "queued", 0.0, Some(1_000.0)),
    ];
    let step = advance_queue_lot(None, &first, no_live);
    assert_eq!(
        step.progress
            .map(|progress| (progress.count, progress.done, progress.ratio)),
        Some((2.0, 0.0, Some(0.25)))
    );
    // Le premier fini : il reste compté plein, la barre ne repart pas de zéro.
    let second = [
        entry(1.0, "complete", 1_000.0, Some(1_000.0)),
        entry(2.0, "downloading", 0.0, Some(1_000.0)),
    ];
    let step = advance_queue_lot(step.lot.as_ref(), &second, no_live);
    assert_eq!(
        step.progress.map(|progress| (progress.done, progress.ratio)),
        Some((1.0, Some(0.5)))
    );
    // La file vidée : le lot se referme.
    let done = [
        entry(1.0, "complete", 1_000.0, None),
        entry(2.0, "complete", 1_000.0, None),
    ];
    assert_eq!(
        advance_queue_lot(step.lot.as_ref(), &done, no_live),
        OfflineQueueLotStep::default()
    );
}

#[test]
fn the_overview_counts_what_is_ready_and_weighs_only_known_sizes() {
    let entries = [
        entry(1.0, "complete", 700.0, Some(700.0)),
        entry(2.0, "downloading", 250.0, Some(1_000.0)),
        entry(3.0, "queued", 0.0, None),
        entry(4.0, "canceled", 10.0, Some(100.0)),
    ];
    let overview = summarize_offline(&entries, no_live);
    assert_eq!(
        (overview.ready, overview.ready_bytes, overview.running),
        (1.0, 700.0, 2.0)
    );
    assert_eq!(overview.transfer_ratio, Some(0.25));
    assert_eq!(ready_bytes_of(&entries), 700.0);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SelectionInput {
    selection: Vec<f64>,
    present: Vec<f64>,
    id: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SelectionExpected {
    pruned: Vec<f64>,
    toggled: Vec<f64>,
    state: OfflineSelectionState,
    toggled_all: Vec<f64>,
}

#[test]
fn the_season_key_and_selection_match_the_typescript_rules_on_the_shared_cases() {
    let keys = parity::load::<OfflineSeasonKeyEpisode, String>("offline/catalog.seasonKey.cases.json");
    assert_eq!(keys.len(), 50);
    for case in keys {
        assert_eq!(season_key(&case.input), case.expected, "{}", case.name);
    }
    let cases = parity::load::<SelectionInput, SelectionExpected>("offline/catalog.selection.cases.json");
    assert!(cases.len() >= 140, "le jeu de cas communs est trop mince");
    for case in cases {
        let (SelectionInput { selection, present, id }, expected, name) = (&case.input, &case.expected, &case.name);
        assert_eq!(
            prune_selection(selection, present),
            expected.pruned,
            "nettoyée — {name}"
        );
        assert_eq!(toggle_selection(selection, *id), expected.toggled, "bascule — {name}");
        assert_eq!(selection_state(selection, present), expected.state, "état — {name}");
        assert_eq!(
            toggle_all_selection(selection, present),
            expected.toggled_all,
            "tout — {name}"
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LiveRow {
    file_id: f64,
    #[serde(flatten)]
    reading: OfflineLiveReading,
}

#[derive(Deserialize)]
struct Snapshot {
    entries: Vec<OfflineOverviewEntry>,
    live: Vec<LiveRow>,
}

impl Snapshot {
    fn reading(&self, file_id: f64) -> Option<OfflineLiveReading> {
        self.live
            .iter()
            .find(|row| row.file_id == file_id)
            .map(|row| row.reading)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OverviewAnswer {
    overview: OfflineOverview,
    without_live: OfflineOverview,
    ready_bytes: f64,
}

#[test]
fn the_overview_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Snapshot, Value>("offline/catalog.offlineOverview.cases.json");
    assert!(cases.len() >= 120, "le jeu de cas communs est trop mince");
    for case in cases {
        let snapshot = &case.input;
        let answer = OverviewAnswer {
            overview: summarize_offline(&snapshot.entries, |id| snapshot.reading(id)),
            without_live: summarize_offline(&snapshot.entries, no_live),
            ready_bytes: ready_bytes_of(&snapshot.entries),
        };
        assert_exact(&answer, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct LotInput {
    steps: Vec<Snapshot>,
}

#[test]
fn the_queue_lot_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<LotInput, Value>("offline/catalog.queueLot.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let mut lot: Option<OfflineQueueLot> = None;
        let steps: Vec<OfflineQueueLotStep> = case
            .input
            .steps
            .iter()
            .map(|snapshot| {
                let step = advance_queue_lot(lot.as_ref(), &snapshot.entries, |id| snapshot.reading(id));
                lot.clone_from(&step.lot);
                step
            })
            .collect();
        assert_exact(&steps, &case.expected, &case.name);
    }
}
