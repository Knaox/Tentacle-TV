use serde_json::json;
use tentacle_client::FicheTrailers;

use super::choices;

fn trailers(target: serde_json::Value) -> FicheTrailers {
    let entry = |kind: &str, id: &str, name: &str| {
        let playback = match kind {
            "youtube" => json!({ "kind": "youtube", "ytId": id }),
            "dailymotion" => json!({ "kind": "dailymotion", "videoId": id }),
            _ => json!({ "kind": "jellyfin", "itemId": id }),
        };
        json!({ "scope": { "kind": "movie" }, "playback": playback, "name": name,
                "version": "localized", "type": "trailer", "source": "tmdb" })
    };
    serde_json::from_value(json!({
        "catalog": true,
        "entries": [entry("jellyfin", "local", "Locale"), entry("youtube", "yt1", "VF"), entry("dailymotion", "dm1", "VO")],
        "complete": true,
        "language": "fr",
        "target": target,
        "remote": [
            { "Url": "https://www.youtube.com/watch?v=yt1", "Name": "VF", "type": "Trailer" },
            { "Url": "https://www.youtube.com/watch?v=yt9", "Name": "Teaser", "type": "Teaser" }
        ]
    }))
    .expect("une réponse du moteur")
}

#[test]
fn the_viewer_lists_online_videos_and_opens_the_wanted_one() {
    let (list, index) = choices(&trailers(serde_json::Value::Null), None);
    // La bande-annonce de la bibliothèque n'y est pas (elle se lit au lecteur) ; la vidéo de
    // `remote` déjà au catalogue n'est pas doublée.
    let keys: Vec<&str> = list.iter().map(|choice| choice.key.as_str()).collect();
    assert_eq!(keys, ["yt1", "dm1", "https://www.youtube.com/watch?v=yt9"]);
    assert_eq!(index, 0);
    assert!(list[2].relay.is_none());
    assert_eq!(choices(&trailers(serde_json::Value::Null), Some("dm1")).1, 1);
    assert_eq!(
        choices(
            &trailers(serde_json::Value::Null),
            Some("https://www.youtube.com/watch?v=yt9")
        )
        .1,
        2
    );
}

#[test]
fn without_a_key_the_viewer_opens_what_the_button_targets() {
    let target = json!({ "kind": "relay", "entry": { "scope": { "kind": "movie" },
        "playback": { "kind": "dailymotion", "videoId": "dm1" }, "name": "VO",
        "version": "original", "type": "trailer", "source": "tmdb" } });
    assert_eq!(choices(&trailers(target), None).1, 1);
}
