//! Le MOYEU de « À l'écoute » (`media_session_hub.cpp` de la coquille CEF) : deux sources, la
//! vidéo et la musique d'Octave, se disputent UNE session du système. Règle PURE (horloge injectée,
//! aucun système) : une source qui JOUE passe devant ; entre deux, la plus récente à s'être mise à
//! jouer, sinon à avoir réclamé. La position n'est retransmise que si sa forme change (état, débit,
//! durée) ou si elle s'écarte de ce que le système extrapole (1,5 s en lecture, 0,5 s sinon).

use super::{Command, Controls, Kind, NowPlaying, Playback, Status};

/// Ce que le système reçoit (SMTC sous Windows ; rien ailleurs pour l'instant).
pub trait Backend {
    fn activate(&mut self);
    fn deactivate(&mut self);
    fn set_now_playing(&mut self, kind: Kind, now: &NowPlaying);
    fn set_playback(&mut self, playback: &Playback);
    fn set_controls(&mut self, controls: &Controls);
    /// La pochette de `url`, téléchargée par la session (macOS : une image ; MPRIS : un fichier).
    fn set_artwork(&mut self, _url: &str, _bytes: &[u8]) {}
}

/// `kJumpMs` : l'écart toléré en lecture avant de reposer la position.
const JUMP_MS: f64 = 1500.0;
/// À l'arrêt ou en pause, la position doit être juste.
const STILL_JUMP_MS: f64 = 500.0;

#[derive(Default)]
struct Slot {
    claimed: bool,
    claim_seq: u64,
    playing_seq: u64,
    now: Option<NowPlaying>,
    playback: Playback,
    /// Ce qui a été transmis, et quand (millisecondes de l'horloge du moyeu).
    sent: Option<(Playback, f64)>,
    controls: Controls,
}

pub struct Hub {
    backend: Box<dyn Backend>,
    video: Slot,
    music: Slot,
    shown: Option<Kind>,
    seq: u64,
}

/// Où le système croit être : la position transmise, avancée au rythme de la lecture.
fn extrapolated(sent: &Playback, at: f64, now: f64) -> f64 {
    if sent.status != Status::Playing {
        return sent.position_ms;
    }
    sent.position_ms + (now - at) * sent.rate
}

impl Hub {
    pub fn new(backend: Box<dyn Backend>) -> Self {
        Self {
            backend,
            video: Slot::default(),
            music: Slot::default(),
            shown: None,
            seq: 0,
        }
    }

    fn slot(&mut self, kind: Kind) -> &mut Slot {
        match kind {
            Kind::Video => &mut self.video,
            Kind::Music => &mut self.music,
        }
    }

    /// La source montrée par le système (celle qui reçoit les commandes).
    pub fn shown(&self) -> Option<Kind> {
        self.shown
    }

    pub fn claim(&mut self, kind: Kind) {
        self.seq += 1;
        let seq = self.seq;
        let slot = self.slot(kind);
        slot.claimed = true;
        slot.claim_seq = seq;
        self.recompute();
    }

    /// Une source relâchée repart de rien (titre, état, pochette).
    pub fn release(&mut self, kind: Kind) {
        *self.slot(kind) = Slot::default();
        self.recompute();
    }

    pub fn set_now_playing(&mut self, kind: Kind, now: NowPlaying) {
        let slot = self.slot(kind);
        if slot.now.as_ref() == Some(&now) {
            return;
        }
        slot.now = Some(now.clone());
        if self.shown == Some(kind) {
            self.backend.set_now_playing(kind, &now);
        } else {
            self.recompute();
        }
    }

    pub fn set_playback(&mut self, kind: Kind, playback: Playback, now_ms: f64) {
        let starts = playback.status == Status::Playing && self.slot(kind).playback.status != Status::Playing;
        if starts {
            self.seq += 1;
        }
        let seq = self.seq;
        let shown = self.shown == Some(kind);
        let slot = self.slot(kind);
        if starts {
            slot.playing_seq = seq;
        }
        slot.playback = playback;
        if shown {
            let push = match &slot.sent {
                None => true,
                Some((sent, at)) => {
                    let shape = sent.status != playback.status
                        || sent.rate != playback.rate
                        || sent.duration_ms != playback.duration_ms;
                    let drift = (extrapolated(sent, *at, now_ms) - playback.position_ms).abs();
                    let limit = if playback.status == Status::Playing {
                        JUMP_MS
                    } else {
                        STILL_JUMP_MS
                    };
                    shape || drift > limit
                }
            };
            if push {
                slot.sent = Some((playback, now_ms));
                self.backend.set_playback(&playback);
            }
        }
        // Une source qui se met à jouer peut passer devant l'autre.
        self.recompute();
    }

    pub fn set_controls(&mut self, kind: Kind, controls: Controls) {
        let shown = self.shown == Some(kind);
        let slot = self.slot(kind);
        if slot.controls == controls {
            return;
        }
        slot.controls = controls;
        if shown {
            self.backend.set_controls(&controls);
        }
    }

    /// La pochette téléchargée : le système ne la montre que si elle est celle de la source montrée.
    pub fn set_artwork(&mut self, url: &str, bytes: &[u8]) {
        let shown = self.shown.map(|kind| match kind {
            Kind::Video => &self.video,
            Kind::Music => &self.music,
        });
        if shown
            .and_then(|slot| slot.now.as_ref())
            .and_then(|now| now.artwork_url.as_deref())
            == Some(url)
        {
            self.backend.set_artwork(url, bytes);
        }
    }

    /// La source à qui va une commande du système.
    pub fn target(&self, _command: Command) -> Option<Kind> {
        self.shown
    }

    fn elect(&self) -> Option<Kind> {
        let mut best: Option<(Kind, (u8, u64))> = None;
        for (kind, slot) in [(Kind::Music, &self.music), (Kind::Video, &self.video)] {
            // Une fiche sans titre (la séance charge encore) ne se montre pas : jamais une carte vide.
            if !slot.claimed || slot.now.as_ref().is_none_or(|now| now.title.is_empty()) {
                continue;
            }
            // Sans source qui joue : la DERNIÈRE qui a joué (M-9), sinon la dernière à avoir réclamé.
            let rank = if slot.playback.status == Status::Playing {
                (1, slot.playing_seq)
            } else {
                (0, slot.claim_seq.max(slot.playing_seq))
            };
            if best.is_none_or(|(_, b)| rank > b) {
                best = Some((kind, rank));
            }
        }
        best.map(|(kind, _)| kind)
    }

    fn recompute(&mut self) {
        let next = self.elect();
        if next == self.shown {
            return;
        }
        let was_shown = self.shown.is_some();
        self.shown = next;
        let Some(kind) = next else {
            self.backend.deactivate();
            return;
        };
        if !was_shown {
            self.backend.activate();
        }
        let slot = self.slot(kind);
        let (now, controls, playback) = (slot.now.clone(), slot.controls, slot.playback);
        slot.sent = None;
        if let Some(now) = now {
            self.backend.set_now_playing(kind, &now);
        }
        self.backend.set_controls(&controls);
        self.backend.set_playback(&playback);
    }
}

#[cfg(test)]
#[path = "hub_tests.rs"]
mod tests;
