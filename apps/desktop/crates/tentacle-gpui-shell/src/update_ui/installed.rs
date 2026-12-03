//! « MISE À JOUR INSTALLÉE » : le premier lancement d'un paquet plus récent le dit — une fois, dix
//! secondes, avec sa croix. Deux témoins (`update/fresh.rs`) : la période d'essai que l'assistant
//! vient d'ouvrir (l'app s'est remplacée elle-même), ou le dernier paquet que l'appareil a retenu
//! (une boutique, un gestionnaire de paquets l'ont remplacée). Pour les trois systèmes.
use std::time::Duration;

use gpui::{App, Context};
use tentacle_gpui_kit::device;

use super::{UpdateLayer, demo};
use crate::update::fresh;

/// Le pilote lit la période d'essai une fois le démarrage passé (1,5 s, puis l'identité de l'app —
/// `codesign` sur macOS) : deux regards, le second pour un poste lent.
const LOOKS: [Duration; 2] = [Duration::from_millis(2500), Duration::from_millis(4000)];
/// L'annonce se retire seule.
const SHOWN: Duration = Duration::from_secs(10);

/// Retient ce paquet comme le dernier lancé ; vrai s'il est PLUS RÉCENT que celui d'avant. Un
/// binaire de développement ne retient rien (il partage le profil de l'app installée).
fn remember_this_package(cx: &App) -> bool {
    let Some(now) = fresh::identity(crate::host::APP_VERSION, crate::update::build_number()) else {
        return false;
    };
    let before = device::get(fresh::LAST_RUN, cx);
    if before.as_deref() != Some(now.as_str()) {
        device::set(fresh::LAST_RUN, &now, cx);
    }
    before.is_some_and(|before| fresh::is_newer(&before, &now))
}

/// À la naissance de la couche : retient ce paquet, puis l'annonce s'il vient d'être installé.
pub(super) fn watch(cx: &mut Context<UpdateLayer>) {
    let newer = remember_this_package(cx);
    cx.spawn(async move |layer, cx| {
        let mut fresh_package = newer;
        for wait in LOOKS {
            cx.background_executor().timer(wait).await;
            fresh_package |= fresh::take_just_installed();
            if fresh_package {
                break;
            }
        }
        if !fresh_package {
            return;
        }
        eprintln!("[update] « Mise à jour installée » annoncée");
        if layer.update(cx, |layer, cx| layer.set_installed(true, cx)).is_ok() {
            cx.background_executor().timer(SHOWN).await;
            layer.update(cx, |layer, cx| layer.set_installed(false, cx)).ok();
        }
    })
    .detach();
}

/// La croix de l'annonce.
pub(super) fn dismiss(cx: &mut App) {
    if let Some(layer) = cx.try_global::<demo::Handle>().and_then(|handle| handle.0.upgrade()) {
        layer.update(cx, |layer, cx| layer.set_installed(false, cx));
    }
}
