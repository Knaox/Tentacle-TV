//! CE QUE DIT UN LECTEUR NATIF, dans ses mots (`native`), rangé dans les faits de la séance. Des règles payées une fois sur
//! les téléphones : avant sa première image, mpv dit 0, et ce n'est pas une position ; au bout du film il se met en pause
//! de lui-même, et cette pause-là n'est celle de personne.

use super::native::{PlayerNativeNews, PlayerRemote};
use super::native_tracks::tracks_of;
use super::order::PlayerOrder;
use super::port::STEPS;
use super::report::{PlayerFault, PlayerNotice, PlayerPhase, PlayerSample};
use super::seat::Seat;
use super::state::Session;
use crate::playback::quality::TranscodeSeekRequest;

/// Au bout du flux, mpv se met en pause juste avant de se dire fini (millisecondes).
const PAUSE_OF_THE_END_MS: u64 = 250;

pub(super) fn known(seconds: f64) -> Option<f64> {
    (seconds.is_finite() && seconds > 0.0).then_some(seconds)
}

/// L'échec, dans la liste du moteur. Le code 0 n'est pas de mpv : le lecteur lui-même n'a pas pu naître.
fn fault_of(code: Option<f64>, message: Option<String>) -> PlayerFault {
    match code {
        Some(0.0) => PlayerFault::EngineFailed,
        // Des `mpv_error` : de petits entiers.
        #[allow(clippy::cast_possible_truncation)]
        Some(code) => PlayerFault::Mpv {
            code: Some(code as i64),
            message: None,
        },
        // Android ne donne pas le code d'une fin de fichier : la dernière erreur que mpv a écrite le dit.
        None => match message.as_deref().and_then(code_written) {
            Some(code) => PlayerFault::Mpv {
                code: Some(code),
                message: None,
            },
            None => PlayerFault::Mpv { code: None, message },
        },
    }
}

/// Le `mpv_error` d'une ligne de son journal (`player/loadfile.c`).
fn code_written(line: &str) -> Option<i64> {
    let says = |words: &str| line.contains(words);
    if says("Failed to recognize file format") {
        Some(-17)
    } else if says("No video or audio streams selected") {
        Some(-16)
    } else if says("Failed to open") || says("Opening failed") {
        Some(-13)
    } else {
        None
    }
}

impl Session {
    /// Le lecteur est là, au temps du lecteur : la mesure porte son heure.
    pub(super) fn placed(&mut self, seconds: f64, now: f64) {
        self.port.facts.position_seconds = Some(seconds);
        self.port.facts.sample = Some(PlayerSample {
            position_seconds: seconds,
            at_ms: now,
        });
    }

    fn list(&mut self, tracks: Vec<super::native::PlayerNativeTrack>, width: Option<f64>) {
        let files = self.load.as_ref().map(|load| load.files.as_slice()).unwrap_or_default();
        self.port.tracks = tracks_of(&tracks, files, width);
        self.port.listed = tracks;
    }

    pub(super) fn failed_natively(&mut self, fault: PlayerFault) {
        self.port.facts.phase = PlayerPhase::Failed;
        self.port.facts.fault = Some(fault);
    }
}

impl Seat {
    /// Une nouvelle du lecteur natif.
    pub(super) fn player_news(&self, news: PlayerNativeNews) {
        use PlayerNativeNews as N;
        match news {
            N::Attach { engine } => self.attach(engine),
            N::Detach { engine } => self.detach(engine),
            N::Shown { shown } => self.shown(shown),
            N::Remote { command } => self.remote(command),
            N::Paused { paused } => self.paused_by_itself(paused),
            N::Sound { fact } => self.sound_heard(fact),
            N::Loaded { load, .. }
            | N::Tracks { load, .. }
            | N::Progress { load, .. }
            | N::Restart { load, .. }
            | N::Buffering { load, .. }
            | N::Ended { load }
            | N::Failed { load, .. }
            | N::Checked { load, .. }
            | N::Tv { load, .. } => {
                let current = self.with(|session| {
                    session.native_player()?;
                    Some(session.load.as_ref()?.load)
                });
                if current.flatten() == Some(load) {
                    self.heard_natively(news);
                }
            }
        }
    }

    /// Un fait de l'ouverture en cours.
    fn heard_natively(&self, news: PlayerNativeNews) {
        use PlayerNativeNews as N;
        let (now, clock) = (self.now(), self.clock());
        let told = self.with(|session| {
            let port = &mut session.port;
            Some(match news {
                N::Loaded {
                    duration,
                    width,
                    tracks,
                    ..
                } => {
                    port.facts.phase = PlayerPhase::Ready;
                    port.facts.started = false;
                    port.facts.duration_seconds = known(duration);
                    session.list(tracks, known(width));
                    (true, None)
                }
                N::Tracks { tracks, .. } => {
                    let width = port.tracks.width;
                    session.list(tracks, width);
                    (true, None)
                }
                N::Progress {
                    position,
                    duration,
                    cache_seconds,
                    input_bps,
                    ..
                } => {
                    port.facts.input_bps = input_bps;
                    port.facts.duration_seconds = known(duration);
                    if port.facts.started {
                        port.buffered = Some(position + cache_seconds.max(0.0));
                        session.placed(position, now);
                    }
                    (false, None)
                }
                N::Restart { position, .. } => {
                    let first = !std::mem::replace(&mut port.facts.started, true);
                    port.facts.phase = PlayerPhase::Ready;
                    port.facts.seeking = false;
                    port.buffered = None;
                    session.placed(position, now);
                    let landed = PlayerNotice::SeekLanded { seconds: position };
                    (false, Some(if first { PlayerNotice::FirstFrame } else { landed }))
                }
                N::Buffering { buffering, .. } => {
                    port.facts.buffering = buffering;
                    (false, None)
                }
                N::Ended { .. } => {
                    port.facts.phase = PlayerPhase::Ended;
                    // Gardée, elle rouvrait EN PAUSE un film que le retour du serveur devait relancer.
                    let its_own = port.paused_at.take();
                    if its_own.is_some_and(|at| clock.saturating_sub(at) < PAUSE_OF_THE_END_MS) {
                        port.facts.paused = false;
                        port.paused = false;
                    }
                    (false, Some(PlayerNotice::Ended))
                }
                N::Failed { code, message, .. } => {
                    session.failed_natively(fault_of(code, message));
                    (false, None)
                }
                N::Checked {
                    ended, until_seconds, ..
                } => (false, Some(PlayerNotice::StreamChecked { ended, until_seconds })),
                N::Tv {
                    state,
                    idle,
                    position,
                    duration,
                    content_id,
                    ..
                } => return session.tv(state, idle, position, duration, content_id.as_deref(), now),
                // Traités avant (`player_news`).
                _ => (false, None),
            })
        });
        let Some(Some((tracks, notice))) = told else { return };
        self.told_by_the_port(tracks, notice.into_iter().collect());
        self.settle_the_tv();
    }

    /// Il s'est arrêté ou a repris sans qu'on le lui demande : le bout du film, un casque retiré, un appel. Une REPRISE
    /// prouve que quelqu'un est là ; un arrêt, non.
    pub(super) fn paused_by_itself(&self, paused: bool) {
        let clock = self.clock();
        let moved = self.with(|session| {
            // Au bout du flux, il se met en pause juste avant OU juste après l'avoir dit.
            let at_the_end = session.port.facts.phase == PlayerPhase::Ended;
            if session.native_player().is_none() || session.port.paused == paused || at_the_end {
                return false;
            }
            session.port.paused = paused;
            session.port.facts.paused = paused;
            session.port.paused_at = paused.then_some(clock);
            true
        });
        if moved == Some(true) {
            self.told_by_the_port(false, vec![PlayerNotice::PauseChanged]);
            if !paused {
                self.presence();
            }
        }
    }

    /// Un geste venu d'ailleurs que de l'écran : le même qu'un bouton, et la preuve d'une présence.
    fn remote(&self, command: PlayerRemote) {
        let jump = |request: TranscodeSeekRequest| {
            if let Some(target) = self.seek(request) {
                self.sought(target);
            }
        };
        let paused = self.with(|session| session.port.paused).unwrap_or(true);
        match command {
            PlayerRemote::Toggle if paused => self.play_asked(),
            PlayerRemote::Play => self.play_asked(),
            PlayerRemote::Toggle | PlayerRemote::Pause => return self.order(PlayerOrder::Pause),
            PlayerRemote::Back => jump(TranscodeSeekRequest::By { by: -STEPS.back }),
            PlayerRemote::Forward => jump(TranscodeSeekRequest::By { by: STEPS.forward }),
            PlayerRemote::By { seconds } => jump(TranscodeSeekRequest::By { by: seconds }),
            PlayerRemote::To { seconds } => {
                let offset = self.with(|session| session.offset()).unwrap_or(0.0);
                jump(TranscodeSeekRequest::To { to: seconds + offset });
            }
        }
        self.presence();
    }
}
