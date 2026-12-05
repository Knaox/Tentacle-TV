use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};

use super::mapping::{format_of, row_from_item};
use super::paging::{clamp_limit, next_cursor, parse_cursor};
use super::playlist_order::{
    PlaylistEntryRef, TailRewrite, inserted_order, keeping_all, moved_order, plan_rewrite, reordered_order,
};
use super::to_music::{ArtFrom, ViewContext, artwork_url, to_album, to_artist, to_playlist, to_track};
use crate::parity;

#[test]
fn in_direct_mode_the_cover_is_served_by_jellyfin_and_the_flag_comes_from_the_item() {
    let item = json!({ "Id": "AAAA-bbbb", "Type": "Audio", "Name": "t", "ImageTags": { "Primary": "tag é" }, "UserData": { "IsFavorite": true } });
    let row = row_from_item(&item).unwrap();
    // La racine de Jellyfin telle que la session la tient : la barre finale ne double pas.
    let art = ArtFrom::Jellyfin {
        base: " http://192.168.1.20:8096/jellyfin/ ",
    };
    let ctx = ViewContext {
        favorites: None,
        artist_mbids: None,
        art,
    };
    let track = to_track(&row, &ctx);
    // Une adresse ABSOLUE : en direct, le client n'a pas de serveur Tentacle contre qui résoudre un chemin.
    assert_eq!(
        track["artworkUrl"],
        "http://192.168.1.20:8096/jellyfin/Items/aaaabbbb/Images/Primary?tag=tag%20%C3%A9"
    );
    assert_eq!(track["favorite"], true);
    assert_eq!(track["key"], "jf:aaaabbbb");
    assert_eq!(artwork_url(Some("seul"), art), None);
    // Avec le serveur Tentacle, un chemin à SA racine, que le client résout (contrat gelé).
    assert_eq!(
        artwork_url(Some("aaaabbbb/t"), ArtFrom::Tentacle).as_deref(),
        Some("/api/music/artwork/aaaabbbb?tag=t")
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MappingInput {
    item: Value,
    favorites: Vec<String>,
    artist_mbids: HashMap<String, String>,
}

#[test]
fn the_mapping_matches_the_server_rules_on_the_shared_cases() {
    let cases = parity::load::<MappingInput, Value>("octave/library-mapping.cases.json");
    assert!(cases.len() >= 25, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let favorites = |id: &str| input.favorites.iter().any(|known| known == id);
        let ctx = ViewContext {
            favorites: Some(&favorites),
            artist_mbids: Some(&input.artist_mbids),
            art: ArtFrom::Tentacle,
        };
        let row = row_from_item(&input.item);
        let of = |kind: &str| row.as_ref().filter(|row| row.kind == kind);
        let got = json!({
            "kind": row.as_ref().map(|row| row.kind),
            "track": of("track").map(|row| to_track(row, &ctx)),
            "album": of("album").map(|row| to_album(row, &ctx)),
            "artist": of("artist").map(|row| to_artist(row, &ctx, true)),
            "artistBefore": of("artist").map(|row| to_artist(row, &ctx, false)),
            "format": format_of(input.item.get("MediaSources").and_then(|sources| sources.get(0))),
            "sizeBytes": row.as_ref().and_then(|row| row.size_bytes.clone()),
            "normalizationGain": row.as_ref().and_then(|row| row.normalization_gain.clone()),
        });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

#[test]
fn playlists_match_the_server_rule_on_the_shared_cases() {
    let cases = parity::load::<Value, Value>("octave/library-playlists.cases.json");
    assert!(cases.len() >= 4);
    for case in cases {
        assert_eq!(
            to_playlist(&case.input, ArtFrom::Tentacle),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    entry_id: String,
    item_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OrderInput {
    current: Vec<Entry>,
    insert: Vec<String>,
    position: Option<f64>,
    r#move: String,
    new_index: f64,
    reorder: Vec<String>,
    desired: Vec<String>,
}

fn plan_json(plan: Option<TailRewrite>) -> Value {
    plan.map_or(
        Value::Null,
        |plan| json!({ "remove": plan.remove, "append": plan.append }),
    )
}

#[test]
fn the_playlist_order_matches_the_server_rules_on_the_shared_cases() {
    let cases = parity::load::<OrderInput, Value>("octave/library-order.cases.json");
    assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = case.input;
        let current: Vec<PlaylistEntryRef> = input
            .current
            .into_iter()
            .map(|entry| PlaylistEntryRef {
                entry_id: entry.entry_id,
                item_id: entry.item_id,
            })
            .collect();
        let inserted = inserted_order(&current, &input.insert, input.position);
        let got = json!({
            "insertPlan": plan_json(plan_rewrite(&current, &inserted)),
            "inserted": inserted,
            "moved": moved_order(&current, &input.r#move, input.new_index),
            "reordered": reordered_order(&current, &input.reorder),
            "plan": plan_json(plan_rewrite(&current, &input.desired)),
        });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct PageInput {
    cursor: Value,
    limit: Value,
    offset: usize,
    taken: usize,
    total: usize,
}

#[test]
fn paging_matches_the_server_rules_on_the_shared_cases() {
    let cases = parity::load::<PageInput, Value>("octave/library-paging.cases.json");
    assert!(cases.len() >= 9);
    for case in cases {
        let input = &case.input;
        let got = json!({
            "offset": parse_cursor(input.cursor.as_str()),
            "limit": clamp_limit(Some(&input.limit), 50, 200),
            "next": next_cursor(input.offset, input.taken, input.total),
        });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

#[test]
fn a_rewrite_never_loses_an_entry_the_wanted_order_forgot() {
    // M-19 : « n » posé hors de l'écriture entre les deux lectures reste, à la fin ; rien n'est doublé.
    let entry = |id: &str| PlaylistEntryRef {
        entry_id: format!("e-{id}"),
        item_id: id.to_owned(),
    };
    let after = [entry("a"), entry("n"), entry("b"), entry("x")];
    let desired: Vec<String> = ["x", "a", "b"].iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(keeping_all(&after, &desired), ["x", "a", "b", "n"]);
    assert_eq!(keeping_all(&after[..1], &desired), desired);
}
