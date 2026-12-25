//! TENTACLE (retouche n° 8) : ce que la scène sait des surfaces qui savent PARTIR (`window/parting.rs`) — la clé de
//! chacune et ses opérations, qu'elle ait été peinte ou rejouée du cache de sa vue.
use std::ops::Range;

use super::{PaintOperation, Scene};

#[derive(Clone, Debug)]
pub(crate) struct Parting {
    pub(crate) id: u64,
    pub(crate) range: Range<usize>,
    /// Elle se voyait telle quelle : ni dans une page qui s'efface, ni à une autre échelle, ni portée par un mobile
    /// qui l'éteint déjà (la palette de recherche) — elle reparaîtrait d'un éclair après son propre fondu.
    pub(crate) plain: bool,
}

/// Les surfaces de cette image, dans l'ordre où elles commencent.
#[derive(Default)]
pub(crate) struct Partings {
    pub(crate) all: Vec<Parting>,
    /// Un rang par déplacement en cours ; `None` : ce n'est pas une surface qui part.
    open: Vec<Option<usize>>,
    /// Le déplacement qui suit en est une.
    next: Option<Parting>,
}

impl Partings {
    pub(super) fn clear(&mut self) {
        self.all.clear();
        self.open.clear();
        self.next = None;
    }
}

impl Scene {
    /// Le prochain déplacement (retouche n° 6) porte une surface qui sait partir. Une marque à elle, jamais un bit de
    /// sa clé : celles des mobiles sont des hachages, elles les ont tous.
    pub(crate) fn mark_parting(&mut self, id: u64) {
        let at = self.paint_operations.len();
        self.paint_operations.push(PaintOperation::Parts(id));
        self.partings.next = Some(Parting {
            id,
            range: at..at,
            plain: self.zoom.is_none() && self.fade.is_none() && self.moving.last().is_none_or(|outer| outer.rests()),
        });
    }

    /// Un déplacement s'ouvre.
    pub(super) fn open_parting(&mut self) {
        let rank = self.partings.next.take().map(|parting| {
            self.partings.all.push(parting);
            self.partings.all.len() - 1
        });
        self.partings.open.push(rank);
    }

    /// Le dernier ouvert se referme.
    pub(super) fn close_parting(&mut self) {
        if let Some(Some(rank)) = self.partings.open.pop() {
            self.partings.all[rank].range.end = self.paint_operations.len();
        }
    }
}
