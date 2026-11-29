//! La FILE des gestes de la fenêtre PiP (macOS) — le pendant de `windows_ops.rs`, et ce que GPUI
//! fait pour ses propres gestes de fenêtre (`zoom`, `toggle_fullscreen`, `resize` : une tâche).
//!
//! Défaut E-1 (essai du 24/11) : poser le cadre PENDANT une mise à jour de GPUI (l'adoption de la
//! fenêtre, chaque image de son animation, `video/pip_motion.rs`) faisait rappeler par AppKit, sur
//! le champ, `setFrameSize:` et `windowDidMove:` de la fenêtre ; GPUI voulait alors emprunter
//! l'application déjà empruntée (« handling move|resize for window …: RefCell already borrowed »)
//! et perdait ses bornes — la mise en page de la fenêtre restait à l'ancienne taille. Chaque geste
//! est donc POSTÉ sur la file principale et joué au tour suivant de la boucle, hors de toute mise à
//! jour ; ils se jouent dans l'ordre demandé (la place avant de montrer). Une place demandée et pas
//! encore jouée fait foi (`frame`), comme sous Windows (`pending_place`).

use std::cell::Cell;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::NSPanel;
use objc2_foundation::{NSOperationQueue, NSRect};

/// Les places demandées (règle pure) : la DERNIÈRE fait foi tant qu'elle n'est pas jouée ; une plus
/// ancienne encore en file est sautée ; fenêtre fermée, plus rien ne se joue.
struct PlaceQueue<F: Copy> {
    pending: Cell<Option<F>>,
    latest: Cell<u64>,
    closed: Cell<bool>,
}

impl<F: Copy> PlaceQueue<F> {
    fn new() -> Self {
        Self {
            pending: Cell::new(None),
            latest: Cell::new(0),
            closed: Cell::new(false),
        }
    }

    /// Une place demandée : son numéro.
    fn request(&self, frame: F) -> u64 {
        let seq = self.latest.get() + 1;
        self.latest.set(seq);
        self.pending.set(Some(frame));
        seq
    }

    /// Au tour de la place `seq` : se joue-t-elle (la dernière demandée, fenêtre ouverte) ?
    fn play(&self, seq: u64) -> bool {
        if self.closed.get() || self.latest.get() != seq {
            return false;
        }
        self.pending.set(None);
        true
    }

    fn pending(&self) -> Option<F> {
        self.pending.get()
    }

    fn close(&self) {
        self.closed.set(true);
        self.pending.set(None);
    }

    fn closed(&self) -> bool {
        self.closed.get()
    }
}

/// Les gestes de la fenêtre PiP, joués hors des mises à jour de GPUI.
#[derive(Clone)]
pub(super) struct PanelOps {
    panel: Retained<NSPanel>,
    places: Rc<PlaceQueue<NSRect>>,
}

impl PanelOps {
    pub(super) fn new(panel: &Retained<NSPanel>) -> Self {
        Self {
            panel: panel.clone(),
            places: Rc::new(PlaceQueue::new()),
        }
    }

    /// Le cadre en ce moment (repère d'AppKit) : la place demandée et pas encore jouée, sinon
    /// celui de la fenêtre.
    pub(super) fn frame(&self) -> NSRect {
        self.places.pending().unwrap_or_else(|| self.panel.frame())
    }

    /// Pose le cadre (repère d'AppKit), au tour suivant de la boucle.
    pub(super) fn place(&self, frame: NSRect) {
        let seq = self.places.request(frame);
        let (panel, places) = (self.panel.clone(), self.places.clone());
        post(move || {
            if places.play(seq) {
                panel.setFrame_display(frame, true);
            }
        });
    }

    /// Un geste sur la fenêtre (la montrer), joué au tour suivant, APRÈS les places déjà demandées.
    pub(super) fn run(&self, act: impl FnOnce() + 'static) {
        let places = self.places.clone();
        post(move || {
            if !places.closed() {
                act();
            }
        });
    }

    /// La fenêtre se ferme : ce qui reste en file ne se joue plus.
    pub(super) fn close(&self) {
        self.places.close();
    }
}

/// Joue `act` une fois, sur la file principale, hors de la mise à jour en cours.
fn post(act: impl FnOnce() + 'static) {
    let slot = Cell::new(Some(act));
    let block = RcBlock::new(move || {
        if let Some(act) = slot.take() {
            act();
        }
    });
    // SAFETY : file principale (fil de l'interface) ; le bloc ne touche que des fenêtres de ce fil.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&block) };
}

#[cfg(test)]
mod tests {
    use super::PlaceQueue;

    #[test]
    fn une_place_demandee_fait_foi_jusqua_etre_jouee() {
        let q = PlaceQueue::new();
        assert_eq!(q.pending(), None);
        let seq = q.request((10, 20));
        assert_eq!(q.pending(), Some((10, 20)));
        assert!(q.play(seq));
        assert_eq!(q.pending(), None);
    }

    #[test]
    fn une_place_ancienne_encore_en_file_est_sautee() {
        let q = PlaceQueue::new();
        let first = q.request((1, 1));
        let last = q.request((2, 2));
        assert!(!q.play(first), "la plus récente suit : l'ancienne ne se pose pas");
        assert_eq!(q.pending(), Some((2, 2)));
        assert!(q.play(last));
        assert_eq!(q.pending(), None);
    }

    #[test]
    fn fenetre_fermee_plus_rien_ne_se_joue() {
        let q = PlaceQueue::new();
        let seq = q.request((3, 3));
        q.close();
        assert!(q.closed());
        assert_eq!(q.pending(), None);
        assert!(!q.play(seq));
    }
}
