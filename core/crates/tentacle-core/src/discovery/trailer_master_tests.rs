//! La PARITÉ du son et du maître HLS d'une bande-annonce YouTube avec le
//! TypeScript du serveur (`audioTracks.ts`, `hlsAudio.ts`, `hlsPlaylists.ts`) :
//! les cas communs de `core/parity/discovery/trailerAudio*` et `trailerMaster`
//! (des maîtres RELEVÉS, hôte et adresse neutralisés), puis la remise au
//! lecteur (le maître dans l'adresse, réduit à une hauteur).

use serde::Deserialize;
use serde_json::{Value, json};

use super::trailer_audio::{AudioAttrs, AudioTag, Xtags, audio_tag_of, choose_audio, decode_xtags, url_xtags};
use super::trailer_master::parse_master;
use super::trailer_master_audio::{AudioInventory, audio_inventory};
use super::trailer_master_render::{at_height, heights_of, inline_text, inline_url, render_master};
use super::trailer_preview_start::start_stream;
use super::trailer_stream::RelayStream;
use crate::parity::{assert_same_json, load};

#[derive(Deserialize)]
struct Attrs {
    xtags: Option<String>,
    uri: Option<String>,
    name: Option<String>,
    language: Option<String>,
}

/// `Object.entries(…)`.
fn entries(tags: &Xtags) -> Vec<[&str; 2]> {
    tags.pairs()
        .iter()
        .map(|(key, value)| [key.as_str(), value.as_str()])
        .collect()
}

#[test]
fn a_track_says_the_same_thing_about_itself() {
    let cases = load::<Attrs, Value>("discovery/trailerAudioTag.cases.json");
    assert!(cases.len() >= 20);
    for case in cases {
        let input = &case.input;
        let filled = |value: &Option<String>| value.clone().filter(|text| !text.is_empty());
        let url = filled(&input.uri).map(|uri| url_xtags(&uri)).unwrap_or_default();
        let xtags = filled(&input.xtags)
            .map(|xtags| decode_xtags(&xtags))
            .unwrap_or_default();
        let tag = audio_tag_of(AudioAttrs {
            xtags: input.xtags.as_deref(),
            uri: input.uri.as_deref(),
            name: input.name.as_deref(),
            language: input.language.as_deref(),
        });
        let said = json!({ "tag": tag, "url": entries(&url), "xtags": entries(&xtags) });
        assert_same_json(&said, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct Choosing {
    tags: Vec<AudioTag>,
    lang: Option<String>,
}

#[test]
fn the_same_track_is_chosen_never_an_automatic_dub() {
    let cases = load::<Choosing, Value>("discovery/trailerAudioChoice.cases.json");
    assert!(cases.len() >= 50);
    for case in cases {
        let choice = choose_audio(&case.input.tags, case.input.lang.as_deref());
        assert_same_json(&choice, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Inventory {
    original: Option<String>,
    #[serde(default)]
    dubbed: Vec<String>,
    #[serde(default)]
    auto_dubbed: Vec<String>,
}

#[derive(Deserialize)]
struct Urls {
    urls: Vec<String>,
}

#[test]
fn the_formats_of_an_extraction_give_the_same_inventory() {
    for case in load::<Urls, Value>("discovery/trailerAudioInventory.cases.json") {
        let urls: Vec<&str> = case.input.urls.iter().map(String::as_str).collect();
        let said = audio_inventory(&urls).map(|inventory| {
            let mut said = json!({ "dubbed": inventory.dubbed, "autoDubbed": inventory.auto_dubbed });
            if let Some(original) = inventory.original {
                said["original"] = Value::from(original);
            }
            said
        });
        assert_same_json(&said, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct Mastering {
    text: String,
    base: String,
    lang: Option<String>,
    inventory: Option<Inventory>,
    heights: Vec<Option<f64>>,
}

#[test]
fn a_master_is_read_and_rendered_the_same_way() {
    let cases = load::<Mastering, Value>("discovery/trailerMaster.cases.json");
    assert!(cases.len() >= 12);
    for case in cases {
        let input = case.input;
        let inventory = input.inventory.map(|inventory| AudioInventory {
            original: inventory.original,
            dubbed: inventory.dubbed,
            auto_dubbed: inventory.auto_dubbed,
        });
        let master = parse_master(&input.text, &input.base, input.lang.as_deref(), inventory.as_ref());
        let said = master.map(|master| {
            let texts: Vec<String> = input
                .heights
                .iter()
                .map(|height| render_master(&master, *height))
                .collect();
            json!({ "audioChoice": master.audio_choice, "heights": heights_of(&master), "texts": texts })
        });
        assert_same_json(&said, &case.expected, &case.name);
    }
}

const MASTER: &str = "#EXTM3U\n#EXT-X-INDEPENDENT-SEGMENTS\n\
#EXT-X-MEDIA:URI=\"https://m.googlevideo.com/a233\",TYPE=AUDIO,GROUP-ID=\"233\",NAME=\"Default\",DEFAULT=YES,AUTOSELECT=YES\n\
#EXT-X-MEDIA:URI=\"https://m.googlevideo.com/a234\",TYPE=AUDIO,GROUP-ID=\"234\",NAME=\"Default\",DEFAULT=YES,AUTOSELECT=YES\n\
#EXT-X-STREAM-INF:BANDWIDTH=300000,CODECS=\"avc1.4D4015,mp4a.40.5\",RESOLUTION=640x360,AUDIO=\"233\"\nhttps://m.googlevideo.com/v360\n\
#EXT-X-STREAM-INF:BANDWIDTH=1200000,CODECS=\"avc1.4D401F,mp4a.40.2\",RESOLUTION=1280x720,AUDIO=\"234\"\nhttps://m.googlevideo.com/v720\n\
#EXT-X-STREAM-INF:BANDWIDTH=3500000,CODECS=\"avc1.640028,mp4a.40.2\",RESOLUTION=1920x1080,AUDIO=\"234\"\nhttps://m.googlevideo.com/v1080\n";

#[test]
fn the_master_travels_in_the_address_and_a_preview_starts_at_the_level_that_covers_its_frame() {
    let master = parse_master(MASTER, "https://m.googlevideo.com/master", Some("fr"), None).expect("un maître");
    let text = render_master(&master, None);
    let url = inline_url(&text);
    assert_eq!(inline_text(&url), Some(text.as_str()));
    assert_eq!(
        inline_text("https://tentacle.test/api/trailers/hls/x/master.m3u8"),
        None
    );
    // Réduit à la 720p : sa variante et SON groupe audio, rien d'autre.
    let reduced = at_height(&text, 720.0);
    assert!(
        reduced.contains("v720") && !reduced.contains("v360") && !reduced.contains("v1080"),
        "{reduced}"
    );
    assert!(reduced.contains("a234") && !reduced.contains("a233"), "{reduced}");
    assert!(reduced.starts_with("#EXTM3U\n#EXT-X-INDEPENDENT-SEGMENTS\n"));
    // Une hauteur que le maître n'a pas : le même.
    assert_eq!(at_height(&text, 480.0), text);
    // Le départ d'un aperçu (mini-carte de 415 × 233 points, écran Retina) : la 720p, DANS l'adresse.
    let stream = RelayStream { url, hls: true };
    let start = start_stream(&stream, &heights_of(&master), 415.0, 233.0, 2.0);
    assert_eq!(inline_text(&start.url), Some(reduced.as_str()));
    // En densité 1 : la 360p et son groupe à elle.
    let low = start_stream(&stream, &heights_of(&master), 415.0, 233.0, 1.0);
    assert!(low.url.contains("v360") && low.url.contains("a233") && !low.url.contains("v720"));
}
