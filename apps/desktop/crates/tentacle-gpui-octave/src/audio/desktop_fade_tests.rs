//! Les cœurs mpv nés à la demande et la transition douce du bureau, sur des mpv témoins.

use crate::audio::port::{AudioCommand, AudioNews, AudioPort};

use crate::audio::test_kit::{
    DIRECT_TRACK, SERVER_TRACK, advanced, direct_source, end_of_file, opened_with, play, property, rig, server_source,
};
use tentacle_gpui_player::video::mpv::Node;

/// Demande de `lecteur` et de `coquille` (14/11) : rien de mpv ne naît avant la première écoute, et tout
/// est rendu quand la musique s'arrête pour de bon.
#[test]
fn no_mpv_core_is_born_before_the_first_listen_and_all_are_released_at_the_end() {
    let rig = rig();
    assert_eq!(rig.audio.alive(), 0);
    assert_eq!(rig.audio.initial(), (1.0, false));
    rig.audio.command(AudioCommand::SetVolume { volume: 0.4 });
    rig.audio.command(AudioCommand::Pause);
    assert_eq!(
        rig.audio.alive(),
        0,
        "un réglage ou une pause sans titre ne réveille pas mpv"
    );
    play(&rig.audio, "lib:1", server_source(SERVER_TRACK));
    assert_eq!(rig.audio.alive(), 1, "une seule platine pour un titre seul");
    // Le cœur né reprend le volume voulu.
    assert_eq!(rig.mpv(0).last("volume").as_deref(), Some("40.0"));
    rig.audio.command(AudioCommand::Stop);
    assert_eq!(rig.audio.alive(), 0, "« Arrêter » rend les cœurs");
    // La file finie d'elle-même les rend aussi.
    play(&rig.audio, "lib:1", server_source(SERVER_TRACK));
    end_of_file(&rig.audio);
    assert_eq!(rig.audio.alive(), 0);
    assert!(
        rig.news
            .borrow()
            .iter()
            .any(|item| matches!(item, AudioNews::State { status: "ended", .. }))
    );
}

/// La transition douce : le suivant arrive sur la SECONDE platine, avec SES en-têtes ; les deux sonnent
/// ensemble ; à mi-fondu il devient le courant ; à la fin, la platine partie est libérée.
#[test]
fn a_crossfade_plays_the_next_track_on_the_second_deck_and_swaps_at_mid_fade() {
    let rig = rig();
    play(&rig.audio, "lib:1", server_source(SERVER_TRACK));
    rig.audio.command(AudioCommand::SetNext {
        next: Some(("ext:sillon:2".to_owned(), direct_source(DIRECT_TRACK))),
        crossfade_ms: 4_000.0,
    });
    // Rien n'entre dans la liste du cœur courant (S-14 : jamais d'autres en-têtes que les siens).
    assert!(opened_with(&rig.mpv(0), DIRECT_TRACK).is_empty());
    property(&rig.audio, 0, "duration", Node::Double(200.0));
    property(&rig.audio, 0, "time-pos", Node::Double(100.0));
    assert_eq!(rig.audio.alive(), 1, "loin de la fin : pas de seconde platine");
    // À moins de 4 s de la fin : le fondu commence, le suivant s'ouvre SUR L'AUTRE platine, sans en-tête.
    property(&rig.audio, 0, "time-pos", Node::Double(196.5));
    assert_eq!(rig.audio.alive(), 2);
    assert_eq!(opened_with(&rig.mpv(1), DIRECT_TRACK), vec![Vec::<String>::new()]);
    assert_eq!(rig.mpv(1).last("volume").as_deref(), Some("0.0"));
    // Un quart du fondu : puissance constante (cos² + sin² = 1).
    property(&rig.audio, 1, "time-pos", Node::Double(1.0));
    let (out, into): (f64, f64) = (
        rig.mpv(0).last("volume").unwrap().parse().unwrap(),
        rig.mpv(1).last("volume").unwrap().parse().unwrap(),
    );
    assert!(
        ((out / 100.0).powi(2) + (into / 100.0).powi(2) - 1.0).abs() < 0.01,
        "{out} {into}"
    );
    assert!(
        advanced(&rig.news).is_empty(),
        "avant la moitié, le courant reste le titre qui part"
    );
    // La moitié : le titre qui arrive devient le courant.
    property(&rig.audio, 1, "time-pos", Node::Double(2.0));
    assert_eq!(
        advanced(&rig.news),
        [(Some("lib:1".to_owned()), Some("ext:sillon:2".to_owned()))]
    );
    // Le moteur Tentacle annonce alors le titre D'APRÈS : le fondu en cours va à son terme, jamais coupé.
    rig.audio.command(AudioCommand::SetNext {
        next: Some((
            "lib:3".to_owned(),
            server_source("https://tentacle.example/api/octave/stream/3"),
        )),
        crossfade_ms: 4_000.0,
    });
    assert!(
        rig.audio.fade.borrow().is_some(),
        "le fondu continue après l'annonce du titre d'après"
    );
    property(&rig.audio, 1, "time-pos", Node::Double(3.0));
    let out: f64 = rig.mpv(0).last("volume").unwrap().parse().unwrap();
    assert!(out > 0.0 && out < 100.0, "le titre parti s'éteint encore : {out}");
    // La fin : il sonne à plein, la platine partie est vidée.
    property(&rig.audio, 1, "time-pos", Node::Double(4.0));
    assert_eq!(rig.mpv(1).last("volume").as_deref(), Some("100.0"));
    assert!(rig.audio.fade.borrow().is_none());
    assert!(rig.audio.decks[0].borrow().keys.is_empty());
}

/// Un geste coupe net : un saut pendant le fondu le défait, le titre en cours reste seul, à plein volume.
#[test]
fn a_seek_during_the_fade_cuts_it() {
    let rig = rig();
    play(&rig.audio, "lib:1", server_source(SERVER_TRACK));
    rig.audio.command(AudioCommand::SetNext {
        next: Some((
            "lib:2".to_owned(),
            server_source("https://tentacle.example/api/octave/stream/2"),
        )),
        crossfade_ms: 4_000.0,
    });
    property(&rig.audio, 0, "duration", Node::Double(200.0));
    property(&rig.audio, 0, "time-pos", Node::Double(197.0));
    property(&rig.audio, 1, "time-pos", Node::Double(1.0));
    rig.audio.command(AudioCommand::Seek { position_ms: 10_000.0 });
    assert!(rig.audio.fade.borrow().is_none());
    assert_eq!(rig.mpv(0).last("volume").as_deref(), Some("100.0"));
    assert!(rig.audio.decks[1].borrow().keys.is_empty());
    assert!(advanced(&rig.news).is_empty());
}

/// En pause, le fondu ne part pas ; et le titre qui finit sans avoir pu fondre s'enchaîne quand même.
#[test]
fn a_track_that_ends_before_its_fade_could_start_still_chains() {
    let rig = rig();
    play(&rig.audio, "lib:1", server_source(SERVER_TRACK));
    rig.audio.command(AudioCommand::SetNext {
        next: Some((
            "lib:2".to_owned(),
            server_source("https://tentacle.example/api/octave/stream/2"),
        )),
        crossfade_ms: 4_000.0,
    });
    // Durée jamais dite par mpv : le fondu ne peut pas être placé.
    end_of_file(&rig.audio);
    assert_eq!(
        advanced(&rig.news),
        [(Some("lib:1".to_owned()), Some("lib:2".to_owned()))]
    );
    assert_eq!(
        opened_with(&rig.mpv(0), "https://tentacle.example/api/octave/stream/2").len(),
        1
    );
}
