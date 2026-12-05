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
    // La bande-annonce de la bibliothèque y est (M-11 : lue ici, sans rapport) ; la vidéo de
    // `remote` déjà au catalogue n'est pas doublée.
    let keys: Vec<&str> = list.iter().map(|choice| choice.key.as_str()).collect();
    assert_eq!(keys, ["local", "yt1", "dm1", "https://www.youtube.com/watch?v=yt9"]);
    assert_eq!(index, 0);
    assert_eq!(list[0].local.as_deref(), Some("local"));
    assert!(list[0].relay.is_none() && list[0].url.is_empty());
    assert!(list[3].relay.is_none() && list[3].local.is_none());
    assert_eq!(choices(&trailers(serde_json::Value::Null), Some("dm1")).1, 2);
    assert_eq!(
        choices(
            &trailers(serde_json::Value::Null),
            Some("https://www.youtube.com/watch?v=yt9")
        )
        .1,
        3
    );
}

#[test]
fn without_a_key_the_viewer_opens_what_the_button_targets() {
    let target = json!({ "kind": "relay", "entry": { "scope": { "kind": "movie" },
        "playback": { "kind": "dailymotion", "videoId": "dm1" }, "name": "VO",
        "version": "original", "type": "trailer", "source": "tmdb" } });
    assert_eq!(choices(&trailers(target), None).1, 2);
}

#[test]
fn the_local_target_of_the_button_plays_here_even_off_catalogue() {
    // Au catalogue : la cible locale est choisie.
    let (list, index) = choices(&trailers(json!({ "kind": "local", "itemId": "local" })), None);
    assert_eq!(list[index].local.as_deref(), Some("local"));
    // Absente du catalogue : elle passe en tête, et c'est elle qui joue.
    let (list, index) = choices(&trailers(json!({ "kind": "local", "itemId": "ailleurs" })), None);
    assert_eq!((index, list[0].local.as_deref()), (0, Some("ailleurs")));
    assert_eq!(list.len(), 5);
}

#[test]
fn la_cle_d_un_titre_absent() {
    use super::source::title_key;
    use tentacle_client::TrailerPreviewMediaType;
    assert_eq!(title_key("movie:603"), Some((603.0, TrailerPreviewMediaType::Movie)));
    assert_eq!(title_key("tv:1399"), Some((1399.0, TrailerPreviewMediaType::Tv)));
    assert_eq!(title_key("person:1"), None);
    assert_eq!(title_key("movie:0"), None);
    assert_eq!(title_key("movie:abc"), None);
    assert_eq!(title_key("603"), None);
}

#[test]
fn l_action_d_un_titre_absent_se_lit_sans_element() {
    let action: super::OpenTrailer =
        serde_json::from_value(json!({ "title": "movie:603", "lang": "en" })).expect("l'action d'un titre absent");
    assert!(action.item_id.is_empty());
    assert_eq!(action.title.as_deref(), Some("movie:603"));
    // L'action d'avant (la fiche de la bibliothèque) se lit comme avant.
    let action: super::OpenTrailer = serde_json::from_value(json!({ "item_id": "abc" })).expect("l'action d'avant");
    assert_eq!(
        (action.item_id.as_str(), action.title, action.lang.as_str()),
        ("abc", None, "fr")
    );
}
