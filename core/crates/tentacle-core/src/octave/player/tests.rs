//! Le lecteur d'Octave de bout en bout, par la porte : un faux moteur (les
//! ordres reçus en évènements, ses états renvoyés en intentions) et un
//! Jellyfin de doublure pour les sources.

use serde_json::{Value, json};

use super::rig::{Rig, id, track};

fn key(n: usize) -> String {
    format!("jf:{}", id(n))
}

#[test]
fn a_click_shows_the_track_at_once_and_the_engine_plays_when_the_source_is_known() {
    let rig = Rig::new(3);
    let host = &rig.host;
    // La réponse au clic porte déjà le titre et « Pause »…
    let clicked = host.ask(json!({ "domain": "octave", "type": "player", "do": "playList", "tracks": [track(0), track(1), track(2)], "index": 0, "contextId": "album:x" }))["data"].clone();
    assert_eq!(clicked["snapshot"]["current"]["title"], "Titre 0");
    assert_eq!(
        (
            clicked["snapshot"]["wantsPlay"].clone(),
            clicked["snapshot"]["phase"].clone()
        ),
        (json!(true), json!("starting"))
    );
    // … AVANT que la source soit connue : la réponse au clic n'en porte pas l'origine.
    assert_eq!(clicked["snapshot"]["origin"], Value::Null);
    host.settle();
    assert_eq!(rig.commands(), ["play Titre 0"]);
    assert_eq!(rig.state()["snapshot"]["origin"], "library");

    // Le son arrive : la progression démarre, l'écoute est rapportée, le suivant est préchargé.
    let playing = rig.engine_state("playing", &key(0), 1_200);
    assert_eq!(playing["snapshot"]["phase"], "playing");
    assert_eq!(
        playing["position"],
        json!({ "positionMs": 1200.0, "durationMs": 180_000, "running": true })
    );
    assert_eq!(rig.commands(), ["setNext Titre 1"]);
    assert_eq!(rig.reports(), ["Playing"]);
    // Un état d'un AUTRE titre ne touche pas la barre.
    assert_eq!(
        rig.engine_state("paused", "jf:autre", 5)["snapshot"]["phase"],
        "playing"
    );
}

#[test]
fn a_gapless_change_moves_the_queue_without_restarting_the_engine() {
    let rig = Rig::new(3);
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(1), track(2)], "index": 0 }));
    rig.engine_state("playing", &key(0), 0);
    rig.commands();
    let advanced = rig.engine(json!({ "type": "advanced", "fromKey": key(0), "toKey": key(1) }));
    assert_eq!(advanced["snapshot"]["current"]["title"], "Titre 1");
    assert_eq!(advanced["position"]["positionMs"], 0.0);
    assert_eq!(
        rig.commands(),
        ["setNext Titre 2"],
        "le moteur joue déjà : seul son suivant change"
    );
    // Un enchaînement que le lecteur n'attendait pas est ignoré.
    assert_eq!(
        rig.engine(json!({ "type": "advanced", "toKey": "jf:inconnu" }))["snapshot"]["current"]["title"],
        "Titre 1"
    );
    // Fin du dernier titre : plus rien à lire.
    rig.engine_state("playing", &key(1), 0);
    rig.engine(json!({ "type": "advanced", "toKey": key(2) }));
    assert_eq!(rig.commands(), ["setNext"]);
    let ended = rig.engine_state("ended", &key(2), 180_000);
    assert_eq!(
        (
            ended["snapshot"]["phase"].clone(),
            ended["snapshot"]["wantsPlay"].clone()
        ),
        (json!("ended"), json!(false))
    );
    assert!(rig.reports().last().unwrap().starts_with("Playing/Stopped"));
}

#[test]
fn a_chosen_track_without_a_source_stays_and_can_be_retried() {
    let rig = Rig::new(1);
    let failed = rig.act(json!({ "do": "playList", "tracks": [track(5), track(0)], "index": 0 }));
    let now = rig.state();
    assert_eq!(failed["snapshot"]["phase"], "starting");
    assert_eq!(
        (
            now["snapshot"]["phase"].clone(),
            now["snapshot"]["error"].clone(),
            now["snapshot"]["wantsPlay"].clone()
        ),
        (json!("error"), json!("noSource"), json!(false))
    );
    assert_eq!(
        now["snapshot"]["current"]["title"], "Titre 5",
        "un titre CHOISI n'est jamais sauté"
    );
    rig.host.advance(5_000);
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 5");
    assert_eq!(rig.commands(), Vec::<String>::new());
    // « Lecture » vaut « Réessayer » : la source est redemandée.
    let asked = rig.host.http.requests().len();
    rig.act(json!({ "do": "resume" }));
    assert!(rig.host.http.requests().len() > asked);
    assert_eq!(rig.state()["snapshot"]["error"], "noSource");
}

#[test]
fn a_chained_track_without_a_source_is_skipped_but_not_three_in_a_row() {
    let rig = Rig::new(1);
    // Titre 0 lisible, puis quatre sans source.
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(6), track(7), track(8), track(9)], "index": 0 }));
    rig.engine_state("playing", &key(0), 0);
    rig.engine_state("ended", &key(0), 180_000);
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 6");
    assert_eq!(rig.state()["snapshot"]["error"], "noSource");
    rig.host.advance(1_500);
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 7");
    rig.host.advance(1_500);
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 8");
    // Le troisième d'affilée : le lecteur s'arrête dessus, c'est l'utilisateur qui décide.
    rig.host.advance(10_000);
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 8");
}

#[test]
fn transport_gestures_drive_the_engine_like_the_bar() {
    let rig = Rig::new(3);
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(1), track(2)], "index": 1 }));
    rig.engine_state("playing", &key(1), 4_000);
    rig.commands();
    assert_eq!(rig.act(json!({ "do": "pause" }))["snapshot"]["phase"], "paused");
    assert_eq!(rig.act(json!({ "do": "toggle" }))["snapshot"]["wantsPlay"], true);
    assert_eq!(rig.commands(), ["pause", "resume"]);
    // « Précédent » après 3 s : le titre reprend ; avant : le titre d'avant.
    rig.act(json!({ "do": "previous" }));
    assert_eq!(rig.commands(), ["seek"]);
    rig.engine_state("playing", &key(1), 500);
    assert_eq!(
        rig.act(json!({ "do": "previous" }))["snapshot"]["current"]["title"],
        "Titre 0"
    );
    assert_eq!(rig.commands(), ["play Titre 0"]);
    assert_eq!(
        rig.act(json!({ "do": "next" }))["snapshot"]["current"]["title"],
        "Titre 1"
    );
    rig.commands();
    // Le volume : monter le son d'un lecteur muet lui rend la voix à l'écran.
    rig.act(json!({ "do": "toggleMute" }));
    let louder = rig.act(json!({ "do": "setVolume", "volume": 1.7 }));
    assert_eq!(
        (
            louder["snapshot"]["volume"].clone(),
            louder["snapshot"]["muted"].clone()
        ),
        (json!(1.0), json!(false))
    );
    assert_eq!(rig.commands(), ["setMuted", "setVolume"]);
    // Les contrôles du système sont ces mêmes gestes ; « stop » vide la file.
    rig.engine(json!({ "type": "remote", "command": "pause" }));
    assert_eq!(rig.state()["snapshot"]["wantsPlay"], false);
    let stopped = rig.engine(json!({ "type": "remote", "command": "stop" }));
    assert_eq!(
        (
            stopped["snapshot"]["current"].clone(),
            stopped["view"]["currentUid"].clone()
        ),
        (Value::Null, Value::Null)
    );
    assert_eq!(rig.commands(), ["pause", "stop"]);
}

#[test]
fn a_restored_session_starts_at_its_position_on_the_first_play() {
    let rig = Rig::new(2);
    let saved = json!({ "v": 1, "tracks": [track(0), track(1)], "cursor": 1, "original": [0, 1], "shuffle": false, "repeat": "off", "contextId": null, "positionMs": 42_000 });
    rig.host
        .ask(json!({ "domain": "octave", "type": "liveRestore", "saved": saved }));
    // Chercher dans la barre déplace la reprise, sans rien dire au moteur.
    rig.act(json!({ "do": "seek", "positionMs": 50_000 }));
    assert_eq!(rig.commands(), Vec::<String>::new());
    assert_eq!(rig.state()["restoredAtMs"], 50_000);
    // La session reprise est dans la barre, en pause ; « Lecture » la démarre à sa position.
    assert_eq!(
        (
            rig.state()["snapshot"]["phase"].clone(),
            rig.state()["snapshot"]["current"]["title"].clone()
        ),
        (json!("paused"), json!("Titre 1"))
    );
    rig.act(json!({ "do": "resume" }));
    let events = rig.events.borrow().clone();
    let play = events
        .iter()
        .find(|event| event["type"] == "engine" && event["command"]["command"] == "play")
        .expect("le moteur démarre");
    assert_eq!(
        (
            play["command"]["track"]["title"].clone(),
            play["command"]["startMs"].clone()
        ),
        (json!("Titre 1"), json!(50_000.0))
    );
    assert_eq!(rig.state()["restoredAtMs"], Value::Null);
}

#[test]
fn a_kept_copy_plays_from_the_device_without_a_request_and_an_unavailable_track_is_only_told() {
    let rig = Rig::new(0);
    let kept = json!({ "trackKey": key(4), "url": "", "origin": "library", "complete": true, "sizeBytes": 1, "durationMs": 99_000, "format": null, "replayGain": null, "expiresAt": null, "kept": { "userId": "u" } });
    rig.act(json!({ "do": "kept", "sources": { key(4): kept } }));
    let before = rig.host.http.requests().len();
    let grey = json!({ "key": "ext:demo:g", "title": "Grisé", "artists": [], "unavailable": "notPublic" });
    let played = rig.act(json!({ "do": "playList", "tracks": [track(4), grey], "index": 0 }));
    assert_eq!(
        rig.host.http.requests().len(),
        before,
        "la copie gardée se lit sans réseau"
    );
    assert_eq!(rig.commands(), ["play Titre 4"]);
    assert_eq!(
        (
            rig.state()["snapshot"]["fromDevice"].clone(),
            rig.state()["snapshot"]["durationMs"].clone()
        ),
        (json!(true), json!(99_000))
    );
    // Un clic sur le titre grisé de la file : rien ne démarre, l'application le dit.
    let uid = played["view"]["contextQueue"][0].as_str().unwrap().to_owned();
    rig.events.borrow_mut().clear();
    let told = rig.act(json!({ "do": "queue", "gesture": { "type": "jumpTo", "uid": uid } }));
    assert_eq!(told["snapshot"]["current"]["title"], "Titre 4");
    let unavailable: Vec<Value> = rig
        .events
        .borrow()
        .iter()
        .filter(|event| event["type"] == "trackUnavailable")
        .cloned()
        .collect();
    assert_eq!(unavailable.len(), 1);
    assert_eq!(unavailable[0]["track"]["title"], "Grisé");
}

#[test]
fn the_engine_losing_the_track_gets_it_back_on_play_and_a_stale_source_is_refreshed() {
    let rig = Rig::new(2);
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(1)], "index": 0 }));
    rig.engine_state("playing", &key(0), 30_000);
    rig.act(json!({ "do": "pause" }));
    rig.commands();
    // L'application est revenue : le moteur ne tient plus rien.
    rig.engine(json!({ "type": "state", "state": { "status": "idle", "trackKey": null, "positionMs": 0 } }));
    rig.act(json!({ "do": "resume" }));
    let events = rig.events.borrow().clone();
    let play = events
        .iter()
        .rev()
        .find(|event| event["type"] == "engine" && event["command"]["command"] == "play")
        .expect("le titre est redonné au moteur");
    assert_eq!(play["command"]["startMs"], 30_000.0);
    rig.commands();
    // Le moteur demande une source fraîche : elle lui est redonnée sous SA clé.
    rig.engine(json!({ "type": "needSource", "trackKey": key(0) }));
    assert_eq!(rig.commands(), ["swapSource"]);
}

#[test]
fn a_track_from_an_extension_has_no_source_yet() {
    // ⚠️ Le contrat de musique des extensions n'est pas encore porté : un titre
    // d'extension ne se résout pas par le cœur. Ce test tient la limite à l'œil.
    let rig = Rig::new(0);
    let external = json!({ "key": "ext:demo:1", "jellyfinId": null, "external": { "pluginId": "demo", "id": "1" }, "title": "Ailleurs", "artists": [], "availability": "remote" });
    rig.act(json!({ "do": "playList", "tracks": [external], "index": 0 }));
    assert_eq!(rig.state()["snapshot"]["error"], "noSource");
}

#[test]
fn a_page_that_hides_reports_the_listen_stopped_without_stopping_the_engine() {
    let rig = Rig::new(2);
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(1)], "index": 0 }));
    rig.host.settle();
    rig.engine_state("playing", &key(0), 4_000);
    rig.commands();
    let before = rig.reports().len();
    let told = rig.act(json!({ "do": "reportStopped" }));
    rig.host.settle();
    // L'écoute est dite arrêtée ; le moteur, lui, ne reçoit rien, et la barre ne bouge pas.
    assert_eq!(rig.reports()[before..], ["Playing/Stopped"]);
    assert_eq!(rig.commands(), Vec::<String>::new());
    assert_eq!(told["snapshot"]["phase"], "playing");
}
