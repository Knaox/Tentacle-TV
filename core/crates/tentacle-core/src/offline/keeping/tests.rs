//! Ce que la feuille propose, et ce qui part en file.

use serde_json::{Value, json};

use super::choice::{OfflineKeepChoice, entry_of};
use super::device::OfflineKeepDevice;
use super::sheet::{OfflineKeepScope, OfflineKeepSheet, SheetAsk, sheet};
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::rules::catalog::DeviceIndex;
use crate::offline::rules::connectivity::OfflineSystem;
use crate::offline::rules::sync::OfflineDownloadCapabilities;

const IPHONE: OfflineKeepDevice = OfflineKeepDevice {
    system: OfflineSystem::Ios,
    av1: false,
};
const ANDROID: OfflineKeepDevice = OfflineKeepDevice {
    system: OfflineSystem::Android,
    av1: false,
};

fn rights() -> OfflineDownloadCapabilities {
    OfflineDownloadCapabilities {
        downloads: true,
        remux_downloads: true,
        light_downloads: true,
        audio_conversion: true,
        light_presets: vec!["p480".into(), "p1080".into(), "pmax".into()],
    }
}

/// Un film en 4K, deux langues, un sous-titre texte intégré, un externe en ASS, un en image.
fn film(video: &str, container: &str) -> Value {
    json!({
        "Id": "film", "Type": "Movie", "Name": "Large", "RunTimeTicks": 36_000_000_000_i64,
        "MediaSources": [{ "Id": "ms", "Container": container, "Size": 9_000_000_000_i64, "MediaStreams": [
            { "Type": "Video", "Index": 0, "Codec": video, "Width": 3840, "Height": 1608 },
            { "Type": "Audio", "Index": 1, "Codec": "aac", "Language": "eng", "DisplayTitle": "Anglais 5.1", "IsDefault": true },
            { "Type": "Audio", "Index": 2, "Codec": "inconnu", "Language": "fra", "DisplayTitle": "Français" },
            { "Type": "Subtitle", "Index": 3, "Codec": "subrip", "Language": "fra" },
            { "Type": "Subtitle", "Index": 4, "Codec": "ass", "Language": "eng", "IsExternal": true, "IsForced": true },
            { "Type": "Subtitle", "Index": 5, "Codec": "PGSSUB", "Language": "fra", "DisplayTitle": "Français (PGS)" },
        ] }],
    })
}

fn episode(n: i64, container: &str) -> Value {
    json!({
        "Id": format!("e{n}"), "Type": "Episode", "Name": format!("Épisode {n}"), "SeriesId": "s", "SeriesName": "Zone",
        "IndexNumber": n, "ParentIndexNumber": 1, "SeasonName": "Saison 1", "RunTimeTicks": 6_000_000_000_i64,
        "MediaSources": [{ "Container": container, "Size": 1_000_000_000_i64, "MediaStreams": [
            { "Type": "Video", "Index": 0, "Codec": "h264", "Width": 1920, "Height": 800 },
            { "Type": "Audio", "Index": n, "Codec": "aac", "Language": "jpn" },
        ] }],
    })
}

fn seen(scope: OfflineKeepScope, asked: &Value, titles: &[Value], device: OfflineKeepDevice) -> OfflineKeepSheet {
    let on_device = DeviceIndex::of(&[crate::offline::shelf::testing::entry(
        2,
        OfflineStatus::Complete,
        (1, Some(1)),
        None,
    )]);
    sheet(&SheetAsk {
        asked,
        scope,
        titles,
        device,
        rights: &rights(),
        on_device: &on_device,
        lang: "fr",
    })
}

fn ids(sheet: &OfflineKeepSheet) -> Vec<&str> {
    sheet.versions.iter().map(|version| version.id.as_str()).collect()
}

#[test]
fn a_film_offers_its_original_then_what_the_server_lightens() {
    let film = film("hevc", "mkv");
    let sheet = seen(OfflineKeepScope::Title, &film, std::slice::from_ref(&film), IPHONE);
    // Le palier que le serveur ne sert pas (720p) et l'ancien `pmax` ne se proposent pas.
    assert_eq!(ids(&sheet), ["original", "p1080", "p480"]);
    assert_eq!(sheet.versions[0].picture.as_deref(), Some("4K"));
    assert_eq!(sheet.versions[0].sizes, [Some(9_000_000_000)]);
    assert!(sheet.versions[1].sizes[0] > sheet.versions[2].sizes[0]);
    assert!(sheet.scopes.is_empty());
    let labels = |tracks: &[super::sheet::OfflineKeepTrack]| tracks.iter().map(|t| t.label.clone()).collect::<Vec<_>>();
    assert_eq!(labels(&sheet.audio), ["Anglais 5.1", "Français"]);
    assert_eq!(labels(&sheet.image_subtitles), ["Français (PGS)"]);
    assert_eq!(sheet.notes.unplayable_audio, ["Français"]);
    assert_eq!(sheet.notes.light_audio.as_deref(), Some("Anglais 5.1"));
    assert!(!sheet.notes.light_only);
}

#[test]
fn an_original_this_phone_cannot_read_is_not_offered() {
    let film = film("av1", "mkv");
    let on_old = seen(OfflineKeepScope::Title, &film, std::slice::from_ref(&film), IPHONE);
    assert_eq!(ids(&on_old), ["p1080", "p480"]);
    assert!(on_old.notes.light_only);
    let recent = OfflineKeepDevice { av1: true, ..IPHONE };
    assert_eq!(
        ids(&seen(
            OfflineKeepScope::Title,
            &film,
            std::slice::from_ref(&film),
            recent
        ))[0],
        "original"
    );
}

#[test]
fn a_light_version_is_never_taller_nor_heavier_than_what_it_lightens() {
    let mut small = film("h264", "mkv");
    small["MediaSources"][0]["MediaStreams"][0]["Width"] = json!(1280);
    small["MediaSources"][0]["MediaStreams"][0]["Height"] = json!(534);
    let of = |film: &Value| {
        let sheet = seen(OfflineKeepScope::Title, film, std::slice::from_ref(film), IPHONE);
        ids(&sheet).into_iter().map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(of(&small), ["original", "p480"], "pas de 1080p tiré d'un 720p");
    small["MediaSources"][0]["Size"] = json!(300_000_000);
    assert_eq!(of(&small), ["original"], "l'original pèse déjà moins");
    // Illisible ici et tout petit : le plus léger reste, sans lui rien ne se garderait.
    small["MediaSources"][0]["MediaStreams"][0]["Codec"] = json!("av1");
    small["MediaSources"][0]["MediaStreams"][0]["Width"] = json!(640);
    small["MediaSources"][0]["MediaStreams"][0]["Height"] = json!(360);
    assert_eq!(of(&small), ["p480"]);
}

#[test]
fn a_season_offers_only_what_every_episode_offers_and_says_what_is_already_here() {
    let mut taken = episode(2, "mkv");
    taken["Id"] = json!("i2");
    let season = [episode(1, "mkv"), taken];
    let sheet = seen(OfflineKeepScope::Season, &season[0], &season, IPHONE);
    assert_eq!((sheet.name.as_str(), sheet.scopes.len()), ("Zone", 3));
    assert_eq!(ids(&sheet)[0], "original");
    assert_eq!(sheet.versions[0].sizes, [Some(1_000_000_000), Some(1_000_000_000)]);
    let state: Vec<bool> = sheet.titles.iter().map(|title| title.taken).collect();
    assert_eq!(state, [false, true]);
    // Une langue, pas une piste : ses index changent d'un épisode à l'autre.
    assert_eq!(sheet.audio.len(), 1);
    assert_eq!(sheet.audio[0].id, "jpn");
    let mixed = [episode(1, "mkv"), episode(3, "rm")];
    assert_eq!(
        ids(&seen(OfflineKeepScope::Season, &mixed[0], &mixed, IPHONE)),
        ["p1080", "p480"]
    );
}

fn choice(version: &str) -> OfflineKeepChoice {
    OfflineKeepChoice {
        version: version.into(),
        audio: None,
        burn_subtitle: None,
        delete_after_minutes: None,
    }
}

fn subtitles(entry: &crate::offline::engine::enqueue_types::OfflineEnqueueItemInput) -> Vec<(f64, String, String)> {
    let specs = entry.subtitles.clone().unwrap_or_default();
    specs
        .into_iter()
        .map(|spec| (spec.index, spec.format, spec.lang_tag))
        .collect()
}

#[test]
fn subtitles_follow_the_player_that_will_read_the_file() {
    let external = (4.0, "ass".to_owned(), "eng-forced".to_owned());
    let embedded = (3.0, "vtt".to_owned(), "fra".to_owned());
    // Un MKV sur iPhone : le lecteur avancé lit la piste dans le fichier.
    let mkv = entry_of(&film("hevc", "mkv"), &choice("original"), IPHONE).expect("une entrée");
    assert_eq!(subtitles(&mkv), std::slice::from_ref(&external));
    assert_eq!(
        (mkv.container_ext.as_str(), mkv.expected_size),
        ("mkv", Some(9_000_000_000))
    );
    // Android le lit avec son lecteur, comme l'Allégé partout : la piste a son fichier.
    let android = entry_of(&film("hevc", "mkv"), &choice("original"), ANDROID).expect("une entrée");
    assert_eq!(subtitles(&android), [embedded.clone(), external.clone()]);
    let light = entry_of(&film("hevc", "mkv"), &choice("p480"), IPHONE).expect("une entrée");
    assert_eq!(subtitles(&light), [embedded, external]);
    assert_eq!(
        (light.variant.as_str(), light.preset.as_deref()),
        ("light", Some("p480"))
    );
}

#[test]
fn the_choices_of_the_sheet_reach_the_queue() {
    let asked = OfflineKeepChoice {
        audio: Some("fra".into()),
        burn_subtitle: Some(5),
        delete_after_minutes: Some(1_440),
        ..choice("p1080")
    };
    let light = entry_of(&film("hevc", "mkv"), &asked, IPHONE).expect("une entrée");
    assert_eq!(
        (light.audio_stream_index, light.burn_subtitle_index),
        (Some(2), Some(5))
    );
    assert_eq!(
        (light.auto_delete_after_watch, light.auto_delete_delay_minutes),
        (true, Some(1_440))
    );
    // L'original part tel quel : ni piste choisie, ni sous-titre incrusté.
    let original = OfflineKeepChoice {
        version: "original".into(),
        ..asked
    };
    let original = entry_of(&film("hevc", "mkv"), &original, IPHONE).expect("une entrée");
    assert_eq!(
        (original.audio_stream_index, original.burn_subtitle_index),
        (None, None)
    );
}
