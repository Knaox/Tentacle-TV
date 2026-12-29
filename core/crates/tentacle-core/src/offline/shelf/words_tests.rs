//! Les phrases du téléphone et celles de l'ordinateur : les cas de `parts/words.test.ts`.

use super::*;

/// « clé(valeur|valeur) », les espaces de noms ôtés.
fn said(phrase: &OfflinePhrase) -> String {
    let name = phrase.key.split(':').next_back().unwrap_or("").to_owned();
    let values: Vec<String> = phrase.params.values().map(value).collect();
    if values.is_empty() {
        name
    } else {
        format!("{name}({})", values.join("|"))
    }
}

fn value(value: &OfflinePhraseValue) -> String {
    match value {
        OfflinePhraseValue::Number(number) => number.to_string(),
        OfflinePhraseValue::Text(text) => text.clone(),
        OfflinePhraseValue::Phrase(phrase) => said(phrase),
    }
}

fn row(change: impl FnOnce(&mut OfflineQueueRow)) -> OfflineQueueRow {
    let mut row: OfflineQueueRow = serde_json::from_value(serde_json::json!({
        "key": "file:1", "itemId": "i1", "detailId": "i1", "series": false,
        "name": { "key": null, "series": "", "season": 0, "episode": 0, "title": "Vertigo" },
        "landed": 0, "count": 1, "state": "running", "percent": 64, "minutesLeft": 6, "errorCode": null,
        "retryAt": null, "files": [1], "canPause": true, "canResume": false, "titles": [], "note": []
    }))
    .expect("une ligne");
    change(&mut row);
    row
}

fn note(row: &OfflineQueueRow) -> Vec<String> {
    queue_note(row, "fr").iter().map(said).collect()
}

#[test]
fn a_running_title_says_its_share_then_its_time_and_invents_nothing() {
    assert_eq!(note(&row(|_| ())), ["rowRunning(64)", "rowLeft(6 min)"]);
    let blind = row(|row| (row.percent, row.minutes_left) = (None, None));
    assert_eq!(note(&blind), ["rowRunningUnknown"]);
    // Le temps d'un titre qui ne court plus ne se dit pas.
    let paused = row(|row| row.state = OfflineRowState::Paused);
    assert_eq!(note(&paused), ["rowPaused"]);
    let series = row(|row| {
        (row.series, row.landed, row.count, row.state) = (true, 3, 8, OfflineRowState::Queued);
    });
    assert_eq!(note(&series), ["rowLanded(8|3)", "rowQueued"]);
}

#[test]
fn a_time_is_said_as_it_is_read() {
    assert_eq!(
        [0, 9, 65, 120].map(|minutes| time_text(minutes, "fr")),
        ["moins d'une minute", "9 min", "1 h 05", "2 h 00"]
    );
}

#[test]
fn an_unknown_failure_never_shows_its_code() {
    for code in [Some("http_507"), None] {
        assert_eq!(said(&failure(code, Place::Handheld)), "errorUnexpected");
    }
    assert_eq!(failure(Some("finalize"), Place::Handheld).key, "offline:errorFinalize");
    assert_eq!(
        failure(Some("finalize"), Place::Computer).key,
        "downloads:errorFinalize"
    );
}

/// Aucune phrase du téléphone ne puise dans la page de l'ordinateur, qui parle de « téléchargement ».
#[test]
fn a_phone_never_borrows_the_page_of_the_computer() {
    use OfflineRowState as S;
    let states = [
        S::Running,
        S::Preparing,
        S::Finalizing,
        S::Queued,
        S::WaitsForWifi,
        S::WaitsForNetwork,
        S::Paused,
        S::Failed,
    ];
    for one in states {
        let here = state(one, None, Some("io"), true, Place::Handheld);
        assert!(!here.key.starts_with("mueDownloads:"), "{}", here.key);
        assert!(!here.key.starts_with("downloads:status"), "{}", here.key);
    }
    let again = state(S::Failed, None, Some("io"), true, Place::Computer);
    assert_eq!(said(&again), "rowAgain(errorIo)");
    assert_eq!(
        said(&state(S::WaitsForNetwork, None, None, false, Place::Computer)),
        "rowCut"
    );
}

#[test]
fn what_the_queue_waits_for_comes_before_what_it_does() {
    let head = |kind, waits, minutes| said(&mood(kind, waits, minutes, 2, "fr"));
    let wifi = Some(OfflineTransferWait::Wifi);
    assert_eq!(head(Mood::Waiting, wifi, None), "queueWaitingWifi");
    assert_eq!(head(Mood::Cut, None, None), "queueWaitingNetwork");
    assert_eq!(head(Mood::Running, None, None), "queueEstimating");
    assert_eq!(head(Mood::Running, None, Some(9)), "queueLeft(9 min)");
    assert_eq!(head(Mood::Failed, None, None), "queueFailed(2)");
}

#[test]
fn a_ready_title_says_its_version_its_size_and_whether_it_was_seen() {
    let light = version(Some(OfflineVariant::Light), Some("p720"));
    assert_eq!(said(&light), "versionLight(720)");
    assert_eq!(
        said(&version(Some(OfflineVariant::Light), Some("pmax"))),
        "variantRemux"
    );
    assert_eq!(said(&version(Some(OfflineVariant::Original), None)), "sheetOriginal");
    assert_eq!(said(&version(None, None)), "versionMixed");
}

#[test]
fn a_deletion_is_counted_down_under_a_day_only() {
    let at = |minutes: i64| deletion(minutes * 60, 0, "fr").map(|phrase| said(&phrase));
    assert_eq!(at(0).as_deref(), Some("autoDeleteScheduledIn(1 min)"));
    assert_eq!(at(125).as_deref(), Some("autoDeleteScheduledIn(2 h 5 min)"));
    assert_eq!(at(24 * 60), None);
    assert_eq!(
        at(-5).as_deref(),
        Some("autoDeleteScheduledIn(1 min)"),
        "en retard : tout de suite"
    );
}
