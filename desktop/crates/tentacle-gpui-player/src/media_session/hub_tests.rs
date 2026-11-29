//! Le moyeu, sans système : ce qu'il transmet, et à qui.

use std::cell::RefCell;
use std::rc::Rc;

use super::{Backend, Hub};
use crate::media_session::{Controls, Kind, NowPlaying, Playback, Status};

#[derive(Default)]
struct Seen {
    active: bool,
    shown: Vec<String>,
    playbacks: Vec<Playback>,
}

struct Recorder(Rc<RefCell<Seen>>);

impl Backend for Recorder {
    fn activate(&mut self) {
        self.0.borrow_mut().active = true;
    }
    fn deactivate(&mut self) {
        self.0.borrow_mut().active = false;
    }
    fn set_now_playing(&mut self, _: Kind, now: &NowPlaying) {
        self.0.borrow_mut().shown.push(now.title.clone());
    }
    fn set_playback(&mut self, playback: &Playback) {
        self.0.borrow_mut().playbacks.push(*playback);
    }
    fn set_controls(&mut self, _: &Controls) {}
}

fn hub() -> (Hub, Rc<RefCell<Seen>>) {
    let seen = Rc::new(RefCell::new(Seen::default()));
    (Hub::new(Box::new(Recorder(seen.clone()))), seen)
}

fn titled(title: &str) -> NowPlaying {
    NowPlaying {
        title: title.to_owned(),
        ..NowPlaying::default()
    }
}

fn playing(position_ms: f64) -> Playback {
    Playback {
        status: Status::Playing,
        position_ms,
        duration_ms: Some(60_000.0),
        rate: 1.0,
    }
}

#[test]
fn nothing_shows_without_a_title_then_the_playing_source_wins() {
    let (mut hub, seen) = hub();
    hub.claim(Kind::Music);
    assert_eq!(hub.shown(), None, "réclamée sans titre : rien à montrer");
    hub.set_now_playing(Kind::Music, titled("Titre"));
    hub.set_playback(Kind::Music, playing(0.0), 0.0);
    assert_eq!(hub.shown(), Some(Kind::Music));
    hub.claim(Kind::Video);
    hub.set_now_playing(Kind::Video, titled("Film"));
    assert_eq!(hub.shown(), Some(Kind::Music), "la musique joue, la vidéo pas encore");
    hub.set_playback(Kind::Video, playing(0.0), 10.0);
    assert_eq!(hub.shown(), Some(Kind::Video), "la plus récente à jouer passe devant");
    hub.release(Kind::Video);
    assert_eq!(hub.shown(), Some(Kind::Music));
    hub.release(Kind::Music);
    assert_eq!(hub.shown(), None);
    assert!(!seen.borrow().active, "plus de source : le système reprend ses touches");
}

#[test]
fn position_is_resent_only_when_it_drifts_from_the_extrapolation() {
    let (mut hub, seen) = hub();
    hub.claim(Kind::Video);
    hub.set_now_playing(Kind::Video, titled("Film"));
    hub.set_playback(Kind::Video, playing(0.0), 0.0);
    let before = seen.borrow().playbacks.len();
    // Une seconde plus tard, la lecture a avancé d'une seconde : le système le sait déjà.
    hub.set_playback(Kind::Video, playing(1000.0), 1000.0);
    assert_eq!(seen.borrow().playbacks.len(), before);
    // Un saut de dix secondes : reposé.
    hub.set_playback(Kind::Video, playing(12_000.0), 2000.0);
    assert_eq!(seen.borrow().playbacks.len(), before + 1);
    // La pause change la forme : reposée.
    let paused = Playback {
        status: Status::Paused,
        ..playing(12_100.0)
    };
    hub.set_playback(Kind::Video, paused, 2100.0);
    assert_eq!(seen.borrow().playbacks.last().map(|p| p.status), Some(Status::Paused));
}
