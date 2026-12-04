//! La séance de lecture, par la porte, dans les deux modes.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_URL, TEST_TOKEN};
use crate::playback::door_net_testing::{Mode, both_modes};
use crate::playback::watch::strip_overview_html;

fn episode(id: &str, number: i64, name: &str) -> Value {
    json!({ "Id": id, "Type": "Episode", "Name": name, "SeriesId": "serie1", "SeriesName": "Banc Passages",
        "ParentIndexNumber": 1, "IndexNumber": number, "Overview": "<p>Un <b>résumé</b> &amp; plus</p>",
        "ParentBackdropImageTags": ["t"], "ParentBackdropItemId": "serie1" })
}

fn answer_episode(mode: &Mode) {
    let mut item = episode("ep2", 2, "Deux");
    item["RunTimeTicks"] = json!(900_000_000);
    // Le logo de la SÉRIE, comme Jellyfin le joint à un épisode.
    item["ParentLogoItemId"] = json!("serie1");
    item["ParentLogoImageTag"] = json!("lg");
    item["UserData"] = json!({ "PlaybackPositionTicks": 300_000_000 });
    item["Trickplay"] = json!({ "src2": { "320": { "Width": 320, "Height": 180, "TileWidth": 10, "TileHeight": 10,
        "ThumbnailCount": 100, "Interval": 10_000 } } });
    item["MediaSources"] = json!([{ "Id": "src2", "DefaultAudioStreamIndex": 1, "MediaStreams": [
        { "Type": "Video", "Index": 0, "Codec": "h264" },
        { "Type": "Audio", "Index": 1, "Codec": "aac", "Language": "FRE", "DisplayTitle": "Français - AAC - Stéréo" },
        { "Type": "Audio", "Index": 2, "Codec": "ac3", "Title": "Commentaire" },
        { "Type": "Subtitle", "Index": 3, "Codec": "subrip", "Language": "fre", "IsExternal": true, "IsForced": true },
    ] }]);
    mode.answer(HttpMethod::Get, "/Items/ep2", 200, &item.to_string());
    let episodes = json!({ "Items": [episode("ep1", 1, "Un"), episode("ep2", 2, "Deux"), episode("ep3", 3, "Trois")] });
    mode.answer(HttpMethod::Get, "/Shows/serie1/Episodes", 200, &episodes.to_string());
}

#[test]
fn an_episode_comes_with_its_tracks_its_resume_and_its_neighbours() {
    for mode in both_modes() {
        answer_episode(&mode);
        let watch = mode.ask(json!({ "type": "watchItem", "itemId": "ep2" }));
        assert_eq!(watch["title"], "Banc Passages", "{}", mode.name);
        assert_eq!(watch["episodeLine"], "S01E02 — Deux");
        assert_eq!(watch["runtimeSeconds"], 90.0);
        assert_eq!(watch["resumeSeconds"], 30.0);
        assert_eq!(watch["defaultAudioIndex"], 1.0);
        assert_eq!(watch["audioTracks"][0]["label"], "Français - AAC - Stéréo");
        assert_eq!(watch["audioTracks"][0]["language"], "fre");
        assert_eq!(watch["audioTracks"][1]["label"], "Commentaire - AC3");
        let subtitle = &watch["subtitleTracks"][0];
        assert_eq!(subtitle["label"], "fre - SUBRIP");
        assert_eq!(subtitle["external"], true);
        assert_eq!(subtitle["forced"], true);
        let url = subtitle["url"].as_str().unwrap_or_default();
        match mode.name {
            "direct" => assert_eq!(
                url,
                format!("{TEST_JELLYFIN_URL}/Videos/ep2/src2/Subtitles/3/Stream.vtt?ApiKey={TEST_TOKEN}")
            ),
            _ => assert!(url.starts_with(&format!(
                "{TEST_SERVER_URL}/api/jellyfin/Videos/ep2/src2/Subtitles/3/Stream.vtt"
            ))),
        }
        assert_eq!(watch["previousEpisode"]["itemId"], "ep1");
        assert_eq!(watch["nextEpisode"]["title"], "S01E03 — Trois");
        assert_eq!(watch["nextEpisode"]["description"], "Un résumé & plus");
        let logo = watch["logoUrl"].as_str().unwrap_or_default();
        assert!(
            logo.contains("/Items/serie1/Images/Logo?maxHeight=320&quality=90&tag=lg"),
            "le logo de la série, à l'adresse de la fiche : {logo}"
        );
        let poster = watch["posterUrl"].as_str().unwrap_or_default();
        assert!(
            poster.contains("/Items/serie1/Images/Backdrop?maxWidth=1920&quality=80"),
            "{poster}"
        );
    }
}

#[test]
fn a_film_has_no_episode_line_and_no_neighbours() {
    for mode in both_modes() {
        let film = json!({ "Id": "film1", "Type": "Movie", "Name": "Metropolis", "MediaSources": [] });
        mode.answer(HttpMethod::Get, "/Items/film1", 200, &film.to_string());
        let watch = mode.ask(json!({ "type": "watchItem", "itemId": "film1" }));
        assert_eq!(watch["title"], "Metropolis");
        assert!(watch["episodeLine"].is_null());
        assert!(watch["nextEpisode"].is_null());
        assert!(
            mode.sent_lines().iter().all(|line| !line.contains("/Shows/")),
            "aucun voisin demandé"
        );
    }
}

#[test]
fn a_film_shows_its_own_logo_and_one_without_is_written() {
    for mode in both_modes() {
        let film = json!({ "Id": "film2", "Type": "Movie", "Name": "Nosferatu", "ImageTags": { "Logo": "own" } });
        mode.answer(HttpMethod::Get, "/Items/film2", 200, &film.to_string());
        let watch = mode.ask(json!({ "type": "watchItem", "itemId": "film2" }));
        let logo = watch["logoUrl"].as_str().unwrap_or_default();
        assert!(
            logo.contains("/Items/film2/Images/Logo?maxHeight=320&quality=90&tag=own"),
            "{}: {logo}",
            mode.name
        );
        let bare = json!({ "Id": "film3", "Type": "Movie", "Name": "Sans logo", "ImageTags": { "Primary": "p" } });
        mode.answer(HttpMethod::Get, "/Items/film3", 200, &bare.to_string());
        let watch = mode.ask(json!({ "type": "watchItem", "itemId": "film3" }));
        assert!(watch["logoUrl"].is_null(), "pas de logo : le titre s'écrit");
    }
}

#[test]
fn a_missing_title_is_a_closed_refusal() {
    let [mode, _] = both_modes();
    mode.answer(HttpMethod::Get, "/Items/absent", 404, "{}");
    let reply = mode
        .host
        .ask(json!({ "domain": "playback", "type": "watchItem", "itemId": "absent" }));
    assert_eq!(reply["status"], "refused");
    assert_eq!(reply["code"], "not_found");
}

#[test]
fn an_overview_loses_its_markup() {
    assert_eq!(strip_overview_html("Sans balise"), "Sans balise");
    assert_eq!(strip_overview_html("Un<br/>deux &lt;trois&gt;"), "Un deux <trois>");
}

#[test]
fn the_seek_bar_thumbnail_is_a_ready_frame() {
    for mode in both_modes() {
        answer_episode(&mode);
        let watch = mode.ask(json!({ "type": "watchItem", "itemId": "ep2" }));
        let selection = watch["trickplay"].clone();
        assert_eq!(selection["width"], 320.0, "{}", mode.name);
        let frame = mode.ask(
            json!({ "type": "trickplayFrame", "itemId": "ep2", "selection": selection,
            "positionMs": 25_000 }),
        );
        assert_eq!((frame["x"].clone(), frame["y"].clone()), (json!(640.0), json!(0.0)));
        assert_eq!(frame["sheetWidth"], 3_200.0);
        let url = frame["url"].as_str().unwrap_or_default();
        // En direct, Jellyfin sert la planche par SA route ; avec serveur, c'est celle du relais.
        let route = if mode.name == "direct" {
            "/Videos/ep2/Trickplay/320/0.jpg?mediaSourceId=src2"
        } else {
            "/items/ep2/trickplay/320/0.jpg?mediaSourceId=src2"
        };
        assert!(url.contains(route), "{} : {url}", mode.name);
    }
}
