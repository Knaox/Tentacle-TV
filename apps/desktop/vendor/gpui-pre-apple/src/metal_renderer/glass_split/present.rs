//! TENTACLE (retouche n° 1) — I-3, I-4, I-5 (vague 4I) : une image RENDUE, présentée plus tard.
//!
//! Tant qu'un verre vit, la page, la pose des verres et les couches « dessus » changent dans la MÊME
//! transaction Core Animation (D-29, `sync`). Mesuré image par image au banc (vague 4I, `winrec`) :
//! PARFOIS le nouveau CADRE d'une couche « dessus » s'affichait une trame AVANT sa nouvelle image —
//! l'ancienne image étirée dans le nouveau cadre : l'en-tête agrandi en fantôme (I-3), la barre de
//! filtres déplacée (I-4), l'avatar écrasé ou masqué (I-5). Cause : `nextDrawable`, appelé APRÈS la
//! pose des cadres, peut valider la transaction implicite en cours quand il doit attendre une image
//! libre — les cadres partaient seuls. Chaque image (page, couches) est donc PRISE et RENDUE avant
//! le moindre cadre, puis tout est présenté après la pose : entre la pose et la présentation, plus
//! aucun appel ne touche la transaction.
//!
//! « Mue » (24/12) : il restait un éclair d'une image quand un verre part ou revient (la colonne étirée sur la fenêtre, ou la
//! barre de filtres écrasée dans la colonne). Relevé : une image présentée dans la transaction mais que la carte n'a pas
//! FINIE au moment où elle se valide (état 3, « planifié ») arrive une trame APRÈS les cadres — 8 départs sur 10, 3 retours
//! sur 10. Une image qui change un cadre est donc finie (`finish`) avant la pose ; les autres ne l'attendent pas.
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_metal::{MTLCommandBuffer, MTLDrawable};
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer};

use super::trace;

/// Une image rendue (commandes encodées), pas encore présentée.
pub(crate) struct Prepared {
    pub(crate) layer: Retained<CAMetalLayer>,
    pub(crate) drawable: Retained<ProtocolObject<dyn CAMetalDrawable>>,
    pub(crate) command_buffer: Retained<ProtocolObject<dyn MTLCommandBuffer>>,
    /// Déjà partie, et finie (`finish`).
    pub(crate) finished: bool,
}

impl Prepared {
    /// L'envoie à la carte. `finish` attend ensuite toutes celles d'une même image.
    pub(crate) fn send(&mut self) {
        // TENTACLE (retouche n° 5) : banc — son coût sur la carte graphique, son arrivée à l'écran.
        super::super::gpu_probe::watch(
            Retained::as_ptr(&self.layer) as usize,
            &self.command_buffer,
            ProtocolObject::from_ref(&*self.drawable),
        );
        self.command_buffer.commit();
        self.finished = true;
    }

    /// Attend que la carte l'ait finie : validée avec les cadres, elle arrive avec eux.
    pub(crate) fn finish(&self) {
        self.command_buffer.waitUntilCompleted();
    }

    /// Présente l'image : dans la transaction courante (`in_transaction`, D-29) ou par la file de
    /// Metal (le chemin de GPUI). `what` : (numéro d'image, couche) pour le banc.
    pub(crate) fn present(self, in_transaction: bool, what: Option<(u64, String)>) {
        let Self {
            layer,
            drawable,
            command_buffer,
            finished,
        } = self;
        if layer.presentsWithTransaction() != in_transaction {
            layer.setPresentsWithTransaction(in_transaction);
        }
        // TENTACLE (retouche n° 3) : la réserve d'images de cette couche se rendra au repos.
        super::super::drawable_rest::presented(&layer);
        // TENTACLE (retouche n° 5) : banc — son coût sur la carte graphique, son arrivée à l'écran.
        if !finished {
            super::super::gpu_probe::watch(
                Retained::as_ptr(&layer) as usize,
                &command_buffer,
                ProtocolObject::from_ref(&*drawable),
            );
        }
        let what = what.filter(|_| trace::on());
        if let Some((n, name)) = &what {
            trace::watch(*n, name, ProtocolObject::from_ref(&*drawable));
        }
        if in_transaction || finished {
            if !finished {
                command_buffer.commit();
                command_buffer.waitUntilScheduled();
            }
            // Banc : l'état du rendu au moment de la présentation (3 = planifié, 4 = terminé).
            if let Some((n, name)) = &what {
                trace::detail(format!("S {n} {name} {}", command_buffer.status().0));
            }
            drawable.present();
        } else {
            command_buffer.presentDrawable(ProtocolObject::from_ref(&*drawable));
            command_buffer.commit();
        }
    }
}
