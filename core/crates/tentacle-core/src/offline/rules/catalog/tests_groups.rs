//! Regroupement, navigation et mises en avant du catalogue, éprouvés seuls
//! puis contre le TypeScript (cas communs).

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::*;
use crate::offline::rules::parity_exact::assert_exact;
use crate::parity;
use crate::playback::js_number::js_number_string;

fn episode(item_id: &str, season: Option<f64>, number: Option<f64>, played: bool) -> OfflineCatalogEntry {
    OfflineCatalogEntry {
        item_id: item_id.to_owned(),
        status: "complete".to_owned(),
        kind: Some("episode".to_owned()),
        title: Some(item_id.to_owned()),
        series_name: Some("Les Shadoks".to_owned()),
        series_id: Some("s1".to_owned()),
        season_id: season.map(|season| format!("saison-{season}")),
        index_number: number,
        parent_index_number: season,
        played,
        ..OfflineCatalogEntry::default()
    }
}

fn ids(entries: &[OfflineCatalogEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.item_id.as_str()).collect()
}

#[test]
fn episodes_gather_by_season_then_by_series_in_broadcast_order() {
    let film = OfflineCatalogEntry {
        item_id: "film".to_owned(),
        status: "complete".to_owned(),
        kind: Some("movie".to_owned()),
        title: Some("Été indien".to_owned()),
        ..OfflineCatalogEntry::default()
    };
    let entries = [
        episode("s2e1", Some(2.0), Some(1.0), false),
        episode("s1e2", Some(1.0), Some(2.0), false),
        film,
        episode("s1e1", Some(1.0), Some(1.0), true),
        episode("sans numéro", Some(1.0), None, false),
    ];
    let groups = group_offline_entries(&entries);
    assert_eq!(ids(&groups.movies), ["film"]);
    assert_eq!(groups.seasons.len(), 2);
    // Sans numéro : à la fin, plutôt qu'exclu.
    assert_eq!(ids(&groups.seasons[0].episodes), ["s1e1", "s1e2", "sans numéro"]);
    let series = group_seasons_by_series(&groups.seasons);
    assert_eq!((series.len(), series[0].episode_count), (1, 4.0));
    assert_eq!(season_label(Some(2.0)).key, "downloads:seasonLabel");
    assert_eq!(season_label(None).key, "downloads:seasonUnknown");
}

#[test]
fn the_next_episode_crosses_seasons_and_next_up_follows_the_last_one_seen() {
    let entries = [
        episode("s1e1", Some(1.0), Some(1.0), true),
        episode("s1e2", Some(1.0), Some(2.0), true),
        episode("s2e1", Some(2.0), Some(1.0), false),
    ];
    let navigation = find_adjacent_local_episodes(&entries, Some("s1e2"));
    assert_eq!(navigation.previous_episode.map(|item| item.id).as_deref(), Some("s1e1"));
    assert_eq!(navigation.next_episode.map(|item| item.id).as_deref(), Some("s2e1"));
    assert_eq!(ids(&pick_next_up_entries(&entries, 12.0)), ["s2e1"]);
    assert_eq!(
        pick_series_play_target(&entries).map(|entry| entry.item_id).as_deref(),
        Some("s2e1")
    );
    // Une série ne prend qu'une diapositive du bandeau.
    assert_eq!(pick_hero_entries(&entries, 5.0).len(), 1);
}

#[derive(Deserialize)]
struct OrderInput {
    a: Option<String>,
    b: Option<String>,
}

#[test]
fn the_title_order_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<OrderInput, f64>("offline/catalog.titleOrder.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    let titled = |title: &Option<String>| OfflineCatalogEntry {
        title: title.clone(),
        ..OfflineCatalogEntry::default()
    };
    for case in cases {
        let order = match by_episode_number(&titled(&case.input.a), &titled(&case.input.b)) {
            Ordering::Less => -1.0,
            Ordering::Equal => 0.0,
            Ordering::Greater => 1.0,
        };
        assert_eq!(order, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct GroupInput {
    entries: Vec<OfflineCatalogEntry>,
    needle: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GroupAnswer<'a> {
    groups: &'a OfflineGroups,
    series: &'a [OfflineSeriesGroup],
    season_keys: Vec<String>,
    series_keys: Vec<String>,
    watch: Vec<OfflineWatchState>,
    group_watch: OfflineWatchState,
    seasons_matching: Vec<bool>,
    series_matching: Vec<bool>,
    searched: &'a Value,
    labels: Vec<String>,
}

/// Le libellé tel que le rend la fonction `t` du test TypeScript : `clé|paramètres`.
fn label(season_number: Option<f64>) -> String {
    let label = season_label(season_number);
    let options = label.num.map_or_else(
        || "null".to_owned(),
        |num| format!("{{\"num\":{}}}", js_number_string(num)),
    );
    format!("{}|{options}", label.key)
}

#[test]
fn the_groups_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<GroupInput, Value>("offline/catalog.offlineGroups.cases.json");
    assert!(cases.len() >= 40, "le jeu de cas communs est trop mince");
    for case in cases {
        let (entries, needle) = (&case.input.entries, case.input.needle.as_str());
        // La recherche (`matchesSearch`, shared) : ce que le TypeScript en a répondu, candidat par candidat.
        let searched = &case.expected["searched"];
        let matches = |candidate: &str, _: &str| {
            let rows = searched.as_array().map_or(&[][..], Vec::as_slice);
            let row = rows.iter().find(|row| row[0].as_str() == Some(candidate));
            row.and_then(|row| row[1].as_bool())
                .unwrap_or_else(|| panic!("candidat hors table : {candidate}"))
        };
        let groups = group_offline_entries(entries);
        let series = group_seasons_by_series(&groups.seasons);
        let answer = GroupAnswer {
            season_keys: entries.iter().map(season_key_of).collect(),
            series_keys: entries.iter().map(series_key_of_entry).collect(),
            watch: entries.iter().map(watch_state_of).collect(),
            group_watch: group_watch_state(entries),
            seasons_matching: groups
                .seasons
                .iter()
                .map(|group| season_group_matches(group, needle, &matches))
                .collect(),
            series_matching: series
                .iter()
                .map(|group| series_group_matches(group, needle, &matches))
                .collect(),
            labels: [Some(2.0), Some(0.0), Some(1.5), None].map(label).to_vec(),
            groups: &groups,
            series: &series,
            searched,
        };
        assert_exact(&answer, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NavigationInput {
    entries: Vec<OfflineCatalogEntry>,
    item_id: Option<String>,
}

#[test]
fn the_episode_navigation_matches_the_typescript_rule_on_the_shared_cases() {
    let cases =
        parity::load::<NavigationInput, OfflineLocalEpisodeNavigation>("offline/catalog.localEpisodeNav.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let navigation = find_adjacent_local_episodes(&case.input.entries, case.input.item_id.as_deref());
        assert_eq!(navigation, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct HighlightInput {
    entries: Vec<OfflineCatalogEntry>,
    max: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HighlightExpected {
    resume: Vec<String>,
    hero: Vec<String>,
    next_up: Vec<String>,
    target: Option<String>,
    in_progress: Vec<bool>,
    remaining: Vec<f64>,
}

#[test]
fn the_highlights_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<HighlightInput, HighlightExpected>("offline/catalog.offlineHighlights.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let (entries, expected, name) = (&case.input.entries, &case.expected, &case.name);
        let max = |default| case.input.max.unwrap_or(default);
        assert_eq!(
            ids(&pick_resume_entries(entries, max(12.0))),
            expected.resume,
            "reprendre — {name}"
        );
        assert_eq!(
            ids(&pick_hero_entries(entries, max(5.0))),
            expected.hero,
            "bandeau — {name}"
        );
        assert_eq!(
            ids(&pick_next_up_entries(entries, max(12.0))),
            expected.next_up,
            "à suivre — {name}"
        );
        let target = pick_series_play_target(entries).map(|entry| entry.item_id);
        assert_eq!(target, expected.target, "à lire — {name}");
        let in_progress: Vec<bool> = entries.iter().map(is_in_progress).collect();
        assert_eq!(in_progress, expected.in_progress, "entamés — {name}");
        let remaining: Vec<f64> = entries.iter().map(remaining_ticks).collect();
        assert_eq!(remaining, expected.remaining, "restant — {name}");
    }
}
