//! Octave dit au SYSTÈME ce qui joue (M-9, vague 4M) — titre, artiste, album, pochette, position —
//! et reçoit en retour les touches média du clavier, le Centre de contrôle (macOS), le widget de
//! Plasma (MPRIS), la carte de Windows (SMTC) : lecture / pause, titre suivant, précédent, avance et
//! recul de 10 s, position demandée. Le moyeu (contrat : `tentacle_gpui_kit::playback::system_media`) choisit entre
//! la vidéo et la musique : celle qui joue, sinon la dernière qui a joué. Les touches de volume
//! restent au système.

use std::cell::Cell;

use gpui::{App, Context};
use tentacle_gpui_kit::playback::system_media::{
    self as media_session, Command, Controls, Kind, NowPlaying, Playback, Status,
};

use super::actions;
use super::runtime::{self, OctavePlayer};

thread_local! {
    /// La musique tient la session du système (le lecteur d'Octave est unique, sur le fil de l'interface).
    static CLAIMED: Cell<bool> = const { Cell::new(false) };
}

/// Suit le lecteur d'Octave pour toute sa vie (une seule entité, globale).
pub(super) fn follow(cx: &mut Context<OctavePlayer>) {
    cx.observe_self(sync).detach();
}

/// La session « À l'écoute » du système est-elle à nous ?
pub(super) fn claimed() -> bool {
    CLAIMED.get()
}

/// Ce que l'instantané dit, posé au moyeu (qui ne retransmet que ce qui change).
fn sync(player: &mut OctavePlayer, cx: &mut Context<OctavePlayer>) {
    let Some(track) = player.snapshot.current.clone() else {
        if CLAIMED.replace(false) {
            crate::audio::bench_trace(|| "à l'écoute : session rendue".to_owned());
            media_session::release(Kind::Music, cx);
        }
        return;
    };
    // Inscrite une fois la session du système prête (sinon : au prochain changement du lecteur).
    if !CLAIMED.get() && media_session::ensure(cx) {
        CLAIMED.set(true);
        crate::audio::bench_trace(|| "à l'écoute : session réclamée".to_owned());
        media_session::claim(Kind::Music, Box::new(on_command), cx);
    }
    let now = NowPlaying {
        title: track.title.clone(),
        artist: track.artist_line(),
        album: track
            .album
            .as_ref()
            .map(|album| album.title.clone())
            .unwrap_or_default(),
        artwork_url: track.artwork_url.clone(),
    };
    let duration = player.duration_ms().filter(|d| *d > 0.0);
    let status = match player.snapshot.phase.as_str() {
        "playing" | "starting" | "stalled" if player.snapshot.wants_play => Status::Playing,
        "idle" | "ended" | "error" => Status::Stopped,
        _ => Status::Paused,
    };
    let queue = &player.queue;
    let controls = Controls {
        next: !queue.user_queue.is_empty() || !queue.context_queue.is_empty() || queue.repeat != "off",
        previous: true,
        seek: duration.is_some(),
    };
    let playback = Playback {
        status,
        position_ms: player.position_ms(),
        duration_ms: duration,
        rate: 1.0,
    };
    media_session::set_now_playing(Kind::Music, now, cx);
    media_session::set_controls(Kind::Music, controls, cx);
    media_session::set_playback(Kind::Music, playback, cx);
}

/// Une commande du système, en geste d'Octave (le même que le bouton de la barre).
fn on_command(command: Command, cx: &mut App) {
    let Some(player) = runtime::existing(cx) else { return };
    let (wants_play, position, duration) = {
        let player = player.read(cx);
        (player.snapshot.wants_play, player.position_ms(), player.duration_ms())
    };
    match command {
        Command::Toggle => actions::simple("toggle", cx),
        Command::Play if !wants_play => actions::simple("toggle", cx),
        Command::Pause if wants_play => actions::simple("toggle", cx),
        Command::Play | Command::Pause => {}
        Command::Stop => actions::simple("stop", cx),
        Command::Next => actions::simple("next", cx),
        Command::Previous => actions::simple("previous", cx),
        Command::Seek(ms) => actions::seek(clamped(ms, duration), cx),
        Command::SeekBy(delta) => actions::seek(clamped(position + delta, duration), cx),
    }
}

fn clamped(ms: f64, duration: Option<f64>) -> f64 {
    match duration {
        Some(duration) if duration > 0.0 => ms.clamp(0.0, duration),
        _ => ms.max(0.0),
    }
}
