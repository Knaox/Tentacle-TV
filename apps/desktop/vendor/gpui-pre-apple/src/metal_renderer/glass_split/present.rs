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
//! ⚠️ Cela ne SUFFIT pas (« Mue », 24/12) : le Mac occupé, une image arrive encore une trame ou deux après son cadre — une
//! fois sur deux au retour d'une fiche. Rejoué hors de l'app (une page, une couche, un cadre qui saute) : ni attendre la
//! carte, ni couper la synchronisation, ni vider la file n'y changent rien. Rien ne doit donc DÉPENDRE de cet accord : une
//! couche qui montre quelque chose ne change plus de cadre (`slots`), un verre paraît en fondu (`join`), et ce qui part
//! s'attarde (la coquille).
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
}

impl Prepared {
    /// Présente l'image : dans la transaction courante (`in_transaction`, D-29) ou par la file de
    /// Metal (le chemin de GPUI). `what` : (numéro d'image, couche) pour le banc.
    pub(crate) fn present(self, in_transaction: bool, what: Option<(u64, String)>) {
        let Self {
            layer,
            drawable,
            command_buffer,
        } = self;
        if layer.presentsWithTransaction() != in_transaction {
            layer.setPresentsWithTransaction(in_transaction);
        }
        // TENTACLE (retouche n° 3) : la réserve d'images de cette couche se rendra au repos.
        super::super::drawable_rest::presented(&layer);
        // TENTACLE (retouche n° 5) : banc — son coût sur la carte graphique, son arrivée à l'écran.
        super::super::gpu_probe::watch(
            objc2::rc::Retained::as_ptr(&layer) as usize,
            &command_buffer,
            ProtocolObject::from_ref(&*drawable),
        );
        let what = what.filter(|_| trace::on());
        if let Some((n, name)) = &what {
            trace::watch(*n, name, ProtocolObject::from_ref(&*drawable));
        }
        if in_transaction {
            command_buffer.commit();
            command_buffer.waitUntilScheduled();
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
