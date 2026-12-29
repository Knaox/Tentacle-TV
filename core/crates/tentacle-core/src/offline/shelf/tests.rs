//! Les deux pages entières, sur les mêmes lignes : « Sur cet appareil » et l'accueil hors ligne.

use super::device::view as device_view;
use super::home::{HomeAsk, view as home_view};
use super::queue::OfflineRowState;
use super::testing::entry;
use crate::host::testing::TestHost;
use crate::library::search::text::matches_search;
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus::{Complete, Downloading, Error, Paused, Queued};

const GIB: i64 = 1024 * 1024 * 1024;
const HOUR: i64 = 36_000_000_000;

/// Un film entamé, un autre vu, une série de deux épisodes prêts, un troisième qui arrive.
fn sample() -> Vec<OfflineListEntry> {
    let mut begun = entry(1, Complete, (3 * GIB, Some(3 * GIB)), None);
    begun.title = Some("Dune".into());
    (begun.position_ticks, begun.runtime_ticks) = (HOUR / 2, Some(HOUR));
    begun.last_played_at = Some(9);
    let mut seen = entry(2, Complete, (GIB, Some(GIB)), None);
    (seen.title, seen.played) = (Some("Élan".into()), true);
    let mut library = entry(3, Complete, (GIB, Some(GIB)), Some(("Zone", 1)));
    (library.library_id, library.library_name) = (Some("séries".into()), Some("Séries".into()));
    vec![
        begun,
        seen,
        library,
        entry(4, Complete, (GIB, Some(GIB)), Some(("Zone", 2))),
        entry(5, Downloading, (GIB / 2, Some(GIB)), Some(("Zone", 3))),
    ]
}

#[test]
fn the_device_page_says_what_arrives_what_is_ready_and_the_room() {
    let host = TestHost::new();
    let page = device_view(&host.context(), sample(), 6 * GIB, Some(40 * GIB), "fr");
    let queue = page.queue.expect("un titre arrive");
    assert_eq!((queue.percent, queue.flying, queue.count), (Some(50), 1, 1));
    assert_eq!((queue.can_pause, queue.can_resume, queue.failed), (true, false, 0));
    let row = &queue.rows[0];
    assert_eq!(
        (row.state, row.percent, row.series),
        (OfflineRowState::Running, Some(50), false)
    );
    // Deux films, puis la série sur une ligne : ses deux épisodes prêts, le premier à lire.
    let titles: Vec<&str> = page.ready.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["Dune", "Élan", "Zone"]);
    let zone = &page.ready[2];
    assert_eq!(
        (zone.episodes, zone.play_item_id.as_str(), zone.files.len()),
        (2, "i3", 2)
    );
    assert_eq!(page.ready[0].percent, Some(50.0));
    let episodes: Vec<i64> = zone.titles.iter().map(|title| title.name.episode).collect();
    assert_eq!(episodes, [1, 2]);
    assert_eq!(page.watched_files, [2]);
    assert!(page.used_text.starts_with('6') && page.free_text.is_some_and(|free| free.starts_with("40")));
}

#[test]
fn a_season_on_the_way_is_one_row_with_the_state_of_its_liveliest_episode() {
    let host = TestHost::new();
    let mut held = entry(2, Paused, (0, Some(100)), Some(("Zone", 2)));
    held.paused_by_user = true;
    let season = vec![
        entry(1, Error, (0, Some(100)), Some(("Zone", 1))),
        held,
        entry(3, Queued, (0, Some(100)), Some(("Zone", 3))),
    ];
    let queue = device_view(&host.context(), season, 0, None, "fr")
        .queue
        .expect("en route");
    assert_eq!(queue.rows.len(), 1);
    let row = &queue.rows[0];
    assert_eq!((row.series, row.count, row.state), (true, 3, OfflineRowState::Queued));
    assert_eq!(queue.failed, 1, "l'échec d'un épisode ne se perd pas dans sa série");
    assert!(row.can_pause && row.can_resume);
    assert_eq!(row.files, [1, 2, 3]);
    let states: Vec<OfflineRowState> = row.titles.iter().map(|title| title.state).collect();
    assert_eq!(
        states,
        [
            OfflineRowState::Failed,
            OfflineRowState::Paused,
            OfflineRowState::Queued
        ]
    );
}

#[test]
fn an_empty_device_shows_nothing_on_the_way() {
    let host = TestHost::new();
    let page = device_view(&host.context(), Vec::new(), 0, None, "fr");
    assert!(page.queue.is_none() && page.ready.is_empty() && page.free_text.is_none());
}

fn asked<'a>(search: &'a str, library_id: Option<&'a str>) -> HomeAsk<'a> {
    HomeAsk {
        search,
        library_id,
        lang: "fr",
    }
}

#[test]
fn the_offline_home_resumes_follows_and_puts_every_work_in_order() {
    let home = home_view(&sample(), None, &asked("", None), &matches_search);
    assert_eq!(home.titles, 4, "ce qui arrive encore n'y est pas");
    assert_eq!(home.resume.len(), 1);
    let begun = &home.resume[0];
    assert_eq!(
        (begun.item_id.as_str(), begun.percent, begun.minutes_left),
        ("i1", Some(50.0), Some(30))
    );
    let works: Vec<&str> = home.works.iter().map(|card| card.name.title.as_str()).collect();
    assert_eq!(works, ["Dune", "Élan", "Zone"]);
    let zone = &home.works[2];
    assert_eq!((zone.episodes, zone.detail_id.as_str()), (2, "s-Zone"));
    assert_eq!(home.libraries.len(), 1);
    assert_eq!((home.libraries[0].works, home.libraries[0].films), (1, false));
}

#[test]
fn the_offline_home_searches_without_accents_and_filters_by_library() {
    let found = |ask: &HomeAsk<'_>| -> Vec<String> {
        let home = home_view(&sample(), None, ask, &matches_search);
        home.works.into_iter().map(|card| card.name.title).collect()
    };
    assert_eq!(found(&asked("elan", None)), ["Élan"]);
    assert_eq!(found(&asked("zon", None)), ["Zone"]);
    assert_eq!(found(&asked("", Some("séries"))), ["Zone"]);
    // Le compte des titres, lui, ne dépend pas de ce qu'on cherche : la page n'est pas « vide ».
    assert_eq!(
        home_view(&sample(), None, &asked("rien", None), &matches_search).titles,
        4
    );
}
