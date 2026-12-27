//! La lecture dit au SYSTÈME ce qui joue (`useDesktopMediaControls` + `useSmtc` de la référence) :
//! titre, ligne de l'épisode, affiche, lecture ou pause, position (celle de mpv, comme la coquille
//! CEF) ; « suivant » et « précédent » seulement là où un épisode voisin existe. En retour, les
//! touches média : lecture, pause, bascule, arrêt (= sortir), épisode suivant ou précédent ; une
//! touche prouve une présence (« Vous regardez encore ? »). Le saut du système (touches d'avance et
//! de recul, barre du Centre de contrôle ou du widget de Plasma) passe par `skip_by`, comme ±10 s
//! (M-9, vague 4M).

use gpui::{Context, Window};

use super::PlayerStage;
use crate::media_session::{self, Command, Controls, Kind, NowPlaying, Playback, Status};

impl PlayerStage {
    /// Une lecture s'ouvre : la vidéo réclame la session du système.
    pub(super) fn claim_system_media(&self, window: &Window, cx: &mut Context<Self>) {
        media_session::install(window, cx);
        let stage = cx.entity().downgrade();
        media_session::claim(
            Kind::Video,
            move |command, cx| {
                let _ = stage.update(cx, |stage, cx| stage.on_system_command(command, cx));
            },
            cx,
        );
        self.sync_system_media(cx);
    }

    /// La lecture se ferme : la session revient à Octave, ou au système.
    pub(super) fn release_system_media(&self, cx: &mut Context<Self>) {
        media_session::release(Kind::Video, cx);
    }

    fn on_system_command(&mut self, command: Command, cx: &mut Context<Self>) {
        self.still_activity(cx);
        let Some(playing) = &self.playing else { return };
        let (paused, position) = {
            let state = playing.player.read(cx).state();
            let position = playing.session.read(cx).film_position(state);
            (state.paused, position.unwrap_or(0.0))
        };
        // Lecture et pause par la bascule : elle passe par la salle Watch Together.
        match command {
            Command::Toggle => self.toggle_pause(cx),
            Command::Play if paused => self.toggle_pause(cx),
            Command::Pause if !paused => self.toggle_pause(cx),
            Command::Play | Command::Pause => {}
            Command::Stop => self.leave(cx),
            Command::Next => self.go_episode(true, cx),
            Command::Previous => self.go_episode(false, cx),
            Command::Seek(ms) => self.skip_by(ms / 1000.0 - position, cx),
            Command::SeekBy(ms) => self.skip_by(ms / 1000.0, cx),
        }
    }

    /// Après chaque changement du lecteur ou de la séance (le moyeu ne retransmet que ce qui change).
    pub(super) fn sync_system_media(&self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let state = playing.player.read(cx).state();
        let playback = Playback {
            status: if state.paused { Status::Paused } else { Status::Playing },
            position_ms: playing.session.read(cx).film_position(state).unwrap_or(0.0) * 1000.0,
            duration_ms: state.duration_seconds.filter(|d| *d > 0.0).map(|d| d * 1000.0),
            rate: if state.rate > 0.0 { state.rate } else { 1.0 },
        };
        let shown = match &playing.session.read(cx).watch {
            Some(Ok(watch)) => Some((
                NowPlaying {
                    title: watch.title.clone(),
                    artist: watch.episode_line.clone().unwrap_or_default(),
                    album: String::new(),
                    artwork_url: watch.poster_url.clone(),
                },
                Controls {
                    next: watch.next_episode.is_some(),
                    previous: watch.previous_episode.is_some(),
                    seek: true,
                },
            )),
            _ => None,
        };
        if let Some((now, controls)) = shown {
            media_session::set_now_playing(Kind::Video, now, cx);
            media_session::set_controls(Kind::Video, controls, cx);
        }
        media_session::set_playback(Kind::Video, playback, cx);
    }
}
