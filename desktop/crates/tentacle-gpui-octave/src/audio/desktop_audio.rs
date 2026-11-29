//! Le moteur audio d'Octave sur le BUREAU : libmpv SANS vidéo (`vid=no`), sur
//! la liaison de `lecteur` (`video::mpv`), des cœurs À PART de celui du film.
//!
//! - **Les cœurs mpv naissent à la PREMIÈRE écoute** et sont RELÂCHÉS quand la
//!   musique s'arrête pour de bon (« Arrêter », la file finie) : une app qui
//!   n'ouvre jamais Octave ne charge ni libmpv ni ses bibliothèques, et ne
//!   paie rien au démarrage (demande de `lecteur` et de `coquille`, 14/11).
//! - Le suivant se précharge dans la liste de mpv (enchaînement sans blanc :
//!   `prefetch-playlist`, `gapless-audio`) ; quand mpv passe de lui-même au
//!   suivant, on le dit (`advanced`).
//! - La « transition douce » (`desktop_fade.rs`) : le suivant arrive sur la
//!   SECONDE platine, les deux sonnent ensemble le temps du fondu.
//! - Les sources arrivent ABSOLUES avec leurs en-têtes (`absolute_sources`).
//!   `http-header-fields` est une option GLOBALE d'un cœur mpv : un titre mis
//!   dans sa liste s'ouvre avec les en-têtes du titre EN COURS. Un suivant n'y
//!   entre donc que s'il a les MÊMES ; sinon il est RETENU et s'ouvre à la fin
//!   du titre, avec les siens — jamais le jeton du compte vers l'hôte du flux
//!   direct d'une extension (S-14). Le titre d'un fondu a SA platine, donc ses
//!   propres en-têtes.
//! - En banc muet (`TENTACLE_MUTE=1`), aucun son ne sort (`video::silent`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::audio::port::{AudioCommand, AudioNews, AudioPort, AudioSink, AudioSource};
use futures_channel::mpsc::unbounded;
use futures_util::StreamExt;

use super::control::{CoreFactory, MpvControl, OBSERVED, options};
use super::deck::Deck;
use super::desktop_fade::Fade;
use tentacle_gpui_player::video::mpv::MpvCore;

pub struct DesktopAudio {
    pub(super) sink: AudioSink,
    factory: CoreFactory,
    pub(super) decks: [RefCell<Deck>; 2],
    /// La platine courante (l'autre sert au fondu).
    pub(super) current: Cell<usize>,
    /// Le volume voulu (0 à 1) et le muet : ceux des deux platines, hors fondu.
    pub(super) volume: Cell<f64>,
    muted: Cell<bool>,
    /// Le suivant qui arrivera EN FONDU (clé, source, durée du fondu) : hors de toute liste de mpv
    /// jusqu'à ce que le fondu commence.
    pub(super) fade_next: RefCell<Option<(String, AudioSource, f64)>>,
    pub(super) fade: RefCell<Option<Fade>>,
}

impl DesktopAudio {
    pub fn create(sink: AudioSink, cx: &mut gpui::App) -> Option<Rc<Self>> {
        let (tx, mut rx) = unbounded();
        // Une platine = un cœur, étiqueté de son rang : ses évènements disent d'où ils viennent.
        let factory: CoreFactory = Box::new(move |index| {
            let core = MpvCore::create(
                &options(tentacle_gpui_player::hooks::silent()),
                &OBSERVED,
                index as u64,
                tx.clone(),
            )
            .ok()?;
            Some(Box::new(core) as Box<dyn MpvControl>)
        });
        let engine = Rc::new(Self::with_factory(sink, factory));
        let weak = Rc::downgrade(&engine);
        // Les évènements de mpv, relus sur le fil de l'interface.
        cx.spawn(async move |_| {
            while let Some((index, event)) = rx.next().await {
                let Some(engine) = weak.upgrade() else { break };
                engine.on_event(index as usize, event);
            }
        })
        .detach();
        Some(engine)
    }

    pub(super) fn with_factory(sink: AudioSink, factory: CoreFactory) -> Self {
        Self {
            sink,
            factory,
            decks: [RefCell::new(Deck::idle()), RefCell::new(Deck::idle())],
            current: Cell::new(0),
            volume: Cell::new(1.0),
            muted: Cell::new(false),
            fade_next: RefCell::new(None),
            fade: RefCell::new(None),
        }
    }

    pub(super) fn cur(&self) -> usize {
        self.current.get()
    }

    pub(super) fn oth(&self) -> usize {
        1 - self.current.get()
    }

    /// Le cœur de cette platine, né maintenant s'il ne l'est pas ; `false` : libmpv ne répond pas.
    pub(super) fn ensure(&self, index: usize) -> bool {
        let mut deck = self.decks[index].borrow_mut();
        if deck.core.is_none() {
            deck.core = (self.factory)(index);
            deck.set_volume(self.volume.get());
            if !tentacle_gpui_player::hooks::silent() {
                deck.set("mute", if self.muted.get() { "yes" } else { "no" });
            }
        }
        deck.core.is_some()
    }

    /// La musique s'arrête pour de bon : les cœurs mpv sont rendus (mémoire, fils, bibliothèques au repos).
    pub(super) fn release(&self) {
        *self.fade.borrow_mut() = None;
        *self.fade_next.borrow_mut() = None;
        for deck in &self.decks {
            *deck.borrow_mut() = Deck::idle();
        }
    }

    /// Les cœurs sont-ils nés ? (Essais, et ce que mesure le banc au repos.)
    #[cfg(test)]
    pub(super) fn alive(&self) -> usize {
        self.decks.iter().filter(|deck| deck.borrow().core.is_some()).count()
    }

    pub(super) fn report(&self, status: &'static str) {
        let news = {
            let deck = self.decks[self.cur()].borrow();
            AudioNews::State {
                status,
                track_key: deck.keys.first().cloned(),
                position_ms: deck.position_ms,
                duration_ms: deck.duration_ms,
                volume: Some(self.volume.get()),
                muted: Some(self.muted.get()),
            }
        };
        (self.sink)(news);
    }

    /// Le suivant retenu s'ouvre avec SES en-têtes : un enchaînement sans préchargement, dit au
    /// moteur Tentacle comme celui de mpv.
    pub(super) fn chain_held(&self, key: String, source: AudioSource) {
        let from_key = self.decks[self.cur()].borrow().keys.first().cloned();
        (self.sink)(AudioNews::Advanced {
            from_key,
            to_key: Some(key.clone()),
        });
        self.play(key, &source, 0.0);
    }

    fn play(&self, key: String, source: &AudioSource, start_ms: f64) {
        self.cancel_fade();
        *self.fade_next.borrow_mut() = None;
        if !self.ensure(self.cur()) {
            self.report("error");
            return;
        }
        let mut deck = self.decks[self.cur()].borrow_mut();
        deck.open(key, source, start_ms);
        deck.set("pause", "no");
        deck.paused = false;
        drop(deck);
        self.report("loading");
    }

    fn set_next(&self, next: Option<(String, AudioSource)>, crossfade_ms: f64) {
        // Après la moitié d'un fondu, le titre arrivé est déjà le courant : son « suivant » se pose sur SA
        // platine, et le fondu va à son terme — jamais coupé à mi-chemin par l'annonce du titre d'après.
        let passed_mid = self.fade.borrow().as_ref().is_some_and(|fade| fade.passed_mid);
        if !passed_mid {
            // Le même suivant redit pendant son fondu : rien à refaire.
            let same = next.as_ref().map(|(key, _)| key) == self.decks[self.oth()].borrow().keys.first();
            if self.fade.borrow().is_some() && same {
                return;
            }
            self.cancel_fade();
        }
        *self.fade_next.borrow_mut() = None;
        let mut deck = self.decks[self.cur()].borrow_mut();
        deck.command(&["playlist-clear"]);
        deck.keys.truncate(1);
        deck.held = None;
        match next {
            // Un fondu l'attend : il arrivera sur l'autre platine, avec ses propres en-têtes.
            Some((key, source)) if crossfade_ms > 0.0 => {
                drop(deck);
                *self.fade_next.borrow_mut() = Some((key, source, crossfade_ms));
            }
            // Les mêmes en-têtes que le titre en cours : dans la liste de mpv, préchargé.
            Some((key, source)) if source.headers == deck.headers => {
                deck.keys.push(key);
                deck.command(&["loadfile", &source.url, "append"]);
            }
            held => deck.held = held,
        }
    }
}

impl AudioPort for DesktopAudio {
    fn command(&self, command: AudioCommand) {
        match command {
            AudioCommand::Play {
                track_key,
                source,
                start_ms,
            } => self.play(track_key, &source, start_ms),
            AudioCommand::SetNext { next, crossfade_ms } => self.set_next(next, crossfade_ms),
            AudioCommand::Pause => self.pause_all(true),
            AudioCommand::Resume => self.pause_all(false),
            AudioCommand::Stop => {
                self.decks.iter().for_each(|deck| deck.borrow_mut().clear());
                self.report("idle");
                // « Arrêter » : la file est vidée, les cœurs sont rendus.
                self.release();
            }
            AudioCommand::Seek { position_ms } => {
                // Un saut coupe le fondu : le titre en cours se replace, seul.
                self.cancel_fade();
                let seconds = format!("{}", position_ms / 1000.0);
                self.decks[self.cur()].borrow().command(&["seek", &seconds, "absolute"]);
            }
            AudioCommand::SetVolume { volume } => {
                self.volume.set(volume.clamp(0.0, 1.0));
                // Pendant un fondu, les courbes repartent de ce volume au battement suivant.
                if self.fade.borrow().is_none() {
                    self.decks
                        .iter()
                        .for_each(|deck| deck.borrow().set_volume(self.volume.get()));
                }
            }
            AudioCommand::SetMuted { muted } => {
                self.muted.set(muted);
                if !tentacle_gpui_player::hooks::silent() {
                    let value = if muted { "yes" } else { "no" };
                    self.decks.iter().for_each(|deck| deck.borrow().set("mute", value));
                }
            }
            AudioCommand::SwapSource { track_key, source } => {
                let at = self.decks[self.cur()].borrow().position_ms;
                self.play(track_key, &source, at);
            }
        }
    }

    fn initial(&self) -> (f64, bool) {
        (self.volume.get(), self.muted.get())
    }

    fn absolute_sources(&self) -> bool {
        true
    }

    fn level(&self) -> Option<f64> {
        self.decks[self.cur()].borrow().level()
    }
}

#[cfg(test)]
#[path = "desktop_audio_tests.rs"]
mod tests;
