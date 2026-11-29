//! LE LIEN AVEC LA COQUILLE DE LECTURE — ce que le lecteur lit de la séance
//! Watch Together, et ce qu'il lui dit, sans rien connaître d'elle.
//!
//! La coquille de lecture (`playback::overlay`) décide seule des passages et de
//! la suite ; en séance, trois FAITS la retiennent ou l'arment (`facts`) :
//! une séance est active sur ce titre, la salle n'est pas « tous prêts », le
//! serveur a armé un décompte commun. Et trois EFFETS repartent vers la salle
//! (`effects`) : proposer un saut, dire qu'on a refusé un passage, dire qu'on a
//! refusé la suite. Le refus d'un AUTRE membre arrive par l'évènement
//! `remoteDismiss`.
//!
//! Pendant de `useGroupSkipCountdown` et `introSkipRefusal` (api-client) et de
//! la composition de `useMobileGroupPlayback` (mobile) : mêmes règles, lues ici
//! sur la séance que le cœur tient (SyncPlay en direct, canal du serveur).
//!
//! Deux portes pour le lecteur, au choix de son propriétaire :
//! - dans le cœur : `fill_overlay_facts` avant un pas de la coquille, puis
//!   `apply_overlay_effects` sur ce qu'elle rend ;
//! - par la porte : `watchTogether.playbackFacts` et `watchTogether.overlayEffect`.

mod effects;
mod facts;
#[cfg(test)]
mod tests;

pub use effects::{
    WtOverlayEffect, WtRemoteDismissal, apply_effect, apply_overlay_effects, remote_dismissal_of, send_to_group,
};
pub use facts::{WtGroupSkip, WtPlaybackFacts, compute, fill_overlay_facts, playback_facts};

use super::{WatchTogetherAnswer as A, WatchTogetherIntent as I};
use crate::context::CoreContext;

/// Rend la réponse d'une question du lecteur ; `Err(intention)` : elle n'est pas à ce lien.
pub fn handle(context: &CoreContext, intent: I) -> Result<A, I> {
    Ok(match intent {
        I::PlaybackFacts {
            item_id,
            position_seconds,
        } => A::PlaybackFacts(playback_facts(context, &item_id, position_seconds)),
        I::OverlayEffect { item_id, effect } => A::OverlayEffect(apply_effect(context, &item_id, effect)),
        other => return Err(other),
    })
}
