//! La règle, puis ce qu'elle fait d'une vraie écoute : le banc du lecteur, un faux moteur audio, un vrai changement de
//! séance.

use serde_json::{Value, json};

use super::{MusicMoment, MusicScope, MusicVerdict, verdict};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};
use crate::octave::player::rig::{Rig, id, track};
use crate::session::{Session, install};

const MOMENTS: [MusicMoment; 4] = [
    MusicMoment::Video,
    MusicMoment::ModeLeft,
    MusicMoment::CodePassed,
    MusicMoment::AccountLeft,
];

#[test]
fn the_rule_depends_on_the_device() {
    use MusicVerdict::{Keep, Pause, Stop};
    // Le téléphone, la tablette : film, Octave quitté, code, autre compte.
    assert_eq!(
        MOMENTS.map(|moment| verdict(MusicScope::App, moment)),
        [Pause, Keep, Stop, Stop]
    );
    // Le bureau : la musique vit avec Octave.
    assert_eq!(
        MOMENTS.map(|moment| verdict(MusicScope::Mode, moment)),
        [Keep, Stop, Keep, Keep]
    );
}

/// Deux titres, le premier joue à 30 s.
fn listening(scope: Option<&str>) -> Rig {
    playing(Rig::new(3), scope)
}

fn playing(rig: Rig, scope: Option<&str>) -> Rig {
    if let Some(scope) = scope {
        rig.engine(json!({ "type": "attach", "absoluteSources": true, "scope": scope }));
    }
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(1)], "index": 0, "contextId": "album:a" }));
    rig.engine_state("playing", &format!("jf:{}", id(0)), 30_000);
    rig.commands();
    rig
}

fn moment(rig: &Rig, moment: &str) -> Value {
    let told = rig
        .host
        .ask(json!({ "domain": "octave", "type": "musicMoment", "moment": moment }));
    rig.host.settle();
    told["data"].clone()
}

fn queue_length(rig: &Rig) -> usize {
    rig.host.ask(json!({ "domain": "octave", "type": "liveQueue" }))["data"]["queue"]["items"]
        .as_array()
        .map_or(0, Vec::len)
}

/// L'essai du bureau : quitter Octave arrête la musique et vide la file, qu'il ait dit ou non à quoi elle tient.
#[test]
fn on_the_desktop_leaving_octave_stops_the_music_and_empties_the_queue() {
    for scope in [None, Some("mode")] {
        let rig = listening(scope);
        let told = moment(&rig, "modeLeft");
        assert_eq!(rig.commands(), ["stop"]);
        assert_eq!(
            (told["snapshot"]["current"].clone(), queue_length(&rig)),
            (Value::Null, 0)
        );
        assert_eq!(
            moment(&rig, "modeLeft")["snapshot"]["phase"],
            "idle",
            "rien en cours : rien à faire"
        );
        assert!(rig.commands().is_empty());
    }
}

#[test]
fn on_the_desktop_nothing_else_touches_the_music() {
    let rig = listening(None);
    assert_eq!(moment(&rig, "video")["snapshot"]["wantsPlay"], true);
    assert_eq!(moment(&rig, "codePassed")["snapshot"]["wantsPlay"], true);
    install(&rig.host.context(), Some(someone_else(&rig)));
    rig.host.settle();
    assert_eq!((rig.commands(), queue_length(&rig)), (Vec::<String>::new(), 2));
}

#[test]
fn on_a_phone_the_music_goes_on_when_octave_is_left() {
    let rig = listening(Some("app"));
    let told = moment(&rig, "modeLeft");
    assert_eq!(
        (told["snapshot"]["wantsPlay"].clone(), queue_length(&rig)),
        (json!(true), 2)
    );
    assert!(rig.commands().is_empty(), "aucun ordre au moteur audio");
}

#[test]
fn a_video_pauses_the_music_which_waits_for_its_own_play_button() {
    let rig = listening(Some("app"));
    let told = moment(&rig, "video");
    assert_eq!(
        rig.commands(),
        ["pause", "handOver"],
        "la vidéo reçoit aussi l'écran verrouillé"
    );
    assert_eq!(
        (
            told["snapshot"]["phase"].clone(),
            told["position"]["positionMs"].clone(),
            queue_length(&rig)
        ),
        (json!("paused"), json!(30_000.0), 2)
    );
    // La vidéo finie, rien ne repart seul ; « Lecture » reprend à sa place.
    rig.engine_state("paused", &format!("jf:{}", id(0)), 30_000);
    assert!(rig.commands().is_empty());
    rig.act(json!({ "do": "toggle" }));
    assert_eq!(rig.commands(), ["resume"]);
}

#[test]
fn a_paused_music_still_gives_the_lock_screen_to_the_video() {
    let rig = listening(Some("app"));
    rig.act(json!({ "do": "pause" }));
    rig.commands();
    moment(&rig, "video");
    assert_eq!(rig.commands(), ["handOver"]);
}

/// L'ordre de lecture d'une séance vidéo du moteur suffit : personne n'a à le dire à la musique.
#[test]
fn a_film_opened_by_the_engine_pauses_the_music_by_itself() {
    let rig = listening(Some("app"));
    let load = json!({ "load": 1, "engine": "system", "kind": "file", "url": "https://jellyfin.test/film",
        "reopening": false, "startSeconds": 0.0, "offsetSeconds": 0.0, "startPaused": false, "audio": null,
        "subtitle": { "kind": "off" }, "files": [], "durationSeconds": null, "title": "Mire", "subtitleLine": null,
        "posterUrl": null, "bitrate": null, "reserveSeconds": null, "seekBackoffSeconds": 0.0 });
    let order = json!({ "domain": "playback", "type": "session", "session": 1,
        "news": { "kind": "order", "order": { "kind": "load", "load": load } } });
    let event = serde_json::from_value(order).expect("un ordre de lecture");
    rig.host.context().events.emit(&event);
    rig.host.settle();
    assert_eq!(rig.commands(), ["pause", "handOver"]);
}

fn someone_else(rig: &Rig) -> Session {
    let mut session = Session::clone(&rig.host.context().session.current().expect("une séance"));
    session.user.id = "22222222222222222222222222222222".to_owned();
    session.jellyfin.token = Some("jeton-factice-du-second-compte".to_owned());
    session
}

#[test]
fn another_account_stops_the_music_and_finds_none_of_it() {
    let rig = listening(Some("app"));
    let context = rig.host.context();
    let first = Session::clone(&context.session.current().unwrap());
    install(&context, Some(someone_else(&rig)));
    rig.host.settle();
    assert_eq!((rig.commands(), queue_length(&rig)), (vec!["stop".to_owned()], 0));
    // Le dernier rapport d'écoute part au nom du compte qui s'en va, pas du suivant.
    let stopped = rig
        .host
        .http
        .requests()
        .into_iter()
        .rev()
        .find(|sent| sent.url.ends_with("/Sessions/Playing/Stopped"));
    let sender = format!("{:?}", stopped.expect("un arrêt rapporté").headers);
    assert!(sender.contains(crate::host::testing::TEST_TOKEN) && !sender.contains("second-compte"));

    // De retour sur le premier compte : son titre l'attend, en pause, à sa place, sans rien charger.
    install(&context, Some(first));
    rig.host.settle();
    let state = rig.state();
    assert_eq!(
        (
            state["snapshot"]["phase"].clone(),
            state["restoredAtMs"].clone(),
            queue_length(&rig)
        ),
        (json!("paused"), json!(30_000), 2)
    );
    assert!(rig.commands().is_empty());
}

#[test]
fn logging_out_stops_the_music_and_a_renewed_token_does_not() {
    let rig = listening(Some("app"));
    let context = rig.host.context();
    let mut renewed = Session::clone(&context.session.current().unwrap());
    renewed.jellyfin.token = Some("jeton-factice-renouvele".to_owned());
    install(&context, Some(renewed));
    rig.host.settle();
    assert!(rig.commands().is_empty(), "le même compte : rien ne change");
    install(&context, None);
    rig.host.settle();
    assert_eq!((rig.commands(), queue_length(&rig)), (vec!["stop".to_owned()], 0));
}

#[test]
fn a_code_passed_stops_the_music_even_for_the_same_account() {
    let rig = listening(Some("app"));
    assert_eq!(moment(&rig, "codePassed")["snapshot"]["current"], Value::Null);
    assert_eq!((rig.commands(), queue_length(&rig)), (vec!["stop".to_owned()], 0));
}

#[test]
fn an_app_closed_for_good_starts_again_from_nothing() {
    let rig = listening(Some("app"));
    let context = rig.host.context();
    let first = Session::clone(&context.session.current().unwrap());
    install(&context, Some(someone_else(&rig)));
    rig.engine(json!({ "type": "appClosed" }));
    install(&context, Some(first));
    rig.host.settle();
    assert_eq!(rig.state()["snapshot"]["current"], Value::Null);
}

#[test]
fn what_the_lock_screen_shows_comes_ready_only_when_the_music_is_the_apps() {
    let titled = json!({ "key": format!("jf:{}", id(0)), "jellyfinId": id(0), "title": "Ressac", "availability": "library",
        "artists": [{ "name": "Air" }, { "name": "Nacre" }], "album": { "title": "Nuit" }, "artworkUrl": "/Items/a/Images/Primary" });
    let source = |scope: &str| {
        let rig = Rig::new(1);
        rig.engine(json!({ "type": "attach", "absoluteSources": true, "scope": scope }));
        rig.act(json!({ "do": "playList", "tracks": [titled.clone()], "index": 0, "contextId": null }));
        let events = rig.events.borrow();
        events
            .iter()
            .find(|event| event["command"]["command"] == "play")
            .unwrap()["command"]["source"]
            .clone()
    };
    assert!(
        source("mode").get("meta").is_none(),
        "le bureau reçoit ce qu'il recevait"
    );
    let meta = source("app")["meta"].clone();
    assert_eq!(
        (meta["title"].clone(), meta["artist"].clone(), meta["album"].clone()),
        (json!("Ressac"), json!("Air, Nacre"), json!("Nuit"))
    );
    assert!(
        meta["artworkUrl"]
            .as_str()
            .unwrap()
            .starts_with("https://jellyfin.test/Items/a/")
    );
}

/// Le canal du serveur, app derrière : la progression part avec sa réponse au `ping`, une fois par minute.
#[test]
fn behind_the_app_reports_once_a_minute() {
    let rig = listening(Some("app"));
    let key = format!("jf:{}", id(0));
    let progressed = || {
        rig.reports()
            .iter()
            .filter(|report| *report == "Playing/Progress")
            .count()
    };
    let play_for = |seconds: u64| {
        for _ in 0..seconds / 5 {
            rig.host.advance(5_000);
            rig.engine_state("playing", &key, 30_000);
        }
    };
    play_for(60);
    assert_eq!(progressed(), 4, "devant : toutes les quinze secondes");
    rig.host
        .ask(json!({ "domain": "session", "type": "appActive", "active": false }));
    play_for(120);
    assert_eq!(progressed(), 6, "derrière : une par minute");
    rig.host
        .ask(json!({ "domain": "session", "type": "appActive", "active": true }));
    play_for(15);
    assert_eq!(progressed(), 7, "de retour devant, la cadence d'avant");
}

/// La vue d'un écran : courte, prête à dessiner, quelle que soit la longueur de la file.
#[test]
fn the_views_say_what_is_drawn_and_never_the_whole_queue() {
    let rig = Rig::new(3);
    rig.engine(json!({ "type": "attach", "absoluteSources": true, "scope": "app" }));
    let mut tracks: Vec<Value> = (0..1_000).map(|n| track(n % 3)).collect();
    tracks[1]["artworkUrl"] = json!("/Items/b/Images/Primary");
    rig.act(json!({ "do": "playList", "tracks": tracks, "index": 0, "contextId": "playlist:p" }));
    let ask = |kind: &str| rig.host.ask(json!({ "domain": "octave", "type": kind }))["data"].clone();
    let view = ask("listeningView");
    assert_eq!(
        (view["hasNext"].clone(), view["contextId"].clone()),
        (json!(true), json!("playlist:p"))
    );
    assert_eq!(view["from"]["path"], "/octave/playlist/p");
    let next = view["nextArtwork"].as_str().expect("la pochette d'à côté, à préparer");
    assert!(
        next.starts_with("https://jellyfin.test/Items/b/Images/Primary?"),
        "{next}"
    );
    assert!(view.to_string().len() < 2_000, "{} octets", view.to_string().len());

    let rows = ask("queueRows");
    assert_eq!(
        (
            rows["context"].as_array().unwrap().len(),
            rows["user"].as_array().unwrap().len()
        ),
        (999, 0)
    );
    assert_eq!(
        (rows["context"][0]["title"].clone(), rows["contextTitleKey"].clone()),
        (json!("Titre 1"), json!("queue.fromPlaylist"))
    );
    assert!(
        rows.to_string().len() < 260_000,
        "{} octets pour mille titres",
        rows.to_string().len()
    );
}

/// « Qui regarde ? », le moteur ayant sa réponse.
fn family(rig: &Rig, mut intent: Value) -> Value {
    intent["domain"] = json!("family");
    let told = rig.host.ask(intent)["data"].clone();
    rig.host.settle();
    told
}

const PICKER: &str = "/api/family/picker/";

/// Deux titres qui jouent, avec un serveur, sur un compte qui a (ou non) son code.
fn listening_with_a_server(has_pin: bool) -> Rig {
    let rig = playing(Rig::on(TestHost::with_server_session(), 3), Some("app"));
    let own = json!({ "userId": TEST_USER_ID, "name": "Knaoxtest", "kind": "owner", "personal": true, "hasPin": has_pin,
        "color": "violet", "lockedUntil": null, "imageTag": null });
    let listing = json!({ "account": { "userId": TEST_USER_ID }, "currentProfileId": TEST_USER_ID, "pickerRequired": true,
        "atLaunch": true, "launchPolicy": { "mode": "choice", "defaultOn": true }, "profiles": [own] });
    let http = &rig.host.http;
    http.json(HttpMethod::Get, &format!("{PICKER}profiles"), 200, &listing.to_string());
    assert_eq!(queue_length(&rig), 2, "la musique joue");
    rig
}

#[test]
fn coming_back_to_ones_account_without_a_code_leaves_the_music_alone() {
    let rig = listening_with_a_server(false);
    let opened = json!({ "personal": true, "profile": { "userId": TEST_USER_ID, "hasPin": false } });
    let sessions = format!("{PICKER}sessions");
    rig.host
        .http
        .json(HttpMethod::Post, &sessions, 200, &opened.to_string());
    let picked = family(&rig, json!({ "type": "whoPick", "id": TEST_USER_ID }));
    assert_eq!((&picked["kind"], queue_length(&rig)), (&json!("opened"), 2));
}

#[test]
fn a_code_passed_to_come_back_to_the_same_account_stops_the_music() {
    let rig = listening_with_a_server(true);
    let opened = json!({ "personal": true, "profile": { "userId": TEST_USER_ID, "hasPin": true } });
    let wrong = json!({ "code": "family.pin_invalid", "message": "", "attemptsLeft": 4 });
    let sessions = format!("{PICKER}sessions");
    rig.host.http.json(HttpMethod::Post, &sessions, 403, &wrong.to_string());
    let refused = family(&rig, json!({ "type": "whoPick", "id": TEST_USER_ID, "pin": "0000" }));
    assert_eq!(
        (&refused["kind"], queue_length(&rig)),
        (&json!("pin"), 2),
        "un code faux n'arrête rien"
    );
    rig.host
        .http
        .json(HttpMethod::Post, &sessions, 200, &opened.to_string());
    let passed = family(&rig, json!({ "type": "whoPick", "id": TEST_USER_ID, "pin": "4821" }));
    assert_eq!((&passed["kind"], queue_length(&rig)), (&json!("opened"), 0));
}
