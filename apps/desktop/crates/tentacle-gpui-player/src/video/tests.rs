//! Tests PURS du lecteur du bureau : la traduction des propriétés de mpv dans l'état du port,
//! et l'ouverture d'un flux en commandes de mpv. Aucun mpv, aucune fenêtre.

use crate::contract::{
    ExternalSubtitle, LoadRequest, PlayerNotice, PlayerState, PlayerTrackId, StreamHeader, SubtitleChoice,
};

use super::load::{self, Step};
use super::mpv::Node;
use super::translate::apply;

fn map(entries: &[(&str, Node)]) -> Node {
    Node::Map(entries.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn s(v: &str) -> Node {
    Node::Str(v.to_string())
}

#[test]
fn pause_changes_say_so_once() {
    let mut state = PlayerState {
        load_id: 3,
        paused: true,
        ..Default::default()
    };
    let notice = apply(&mut state, "pause", &Node::Flag(false), &[]);
    assert_eq!(
        notice,
        Some(PlayerNotice::PlayStateChanged {
            load_id: 3,
            paused: false
        })
    );
    assert_eq!(apply(&mut state, "pause", &Node::Flag(false), &[]), None);
}

#[test]
fn an_unavailable_position_keeps_the_one_we_hold() {
    // À l'ouverture d'une reprise, l'état dit déjà où l'on reprend ; mpv dit d'abord « indisponible ».
    let mut state = PlayerState {
        position_seconds: Some(600.0),
        ..Default::default()
    };
    apply(&mut state, "time-pos", &Node::None, &[]);
    assert_eq!(state.position_seconds, Some(600.0));
    apply(&mut state, "time-pos", &Node::Double(600.4), &[]);
    assert_eq!(state.position_seconds, Some(600.4));
}

#[test]
fn the_hdr_couple_is_read_from_source_and_target() {
    let mut state = PlayerState::default();
    let source = map(&[
        ("w", Node::Int(3840)),
        ("h", Node::Int(2160)),
        ("primaries", s("bt.2020")),
        ("gamma", s("pq")),
        ("sig-peak", Node::Double(4.93)),
        ("colormatrix", s("dolbyvision")),
    ]);
    apply(&mut state, "video-params", &source, &[]);
    apply(
        &mut state,
        "video-target-params",
        &map(&[("primaries", s("bt.2020")), ("gamma", s("pq"))]),
        &[],
    );
    let v = state.video.expect("vidéo");
    assert_eq!((v.width, v.height), (3840, 2160));
    assert_eq!(v.source.transfer.as_deref(), Some("pq"));
    assert_eq!(v.source.dolby_vision, Some(true));
    assert_eq!(v.target.and_then(|t| t.transfer).as_deref(), Some("pq"));
}

#[test]
fn a_target_unknown_to_mpv_stays_unknown() {
    let mut state = PlayerState::default();
    apply(&mut state, "video-target-params", &Node::None, &[]);
    assert_eq!(state.video.and_then(|v| v.target), None);
}

#[test]
fn tracks_split_by_kind_and_external_subtitles_keep_their_key() {
    let mut state = PlayerState::default();
    let list = Node::Array(vec![
        map(&[("id", Node::Int(1)), ("type", s("video"))]),
        map(&[
            ("id", Node::Int(1)),
            ("type", s("audio")),
            ("lang", s("fre")),
            ("ff-index", Node::Int(1)),
            ("demux-channel-count", Node::Int(6)),
            ("default", Node::Flag(true)),
        ]),
        map(&[
            ("id", Node::Int(2)),
            ("type", s("sub")),
            ("external-filename", s("https://j/sub.vtt")),
        ]),
    ]);
    let externals = [("https://j/sub.vtt".to_string(), "7".to_string())];
    let notice = apply(&mut state, "track-list", &list, &externals);
    assert!(matches!(notice, Some(PlayerNotice::TracksChanged { .. })));
    assert_eq!(state.audio_tracks.len(), 1);
    assert_eq!(state.audio_tracks[0].channels, Some(6));
    assert_eq!(state.subtitle_tracks[0].external_key.as_deref(), Some("7"));
    apply(&mut state, "sid", &Node::Int(2), &externals);
    assert_eq!(state.current_subtitle, SubtitleChoice::External("7".into()));
    apply(&mut state, "sid", &Node::Flag(false), &externals);
    assert_eq!(state.current_subtitle, SubtitleChoice::Off);
}

#[test]
fn buffered_ranges_come_from_the_demuxer_cache() {
    let mut state = PlayerState::default();
    let cache = map(&[(
        "seekable-ranges",
        Node::Array(vec![map(&[("start", Node::Double(0.0)), ("end", Node::Double(42.5))])]),
    )]);
    apply(&mut state, "demuxer-cache-state", &cache, &[]);
    assert_eq!(state.buffered.len(), 1);
    assert_eq!(state.buffered[0].end, 42.5);
}

#[test]
fn opening_sets_headers_options_then_loads_with_per_file_options() {
    let request = LoadRequest {
        url: "https://jellyfin/master.m3u8".into(),
        start_seconds: 754.25,
        start_paused: true,
        audio: Some(PlayerTrackId("2".into())),
        subtitle: SubtitleChoice::Embedded(PlayerTrackId("3".into())),
        headers: vec![StreamHeader {
            name: "Authorization".into(),
            value: "MediaBrowser a=\"b, c\"".into(),
        }],
        engine_options: vec![("cache-secs".into(), "30".into()), ("vo".into(), "null".into())],
        ..Default::default()
    };
    let steps = load::steps(&request);
    assert!(matches!(&steps[0], Step::Command(a) if a[2] == "clr"));
    // L'en-tête entier, virgule comprise : `append` ne coupe pas.
    assert!(matches!(&steps[1], Step::Command(a) if a[3] == "Authorization: MediaBrowser a=\"b, c\""));
    assert_eq!(steps[2], Step::Set("cache-secs".into(), "30".into()));
    // `vo` est à la surface, jamais à l'écran.
    assert_eq!(steps.len(), 4);
    let Step::Command(load) = &steps[3] else {
        panic!("loadfile attendu")
    };
    assert_eq!(load[0], "loadfile");
    assert_eq!(load[4], "start=754.25,pause=yes,aid=2,sid=3");
}

#[test]
fn the_back_reserve_follows_the_stream_bitrate_and_is_set_once() {
    let back = |request: &LoadRequest| -> Vec<String> {
        load::steps(request)
            .into_iter()
            .filter_map(|step| match step {
                Step::Set(name, value) if name == "demuxer-max-back-bytes" => Some(value),
                _ => None,
            })
            .collect()
    };
    // Un palier transcodé à 4,4 Mbit/s : 20 s derrière (11 Mo), posés une seule fois.
    let light = LoadRequest {
        engine_options: load::reserve_options(Some(4_400_000.0)),
        ..Default::default()
    };
    assert_eq!(back(&light), ["11000000"]);
    // Un flux lourd, ou de débit inconnu : le plafond.
    let heavy = LoadRequest {
        engine_options: load::reserve_options(Some(60_000_000.0)),
        ..Default::default()
    };
    assert_eq!(back(&heavy), ["33554432"]);
    let unknown = LoadRequest {
        engine_options: load::reserve_options(None),
        ..Default::default()
    };
    assert_eq!(back(&unknown), ["32MiB"]);
    // Une ouverture qui ne pose rien ne touche PAS à la réserve de son cœur : l'aperçu des cartes
    // (`preview/options.rs` : rien derrière) passe par ces mêmes étapes.
    assert!(back(&LoadRequest::default()).is_empty());
}

#[test]
fn an_opening_counts_its_ahead_in_seconds_from_the_stream_bitrate() {
    let ahead = |bitrate: Option<f64>| -> Vec<(String, String)> {
        load::open_options(bitrate, false)
            .into_iter()
            .filter(|(name, _)| name == "cache-secs" || name == "demuxer-readahead-secs")
            .collect()
    };
    let both = |seconds: &str| {
        vec![
            ("cache-secs".to_owned(), seconds.to_owned()),
            ("demuxer-readahead-secs".to_owned(), seconds.to_owned()),
        ]
    };
    // Dix minutes pour un film à 20 Mbit/s (M-3 : au moins cinq) ; deux Gio d'avance pour un UHD.
    assert_eq!(ahead(Some(20_000_000.0)), both("600"));
    assert_eq!(ahead(Some(60_000_000.0)), both("286"));
    assert_eq!(ahead(None), both("300"));
}

#[test]
fn an_external_subtitle_is_added_after_loading_and_selected_if_asked() {
    let sub = |key: &str| ExternalSubtitle {
        key: key.into(),
        url: format!("https://j/{key}.vtt"),
        codec: "vtt".into(),
        language: Some("fre".into()),
        label: "Français".into(),
        forced: false,
    };
    let request = LoadRequest {
        subtitle: SubtitleChoice::External("8".into()),
        external_subtitles: vec![sub("7"), sub("8")],
        ..Default::default()
    };
    let Step::Command(load) = load::steps(&request).pop().expect("loadfile") else {
        panic!()
    };
    assert!(load[4].ends_with("sid=no"));
    // Seul le sous-titre CHOISI se charge — jamais tous les fichiers à l'ouverture.
    let add = load::subtitle_add(&request, "8").expect("le sous-titre demandé");
    assert!(matches!(&add, Step::Command(a) if a[1] == "https://j/8.vtt" && a[2] == "select" && a[3] == "Français"));
    assert_eq!(
        load::subtitle_add(&request, "9"),
        None,
        "une clé inconnue ne charge rien"
    );
}
