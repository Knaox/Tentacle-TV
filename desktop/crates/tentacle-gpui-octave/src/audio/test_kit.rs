//! Les témoins des essais du moteur audio du bureau : un mpv qui retient ce qu'on lui demande
//! (en-têtes, ouvertures, propriétés), un moteur monté dessus, des sources d'essai.

use std::cell::RefCell;
use std::rc::Rc;

use crate::audio::port::{AudioCommand, AudioNews, AudioPort, AudioSource};

use super::control::{CoreFactory, MpvControl};
use super::desktop_audio::DesktopAudio;
use tentacle_gpui_player::video::mpv::{EndReason, MpvEvent, Node};

/// Un mpv témoin : la liste `http-header-fields` qu'il tient, ce qu'il ouvre avec, ses volumes.
#[derive(Default)]
pub struct FakeMpv {
    pub headers: RefCell<Vec<String>>,
    /// Chaque `loadfile` : l'adresse, et les en-têtes en place quand mpv l'ouvrira.
    pub loads: RefCell<Vec<(String, Vec<String>)>>,
    /// Chaque écriture de propriété (`volume`, `pause`…).
    pub sets: RefCell<Vec<(String, String)>>,
}

impl FakeMpv {
    pub fn last(&self, name: &str) -> Option<String> {
        self.sets
            .borrow()
            .iter()
            .rev()
            .find(|(set, _)| set == name)
            .map(|(_, value)| value.clone())
    }
}

struct Shared(Rc<FakeMpv>);

impl MpvControl for Shared {
    fn command(&self, _id: u64, args: &[&str]) {
        match args {
            ["change-list", "http-header-fields", "clr", ..] => self.0.headers.borrow_mut().clear(),
            ["change-list", "http-header-fields", "append", line] => {
                self.0.headers.borrow_mut().push((*line).to_owned())
            }
            ["loadfile", url, ..] => {
                let installed = self.0.headers.borrow().clone();
                self.0.loads.borrow_mut().push(((*url).to_owned(), installed));
            }
            _ => {}
        }
    }

    fn set(&self, name: &str, value: &str) {
        self.0.sets.borrow_mut().push((name.to_owned(), value.to_owned()));
    }
}

/// Les cœurs nés, dans l'ordre : (platine, son témoin).
pub type Births = Rc<RefCell<Vec<(usize, Rc<FakeMpv>)>>>;

/// Le moteur, le témoin de la platine 0 (la courante au départ), les nouvelles, et chaque cœur né (par platine).
pub struct Rig {
    pub audio: DesktopAudio,
    pub news: Rc<RefCell<Vec<AudioNews>>>,
    /// Les cœurs nés, dans l'ordre : (platine, son témoin).
    pub born: Births,
}

impl Rig {
    /// Le témoin du DERNIER cœur né pour cette platine.
    pub fn mpv(&self, deck: usize) -> Rc<FakeMpv> {
        let born = self.born.borrow();
        born.iter()
            .rev()
            .find(|(index, _)| *index == deck)
            .map(|(_, mpv)| mpv.clone())
            .expect("cœur né")
    }
}

pub fn rig() -> Rig {
    let news = Rc::new(RefCell::new(Vec::new()));
    let told = news.clone();
    let born: Births = Rc::new(RefCell::new(Vec::new()));
    let births = born.clone();
    let factory: CoreFactory = Box::new(move |index| {
        let mpv = Rc::new(FakeMpv::default());
        births.borrow_mut().push((index, mpv.clone()));
        Some(Box::new(Shared(mpv)) as Box<dyn MpvControl>)
    });
    let audio = DesktopAudio::with_factory(Rc::new(move |item| told.borrow_mut().push(item)), factory);
    Rig { audio, news, born }
}

pub fn audio() -> (DesktopAudio, Rc<FakeMpv>, Rc<RefCell<Vec<AudioNews>>>) {
    let Rig { audio, news, born } = rig();
    // Le cœur de la platine 0 naît à la première écoute : on la provoque pour rendre son témoin.
    assert!(audio.ensure(0));
    let mpv = born.borrow()[0].1.clone();
    (audio, mpv, news)
}

pub const SERVER_TRACK: &str = "https://tentacle.example/api/octave/stream/1";
pub const DIRECT_TRACK: &str = "https://cdn.extension.example/a.m4a";

/// Un titre du serveur : l'en-tête du compte (jeton factice).
pub fn server_source(url: &str) -> AudioSource {
    AudioSource {
        url: url.to_owned(),
        headers: vec![("Authorization".to_owned(), "Bearer jeton-factice".to_owned())],
    }
}

/// Le flux direct d'une extension : aucun en-tête (`host_sources` le laisse tel quel).
pub fn direct_source(url: &str) -> AudioSource {
    AudioSource {
        url: url.to_owned(),
        headers: Vec::new(),
    }
}

pub fn play(audio: &DesktopAudio, key: &str, source: AudioSource) {
    audio.command(AudioCommand::Play {
        track_key: key.to_owned(),
        source,
        start_ms: 0.0,
    });
}

pub fn queue(audio: &DesktopAudio, key: &str, source: AudioSource) {
    audio.command(AudioCommand::SetNext {
        next: Some((key.to_owned(), source)),
        crossfade_ms: 0.0,
    });
}

pub fn end_of_file(audio: &DesktopAudio) {
    audio.on_event(
        0,
        MpvEvent::EndFile {
            reason: EndReason::Eof,
            error: 0,
        },
    );
}

/// Les en-têtes en place à chaque ouverture de `url`.
pub fn opened_with(mpv: &FakeMpv, url: &str) -> Vec<Vec<String>> {
    let loads = mpv.loads.borrow();
    loads
        .iter()
        .filter(|(opened, _)| opened == url)
        .map(|(_, headers)| headers.clone())
        .collect()
}

pub fn property(audio: &DesktopAudio, deck: usize, name: &str, value: Node) {
    audio.on_event(
        deck,
        MpvEvent::Property {
            name: name.to_owned(),
            value,
        },
    );
}

pub fn advanced(news: &Rc<RefCell<Vec<AudioNews>>>) -> Vec<(Option<String>, Option<String>)> {
    news.borrow()
        .iter()
        .filter_map(|item| match item {
            AudioNews::Advanced { from_key, to_key } => Some((from_key.clone(), to_key.clone())),
            _ => None,
        })
        .collect()
}
