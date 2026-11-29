//! Ce que mpv DIT au moteur audio du bureau : ses propriétés (position, durée, pause, attente,
//! repos, rang dans sa liste) et la fin d'un titre — par platine. Seule la platine COURANTE
//! parle au moteur Tentacle ; l'autre ne fait qu'avancer le fondu.

use crate::audio::port::AudioNews;

use super::desktop_audio::DesktopAudio;
use tentacle_gpui_player::video::mpv::{EndReason, MpvEvent, Node};

/// Une nouvelle de position au plus tous les 250 ms (le moteur Tentacle extrapole entre deux).
const POSITION_EVERY_MS: f64 = 250.0;

impl DesktopAudio {
    pub(super) fn on_event(&self, index: usize, event: MpvEvent) {
        let current = index == self.cur();
        match event {
            MpvEvent::Property { name, value } => self.on_property(index, &name, &value),
            MpvEvent::FileLoaded | MpvEvent::PlaybackRestart if current => {
                let status = self.decks[index].borrow().status();
                self.report(status);
            }
            MpvEvent::EndFile {
                reason: EndReason::Eof, ..
            } => self.on_end(index),
            MpvEvent::EndFile {
                reason: EndReason::Error,
                ..
            } if current => self.report("error"),
            _ => {}
        }
    }

    /// Fin d'un titre : sur la platine du fondu, le fondu s'achève ; sur la courante, le suivant
    /// retenu (ou celui qui attendait son fondu), sinon la fin de la file.
    fn on_end(&self, index: usize) {
        if self.fade.borrow().is_some() {
            self.fade_source_ended(index);
            return;
        }
        if index != self.cur() || self.decks[index].borrow().keys.len() > 1 {
            // Un préchargé dans la liste de mpv : `playlist-pos` dira l'enchaînement.
            return;
        }
        let held = self.decks[index].borrow_mut().held.take();
        let waiting = self.fade_next.borrow_mut().take().map(|(key, source, _)| (key, source));
        match held.or(waiting) {
            Some((key, source)) => self.chain_held(key, source),
            None => {
                self.report("ended");
                // La file est finie : plus rien à jouer, les cœurs sont rendus.
                self.release();
            }
        }
    }

    fn on_property(&self, index: usize, name: &str, value: &Node) {
        let current = index == self.cur();
        let mut deck = self.decks[index].borrow_mut();
        match name {
            "time-pos" => {
                deck.position_ms = value.as_f64().unwrap_or(0.0) * 1000.0;
                let quiet = (deck.position_ms - deck.last_report_ms).abs() < POSITION_EVERY_MS;
                if !quiet {
                    deck.last_report_ms = deck.position_ms;
                }
                drop(deck);
                // Chaque battement de l'une ou l'autre platine mène le fondu.
                self.fade_step();
                if !current || quiet {
                    return;
                }
            }
            "duration" => {
                deck.duration_ms = value.as_f64().map(|seconds| seconds * 1000.0);
                drop(deck);
            }
            "pause" => {
                deck.paused = matches!(value, Node::Flag(true));
                drop(deck);
            }
            "paused-for-cache" => {
                deck.buffering = matches!(value, Node::Flag(true));
                drop(deck);
            }
            "idle-active" => {
                deck.idle = matches!(value, Node::Flag(true));
                drop(deck);
            }
            "playlist-pos" => {
                // mpv a enchaîné sur le préchargé : il devient le courant.
                if current && value.as_i64() == Some(1) && deck.keys.len() > 1 {
                    let from_key = Some(deck.keys.remove(0));
                    let to_key = deck.keys.first().cloned();
                    deck.command(&["playlist-remove", "0"]);
                    drop(deck);
                    (self.sink)(AudioNews::Advanced { from_key, to_key });
                    self.report("playing");
                }
                return;
            }
            _ => return,
        }
        // La platine est RENDUE dans chaque branche qui arrive ici : la relire l'emprunte de nouveau.
        if !current {
            return;
        }
        let status = self.decks[index].borrow().status();
        self.report(status);
    }
}
