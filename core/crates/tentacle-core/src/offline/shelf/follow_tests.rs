//! Les mots du suivi et de l'annonce « Prêt » : les cas de `liveText.test.ts` et de `readySummary.ts`.

use super::super::testing::entry;
use super::*;
use crate::offline::engine::rows::OfflineStatus::{Complete, Downloading};

fn both(one: &str, other: &str) -> OfflineCountWords {
    OfflineCountWords {
        one: one.to_owned(),
        other: other.to_owned(),
    }
}

/// Les mots français de l'app.
pub(crate) fn words() -> OfflineFollowWords {
    OfflineFollowWords {
        channel: "Transferts".into(),
        pause_all: "Tout mettre en pause".into(),
        titles: both("{{count}} titre", "{{count}} titres"),
        series: both("{{series}} · {{count}} épisode", "{{series}} · {{count}} épisodes"),
        ready_in: "Prêt dans".into(),
        ready_in_time: "Prêt dans {{time}}".into(),
        estimating: "Calcul du temps restant…".into(),
        finalizing: "Dernière étape sur cet appareil…".into(),
        waiting_wifi: "En attente du Wi-Fi".into(),
        waiting_network: "En attente du réseau".into(),
        paused: "En pause".into(),
        retrying: "Nouvel essai dans un instant".into(),
        transfers: "Transferts en cours".into(),
        preparing: both("{{count}} titre en préparation", "{{count}} titres en préparation"),
        ready_title: "Prêt à regarder hors ligne".into(),
        ready: both(
            "« {{title}} » est sur votre appareil.",
            "{{count}} titres sont prêts sur votre appareil.",
        ),
        ready_series: "{{series}} : {{count}} épisodes sont prêts sur votre appareil.".into(),
        disk_full_title: "Espace insuffisant".into(),
        disk_full: "Le transfert de « {{title}} » s'est arrêté.".into(),
    }
}

const MINUTE: f64 = 60_000.0;

fn content(phase: OfflineLivePhase, ends_at_ms: Option<f64>) -> OfflineLiveContent {
    OfflineLiveContent {
        phase,
        remaining: 3,
        total: 3,
        percent: Some(40),
        ends_at_ms,
        bar_start_ms: None,
        single: None,
        series_name: None,
    }
}

#[test]
fn a_lot_is_counted_and_says_in_how_long() {
    let said = card(
        &content(OfflineLivePhase::Transferring, Some(12.0 * MINUTE)),
        &[],
        &words(),
        "fr",
        0.0,
    );
    assert_eq!(
        (said.headline.as_str(), said.status.as_str()),
        ("3 titres", "Prêt dans 12 min")
    );
    assert_eq!((said.percent_text.as_deref(), said.holds), (Some("40 %"), false));
    assert_eq!(said.deep_link.as_deref(), Some("tentacle://on-device"));
}

#[test]
fn a_single_title_is_named_with_its_code_and_a_season_under_its_series() {
    let season = [entry(7, Downloading, (0, None), Some(("Dark", 5)))];
    let one = OfflineLiveContent {
        remaining: 1,
        single: Some("i7".into()),
        ..content(OfflineLivePhase::Transferring, Some(MINUTE))
    };
    let said = card(&one, &season, &words(), "fr", 0.0);
    assert_eq!(said.headline, "S01E05 · T7");
    assert_eq!(said.deep_link.as_deref(), Some("tentacle://on-device?item=i7"));
    // Le titre a quitté la liste : on compte.
    assert_eq!(card(&one, &[], &words(), "fr", 0.0).headline, "1 titre");
    let series = OfflineLiveContent {
        series_name: Some("Dark".into()),
        ..content(OfflineLivePhase::Estimating, None)
    };
    let said = card(&series, &[], &words(), "fr", 0.0);
    assert_eq!(said.headline, "Dark · 3 épisodes");
    assert!(
        said.holds,
        "le temps restant n'est pas mesuré : quelques secondes de plus"
    );
}

#[test]
fn a_wait_is_said_and_never_counted_down() {
    for (phase, said) in [
        (OfflineLivePhase::WaitingWifi, "En attente du Wi-Fi"),
        (OfflineLivePhase::WaitingNetwork, "En attente du réseau"),
        (OfflineLivePhase::Paused, "En pause"),
        (OfflineLivePhase::Retrying, "Nouvel essai dans un instant"),
        (OfflineLivePhase::Finalizing, "Dernière étape sur cet appareil…"),
        // Sans fin connue, on estime encore.
        (OfflineLivePhase::Transferring, "Calcul du temps restant…"),
    ] {
        assert_eq!(card(&content(phase, None), &[], &words(), "fr", 0.0).status, said);
    }
}

#[test]
fn the_plain_notice_counts_and_measures() {
    let said = plain_card(2, Some(42), &words(), "fr");
    assert_eq!(
        (said.headline.as_str(), said.status.as_str()),
        ("Transferts en cours", "2 titres en préparation · 42 %")
    );
    assert_eq!(plain_card(0, None, &words(), "fr").status, "1 titre en préparation");
}

#[test]
fn what_is_ready_is_said_in_one_sentence() {
    let ready = |entries: &[OfflineListEntry]| match ready_notice(entries, &words(), "fr") {
        Some(OfflineNotice::Ready { body, item_id, .. }) => (body, item_id),
        other => panic!("{other:?}"),
    };
    let film = entry(1, Complete, (9, Some(9)), None);
    let (first, second) = (
        entry(2, Complete, (9, Some(9)), Some(("Dark", 1))),
        entry(3, Complete, (9, Some(9)), Some(("Dark", 2))),
    );
    assert_eq!(
        ready(std::slice::from_ref(&film)),
        ("« T1 » est sur votre appareil.".into(), Some("i1".into()))
    );
    assert_eq!(
        ready(&[first.clone(), second.clone()]),
        ("Dark : 2 épisodes sont prêts sur votre appareil.".into(), None)
    );
    assert_eq!(
        ready(&[film, first, second]).0,
        "3 titres sont prêts sur votre appareil."
    );
    assert_eq!(ready_notice(&[], &words(), "fr"), None);
}
