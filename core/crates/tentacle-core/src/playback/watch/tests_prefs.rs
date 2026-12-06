//! Les pistes d'ouverture suivent les préférences Tentacle du compte (retours du 05/12, demande 3) :
//! le serveur les résout ; sans préférence qui s'applique, les pistes de Jellyfin restent.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::path_and_query;
use crate::playback::door_net_testing::Mode;

fn answer_film(mode: &Mode, item_pref: &str, resolved: &str) {
    let film = json!({ "Id": "film1", "Type": "Movie", "Name": "Metropolis", "ParentId": "dossier",
        "OriginalLanguage": "ja",
        "MediaSources": [{ "Id": "src1", "DefaultAudioStreamIndex": 1, "DefaultSubtitleStreamIndex": 4,
            "MediaStreams": [
                { "Type": "Video", "Index": 0, "Codec": "h264" },
                { "Type": "Audio", "Index": 1, "Codec": "aac", "Language": "fre", "IsDefault": true },
                { "Type": "Audio", "Index": 2, "Codec": "aac", "Language": "jpn", "Title": "VO" },
                { "Type": "Subtitle", "Index": 3, "Codec": "ass", "Language": "fre" },
                { "Type": "Subtitle", "Index": 4, "Codec": "ass", "Language": "eng", "IsForced": true },
        ] }] });
    mode.answer(HttpMethod::Get, "/Items/film1", 200, &film.to_string());
    let ancestors = json!([{ "Id": "dossier" }, { "Id": "biblio" }, { "Id": "racine" }]);
    mode.answer(HttpMethod::Get, "/Items/film1/Ancestors", 200, &ancestors.to_string());
    let http = &mode.host.http;
    http.json(HttpMethod::Get, "/api/preferences/item/film1", 200, item_pref);
    http.json(HttpMethod::Post, "/api/preferences/resolve", 200, resolved);
}

const RESOLVED: &str = r#"{"audioIndex":2,"subtitleIndex":3}"#;

fn resolve_body(mode: &Mode) -> Option<Value> {
    mode.host.http.requests().iter().find_map(|request| {
        (path_and_query(&request.url) == "/api/preferences/resolve")
            .then(|| serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or_default())
    })
}

#[test]
fn la_preference_de_la_bibliotheque_choisit_l_audio_et_les_sous_titres() {
    let mode = Mode::server();
    answer_film(&mode, "null", RESOLVED);
    let prefs = r#"[{"libraryId":"biblio","audioLang":"jpn","subtitleLang":"fre","subtitleMode":"always"}]"#;
    mode.host.http.json(HttpMethod::Get, "/api/preferences/", 200, prefs);
    let watch = mode.ask(json!({ "type": "watchItem", "itemId": "film1" }));
    assert_eq!(watch["defaultAudioIndex"], 2.0, "{watch}");
    assert_eq!(watch["defaultSubtitleIndex"], 3.0, "{watch}");
    let body = resolve_body(&mode).expect("la résolution est demandée au serveur");
    assert_eq!(body["libraryId"], "dossier", "{body}");
    assert_eq!(body["libraryIds"], json!(["dossier", "biblio", "racine"]), "{body}");
    assert_eq!(body["itemId"], "film1", "{body}");
    assert_eq!(body["originalLanguage"], "ja", "{body}");
    assert_eq!(
        body["audioTracks"][1],
        json!({ "index": 2.0, "language": "jpn", "title": "VO" }),
        "{body}"
    );
    assert_eq!(
        body["subtitleTracks"][1],
        json!({ "index": 4.0, "language": "eng", "isForced": true }),
        "{body}"
    );
}

#[test]
fn aucun_sous_titre_voulu_se_dit_moins_un() {
    let mode = Mode::server();
    answer_film(&mode, "null", r#"{"audioIndex":1,"subtitleIndex":-1}"#);
    let prefs = r#"[{"libraryId":"biblio","audioLang":null,"subtitleLang":null,"subtitleMode":"none"}]"#;
    mode.host.http.json(HttpMethod::Get, "/api/preferences/", 200, prefs);
    let watch = mode.ask(json!({ "type": "watchItem", "itemId": "film1" }));
    assert_eq!(watch["defaultSubtitleIndex"], -1.0, "{watch}");
}

#[test]
fn sans_preference_qui_s_applique_les_pistes_de_jellyfin_restent() {
    let mode = Mode::server();
    answer_film(&mode, "null", RESOLVED);
    // Une préférence existe, mais pour une AUTRE bibliothèque.
    let prefs = r#"[{"libraryId":"ailleurs","audioLang":"jpn","subtitleLang":"fre","subtitleMode":"always"}]"#;
    mode.host.http.json(HttpMethod::Get, "/api/preferences/", 200, prefs);
    let watch = mode.ask(json!({ "type": "watchItem", "itemId": "film1" }));
    assert_eq!(watch["defaultAudioIndex"], 1.0, "{watch}");
    assert_eq!(watch["defaultSubtitleIndex"], 4.0, "{watch}");
    assert!(resolve_body(&mode).is_none(), "rien à résoudre");
}

#[test]
fn le_choix_propre_au_contenu_suffit_a_demander_la_resolution() {
    let mode = Mode::server();
    let own = r#"{"itemId":"film1","audioLang":"jpn","subtitleLang":"fre","subtitleMode":"always"}"#;
    answer_film(&mode, own, RESOLVED);
    mode.host.http.json(HttpMethod::Get, "/api/preferences/", 200, "[]");
    let watch = mode.ask(json!({ "type": "watchItem", "itemId": "film1" }));
    assert_eq!(watch["defaultAudioIndex"], 2.0, "{watch}");
}

#[test]
fn sans_serveur_tentacle_rien_ne_change() {
    let mode = Mode::direct();
    answer_film(&mode, "null", RESOLVED);
    let watch = mode.ask(json!({ "type": "watchItem", "itemId": "film1" }));
    assert_eq!(watch["defaultAudioIndex"], 1.0, "{watch}");
    assert_eq!(watch["defaultSubtitleIndex"], 4.0, "{watch}");
}
