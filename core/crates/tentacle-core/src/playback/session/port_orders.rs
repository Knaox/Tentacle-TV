//! LES ORDRES à un lecteur tenu en natif, et ce qui revient à la séance (`port`).

use std::rc::Rc;

use super::native::PlayerNativeOrder;
use super::native_tracks::subtitle_move;
use super::order::{PlayerEngine, PlayerLoad, PlayerOrder};
use super::port::track_id;
use super::report::{PlayerNotice, PlayerReport};
use super::seat::Seat;
use super::view::PlayerSessionNews;
use crate::door::Event;
use crate::playback::PlaybackEvent;

impl Seat {
    /// Un ordre de la séance, pour le lecteur tenu en natif.
    pub(super) fn order_natively(&self, order: PlayerOrder) {
        use PlayerNativeOrder as N;
        let on_tv = self.with(|session| session.native_player()) == Some(Some(PlayerEngine::Cast));
        match order {
            PlayerOrder::Load { load } => {
                self.with(|session| session.port.opens(&load));
                // L'écran doit savoir quel lecteur monter, et de quoi l'habiller.
                self.say(PlayerSessionNews::Order {
                    order: PlayerOrder::Load { load },
                });
                self.give_the_stream();
                self.after_a_change();
            }
            PlayerOrder::Play => self.pause_the_player(false),
            PlayerOrder::Pause => self.pause_the_player(true),
            PlayerOrder::Seek { seconds } => {
                self.with(|session| session.port.facts.seeking = true);
                self.send(N::Seek { seconds });
                self.retell(None);
            }
            PlayerOrder::Audio { pick } => {
                let Some(id) = track_id(pick.id.as_ref()) else { return };
                self.with(|session| session.port.tracks.audio_on = pick.id);
                self.send(N::Audio { id });
                self.retell_tracks();
            }
            PlayerOrder::Subtitle { subtitle } => {
                let order = self.with(|session| {
                    let files = session
                        .load
                        .as_ref()
                        .map(|load| load.files.as_slice())
                        .unwrap_or_default();
                    let order = subtitle_move(&subtitle, &session.port.listed, files);
                    session.port.tracks.subtitle_on = subtitle;
                    order
                });
                if let Some(order) = order.flatten() {
                    self.send(order);
                }
                self.retell_tracks();
            }
            PlayerOrder::Rate { rate } => {
                self.with(|session| session.port.rate = rate);
                self.send(N::Rate { rate });
            }
            // Des réglages de mpv : une télé se règle seule.
            PlayerOrder::Tune { .. } if on_tv => {}
            PlayerOrder::Tune {
                seek_backoff_seconds,
                reserve_seconds,
            } => self.send(N::Tune {
                reserve_seconds,
                seek_backoff_seconds,
            }),
            // Une télé dit elle-même un flux perdu : rien de plus à lui demander.
            PlayerOrder::CheckStream if on_tv => self.retell(Some(PlayerNotice::StreamChecked {
                ended: None,
                until_seconds: None,
            })),
            PlayerOrder::CheckStream => self.send(N::CheckStream),
        }
    }

    /// Le lecteur se présente : le flux en cours est pour lui.
    pub(super) fn attach(&self, engine: PlayerEngine) {
        self.with(|session| {
            session.port.here = Some(engine);
            session.port.awake.forget();
        });
        self.give_the_stream();
        self.after_a_change();
    }

    pub(super) fn detach(&self, engine: PlayerEngine) {
        self.with(|session| {
            if session.port.here == Some(engine) {
                session.port.here = None;
            }
        });
    }

    /// Remet le flux au lecteur, s'il est là, puis les ordres qui l'attendaient.
    fn give_the_stream(&self) {
        let given = self.with(|session| {
            let engine = session.native_player()?;
            if session.port.here != Some(engine) {
                return None;
            }
            let load: Rc<PlayerLoad> = session.load.clone()?;
            let again = session.port.given == load.load;
            let stream = session.native_stream(&load, again);
            session.port.given = load.load;
            Some((stream, std::mem::take(&mut session.port.waiting)))
        });
        if let Some((stream, waiting)) = given.flatten() {
            self.tell_the_player(PlayerNativeOrder::Open {
                stream: Box::new(stream),
            });
            for order in waiting {
                self.tell_the_player(order);
            }
        }
    }

    /// Un ordre pour l'ouverture en cours : tout de suite si le lecteur l'a reçue, sinon à sa suite.
    fn send(&self, order: PlayerNativeOrder) {
        let ready = self.with(|session| {
            let taken = session.port.here.is_some()
                && session.port.here == session.native_player()
                && session.load.as_ref().map(|load| load.load) == Some(session.port.given);
            if taken {
                return Some(order);
            }
            // La pause et la vitesse partent avec le flux (`native_stream`).
            if !matches!(order, PlayerNativeOrder::Paused { .. } | PlayerNativeOrder::Rate { .. }) {
                session.port.waiting.push(order);
            }
            None
        });
        if let Some(order) = ready.flatten() {
            self.tell_the_player(order);
        }
    }

    pub(super) fn tell_the_player(&self, order: PlayerNativeOrder) {
        let event = PlaybackEvent::Player {
            session: self.id,
            order,
        };
        self.context.events.emit(&Event::Playback(event));
    }

    /// Lire, s'arrêter.
    pub(super) fn pause_the_player(&self, paused: bool) {
        let moved = self.with(|session| {
            session.port.facts.paused = paused;
            std::mem::replace(&mut session.port.paused, paused) != paused
        });
        self.send(PlayerNativeOrder::Paused { paused });
        if moved == Some(true) {
            self.retell(Some(PlayerNotice::PauseChanged));
        }
    }

    /// Un ordre a changé l'état du lecteur : la séance l'apprend au tour suivant, comme s'il l'avait dit. Tout de suite, un
    /// ordre né d'un rapport en ferait naître un autre au milieu du premier.
    fn retell(&self, notice: Option<PlayerNotice>) {
        let seat = self.clone();
        self.spawn(async move { seat.told_by_the_port(false, notice.into_iter().collect()) });
    }

    fn retell_tracks(&self) {
        let seat = self.clone();
        self.spawn(async move { seat.told_by_the_port(true, Vec::new()) });
    }

    /// L'état du lecteur natif devient un rapport de la séance.
    pub(super) fn told_by_the_port(&self, tracks: bool, notices: Vec<PlayerNotice>) {
        let report = self.with(|session| {
            session.native_player()?;
            Some(PlayerReport {
                load: session.load.as_ref()?.load,
                facts: Some(session.port.facts.clone()),
                tracks: tracks.then(|| session.port.tracks.clone()),
                notices,
            })
        });
        if let Some(report) = report.flatten() {
            self.hear(report);
        }
        self.after_a_change();
    }

    /// Ce qui suit l'état du lecteur : l'écran du téléphone, et ce qu'on y montre.
    fn after_a_change(&self) {
        self.follow_awake();
        self.tell_motion();
    }

    fn tell_motion(&self) {
        let fresh = self.with(|session| {
            let motion = session.motion().filter(|_| !session.port.hidden)?;
            (session.port.said.replace(motion) != Some(motion)).then_some(motion)
        });
        if let Some(motion) = fresh.flatten() {
            let event = PlaybackEvent::Motion {
                session: self.id,
                motion,
            };
            self.context.events.emit(&Event::Playback(event));
        }
    }

    /// L'app revient à l'écran, ou s'en va : ce qu'elle a manqué se redit.
    pub(super) fn shown(&self, shown: bool) {
        self.with(|session| {
            session.port.hidden = !shown;
            session.port.said = None;
        });
        self.tell_motion();
    }

    /// La séance se ferme : le film se tait sur sa dernière image, l'écran du téléphone retrouve son délai.
    pub(super) fn hush(&self) {
        let here = self.closing(|session| {
            session.port.awake.stop();
            session.port.here.is_some() && session.port.here == session.native_player()
        });
        if here == Some(true) {
            self.tell_the_player(PlayerNativeOrder::Paused { paused: true });
            self.tell_the_player(PlayerNativeOrder::Awake { on: false });
        }
    }
}
