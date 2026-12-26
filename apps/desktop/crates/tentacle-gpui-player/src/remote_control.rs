//! LA TÉLÉCOMMANDE du tableau de bord d'administration (« Sessions en direct » de Tentacle, ou celui
//! de Jellyfin) : le moteur traduit ce qui arrive (`session/remote.rs` du cœur) en un geste, appliqué
//! au lecteur qui joue comme une touche média du système (`media_session` : le moyeu choisit la vidéo
//! ou la musique d'Octave) — pause, reprise, bascule, arrêt (= sortir), saut, épisode voisin. Les
//! pistes (audio, sous-titres) ne concernent que la vidéo (`WatchSession`). Rien ne se décide ici.
//!
//! Avant le 06/12 le bureau n'écoutait rien de cela : un « Pause » ou un « Arrêter » du tableau de bord
//! ne l'atteignait jamais (« les commandes ne fonctionnent pas », retours du 06/12).

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_client::{Event, PlayerGesture, SessionEvent, SessionRemoteGesture};
use tentacle_gpui_kit::{engine, session};

use crate::media_session::{self, Command};

struct Remote {
    _session: Subscription,
    events: Option<Subscription>,
}

/// Tient l'écoute en vie le temps de l'app.
struct RemoteHandle {
    _alive: Entity<Remote>,
}

impl Global for RemoteHandle {}

/// À l'`init` du lecteur : l'écoute se pose dès que le moteur est là (la séance relue).
pub(crate) fn install(cx: &mut App) {
    let remote = cx.new(|cx| {
        let mut remote = Remote {
            _session: session::observe(cx, Remote::attach),
            events: None,
        };
        remote.attach(cx);
        remote
    });
    cx.set_global(RemoteHandle { _alive: remote });
}

impl Remote {
    fn attach(&mut self, cx: &mut Context<Self>) {
        if self.events.is_some() || !engine::is_installed(cx) {
            return;
        }
        self.events = Some(engine::on_event(cx, |_, event, cx| {
            if let Event::Session(SessionEvent::Remote { gesture }) = event {
                apply(gesture.clone(), cx);
            }
        }));
    }
}

/// PUR : la touche média qui porte un geste ; `None` : un geste de piste, pour la vidéo seule.
pub fn media_command(gesture: &SessionRemoteGesture) -> Option<Command> {
    Some(match *gesture {
        SessionRemoteGesture::Stop => Command::Stop,
        SessionRemoteGesture::Pause => Command::Pause,
        SessionRemoteGesture::Play => Command::Play,
        SessionRemoteGesture::TogglePause => Command::Toggle,
        SessionRemoteGesture::Next => Command::Next,
        SessionRemoteGesture::Previous => Command::Previous,
        SessionRemoteGesture::SeekTo { seconds } => Command::Seek(seconds * 1000.0),
        SessionRemoteGesture::SeekBy { seconds } => Command::SeekBy(seconds * 1000.0),
        SessionRemoteGesture::AudioTrack { .. } | SessionRemoteGesture::SubtitleTrack { .. } => return None,
    })
}

fn apply(gesture: SessionRemoteGesture, cx: &mut App) {
    if let Some(command) = media_command(&gesture) {
        media_session::dispatch(command, cx);
        return;
    }
    let Some(session) = crate::stage(cx).read(cx).session().cloned() else {
        return;
    };
    match gesture {
        SessionRemoteGesture::AudioTrack { index } => {
            session
                .read(cx)
                .gesture(PlayerGesture::Audio { index: index as f64 }, cx);
        }
        SessionRemoteGesture::SubtitleTrack { index } => {
            let index = index.map(|index| index as f64);
            session.read(cx).gesture(PlayerGesture::Subtitle { index }, cx);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_geste_de_lecture_est_une_touche_media() {
        let command = |gesture| media_command(&gesture);
        assert_eq!(command(SessionRemoteGesture::Pause), Some(Command::Pause));
        assert_eq!(command(SessionRemoteGesture::Play), Some(Command::Play));
        assert_eq!(command(SessionRemoteGesture::TogglePause), Some(Command::Toggle));
        assert_eq!(command(SessionRemoteGesture::Stop), Some(Command::Stop));
        assert_eq!(
            command(SessionRemoteGesture::SeekTo { seconds: 90.5 }),
            Some(Command::Seek(90_500.0))
        );
        assert_eq!(
            command(SessionRemoteGesture::SeekBy { seconds: -10.0 }),
            Some(Command::SeekBy(-10_000.0))
        );
        // Les pistes ne passent pas par le moyeu : la vidéo seule les a.
        assert_eq!(command(SessionRemoteGesture::AudioTrack { index: 2 }), None);
        assert_eq!(command(SessionRemoteGesture::SubtitleTrack { index: None }), None);
    }
}
