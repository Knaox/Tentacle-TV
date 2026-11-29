//! Les vignettes, éprouvées seules puis contre le TypeScript (cas communs).

use serde::Deserialize;
use serde_json::{Value, json};

use super::testing::assert_json;
use super::*;
use crate::parity;

const INFO: PlaybackTrickplayInfo = PlaybackTrickplayInfo {
    width: 320.0,
    height: 180.0,
    tile_width: 10.0,
    tile_height: 10.0,
    thumbnail_count: 720.0,
    interval: 10_000.0,
    bandwidth: Some(500_000.0),
};

fn tile(position_ms: f64) -> (f64, f64, f64) {
    let coords = get_trickplay_tile(position_ms, &INFO);
    (coords.tile_index, coords.x_in_tile, coords.y_in_tile)
}

fn manifest(json: &str) -> TrickplayManifest {
    serde_json::from_str(json).unwrap()
}

/// Un manifeste d'une source `msrc-A` aux largeurs données.
fn widths(list: &[f64]) -> TrickplayManifest {
    let entries = list.iter().map(|width| {
        format!(
            r#""{width}":{}"#,
            json!(PlaybackTrickplayInfo { width: *width, ..INFO })
        )
    });
    manifest(&format!(
        r#"{{"msrc-A":{{{}}}}}"#,
        entries.collect::<Vec<_>>().join(",")
    ))
}

#[test]
fn a_position_gives_its_sheet_and_its_offset() {
    assert_eq!(tile(0.0), (0.0, 0.0, 0.0));
    // Image 3 : colonne 3, rangée 0 de la planche 0.
    assert_eq!(tile(35_000.0), (0.0, 3.0 * 320.0, 0.0));
    // Image 12 : colonne 2, rangée 1.
    assert_eq!(tile(125_000.0), (0.0, 2.0 * 320.0, 180.0));
    // 100 images par planche : l'image 100 ouvre la planche 1.
    assert_eq!(tile(1_000_000.0), (1.0, 0.0, 0.0));
    // Une position négative vaut 0.
    assert_eq!(tile(-500.0), (0.0, 0.0, 0.0));
}

#[test]
fn the_sheet_count_rounds_up() {
    assert_eq!(get_trickplay_tile_count(&INFO), 8.0);
    let exact = PlaybackTrickplayInfo {
        thumbnail_count: 100.0,
        ..INFO
    };
    assert_eq!(get_trickplay_tile_count(&exact), 1.0);
    let one_more = PlaybackTrickplayInfo {
        thumbnail_count: 101.0,
        ..INFO
    };
    assert_eq!(get_trickplay_tile_count(&one_more), 2.0);
}

#[test]
fn the_width_closest_to_320_is_taken() {
    let picked = pick_best_trickplay_width(Some(&widths(&[160.0, 320.0, 480.0])), None, None);
    assert_eq!(picked.as_ref().map(|picked| picked.width), Some(320.0));
    assert_eq!(picked.map(|picked| picked.media_source_id).as_deref(), Some("msrc-A"));
    let fallback = pick_best_trickplay_width(Some(&widths(&[240.0, 480.0])), None, None);
    assert_eq!(fallback.map(|picked| picked.width), Some(240.0));
}

#[test]
fn an_empty_or_missing_manifest_gives_nothing() {
    assert_eq!(pick_best_trickplay_width(None, None, None), None);
    assert_eq!(pick_best_trickplay_width(Some(&manifest("{}")), None, None), None);
    assert_eq!(
        pick_best_trickplay_width(Some(&manifest(r#"{"a":{}}"#)), None, None),
        None
    );
}

#[test]
fn the_requested_source_is_used_when_present_else_the_first() {
    let two = manifest(&format!(
        r#"{{"msrc-A":{{"320":{info}}},"msrc-B":{{"480":{info}}}}}"#,
        info = json!(INFO)
    ));
    let requested = pick_best_trickplay_width(Some(&two), Some("msrc-B"), None);
    assert_eq!(requested.map(|picked| picked.width), Some(480.0));
    let unknown = pick_best_trickplay_width(Some(&two), Some("msrc-X"), None);
    assert_eq!(unknown.map(|picked| picked.media_source_id).as_deref(), Some("msrc-A"));
}

#[test]
fn a_resume_past_the_last_thumbnail_is_clamped_to_it() {
    // 720 vignettes de 10 s : la dernière est l'image 719 — planche 7,
    // colonne 9, rangée 1.
    let sprite = resolve_resume_sprite(Some(&widths(&[320.0])), 90_000_000_000.0, None).unwrap();
    assert_eq!((sprite.tile_index, sprite.col, sprite.row), (7.0, 9.0, 1.0));
    assert_eq!(resolve_resume_sprite(Some(&widths(&[320.0])), 0.0, None), None);
    assert_eq!(resolve_resume_sprite(None, 600_000_000.0, None), None);
}

#[test]
fn the_token_only_leaves_when_there_is_one() {
    let with = build_trickplay_tile_url("/api/jellyfin", Some("jeton secret"), "item", "source", 320.0, 3.0);
    assert_eq!(
        with,
        "/api/jellyfin/items/item/trickplay/320/3.jpg?mediaSourceId=source&api_key=jeton%20secret"
    );
    let without = build_trickplay_tile_url("/api/jellyfin", None, "item", "source", 320.0, 3.0);
    assert_eq!(
        without,
        "/api/jellyfin/items/item/trickplay/320/3.jpg?mediaSourceId=source"
    );
    assert_eq!(
        build_trickplay_tile_url("/api/jellyfin", Some(""), "item", "source", 320.0, 3.0),
        without
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TileInput {
    position_ms: f64,
    info: PlaybackTrickplayInfo,
}

#[test]
fn the_tile_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<TileInput, Value>("playback/trickplay.tile.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let actual = json!({
            "tile": get_trickplay_tile(case.input.position_ms, &case.input.info),
            "tileCount": get_trickplay_tile_count(&case.input.info),
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SelectionInput {
    manifest: Option<TrickplayManifest>,
    media_source_id: Option<String>,
    preferred: Option<f64>,
    position_ticks: f64,
}

#[test]
fn the_selection_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<SelectionInput, Value>("playback/trickplay.selection.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let manifest = input.manifest.as_ref();
        let source = input.media_source_id.as_deref();
        let actual = json!({
            "sourceKeys": manifest.map(|manifest| manifest.0.keys()),
            "selection": pick_best_trickplay_width(manifest, source, input.preferred),
            "sprite": resolve_resume_sprite(manifest, input.position_ticks, source),
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UrlInput {
    base_url: String,
    access_token: Option<String>,
    item_id: String,
    media_source_id: String,
    width: f64,
    tile_index: f64,
}

#[test]
fn the_url_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<UrlInput, String>("playback/trickplay.url.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let url = build_trickplay_tile_url(
            &input.base_url,
            input.access_token.as_deref(),
            &input.item_id,
            &input.media_source_id,
            input.width,
            input.tile_index,
        );
        assert_eq!(url, case.expected, "{}", case.name);
    }
}
