//! Les en-têtes d'une source ne partent que vers SA source. `http-header-fields`
//! est une option GLOBALE de mpv : un titre mis en file (`loadfile … append`)
//! s'ouvre avec les en-têtes posés à ce moment-là — ceux du titre en cours.
//! Un titre du serveur (jeton du compte) suivi du flux direct d'une extension
//! aurait envoyé le jeton à l'hôte de l'extension.

use crate::audio::port::{AudioCommand, AudioNews, AudioPort};

use crate::audio::test_kit::{
    DIRECT_TRACK, SERVER_TRACK, audio, direct_source, end_of_file, opened_with, play, queue, server_source,
};

#[test]
fn the_account_token_never_reaches_the_host_of_a_queued_direct_stream() {
    let (audio, mpv, news) = audio();
    play(&audio, "lib:1", server_source(SERVER_TRACK));
    queue(&audio, "ext:sillon:2", direct_source(DIRECT_TRACK));
    end_of_file(&audio);
    let opened = opened_with(&mpv, DIRECT_TRACK);
    assert!(!opened.is_empty(), "le flux direct finit par s'ouvrir");
    assert!(
        opened.iter().all(Vec::is_empty),
        "aucun en-tête du compte vers l'hôte de l'extension : {opened:?}"
    );
    // L'enchaînement est dit au moteur Tentacle, comme un enchaînement de mpv.
    assert!(news.borrow().iter().any(|item| *item
        == AudioNews::Advanced {
            from_key: Some("lib:1".to_owned()),
            to_key: Some("ext:sillon:2".to_owned()),
        }));
}

#[test]
fn a_server_track_after_a_direct_stream_opens_with_its_own_header() {
    let (audio, mpv, _) = audio();
    play(&audio, "ext:sillon:2", direct_source(DIRECT_TRACK));
    queue(&audio, "lib:1", server_source(SERVER_TRACK));
    end_of_file(&audio);
    let opened = opened_with(&mpv, SERVER_TRACK);
    assert_eq!(opened, vec![vec!["Authorization: Bearer jeton-factice".to_owned()]]);
}

#[test]
fn two_tracks_of_the_same_server_still_chain_without_a_gap() {
    let (audio, mpv, _) = audio();
    let next = "https://tentacle.example/api/octave/stream/2";
    play(&audio, "lib:1", server_source(SERVER_TRACK));
    queue(&audio, "lib:2", server_source(next));
    // Mis en file dans mpv (préchargé), avec les mêmes en-têtes : rien n'attend la fin du titre.
    assert_eq!(
        opened_with(&mpv, next),
        vec![vec!["Authorization: Bearer jeton-factice".to_owned()]]
    );
}

#[test]
fn a_held_track_cleared_by_the_engine_is_not_played() {
    let (audio, mpv, news) = audio();
    play(&audio, "lib:1", server_source(SERVER_TRACK));
    queue(&audio, "ext:sillon:2", direct_source(DIRECT_TRACK));
    audio.command(AudioCommand::SetNext {
        next: None,
        crossfade_ms: 0.0,
    });
    end_of_file(&audio);
    assert!(opened_with(&mpv, DIRECT_TRACK).is_empty());
    assert!(
        news.borrow()
            .iter()
            .any(|item| matches!(item, AudioNews::State { status: "ended", .. }))
    );
}
