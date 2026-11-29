//! LA COQUILLE DE LECTURE, tenue par le cœur — une seule pour toutes les
//! surfaces (web, bureau, mobile, Apple TV, Android TV).
//!
//! Le lecteur donne ses FAITS à chaque pas (position, état du moteur, passages,
//! réglages du compte, séance Watch Together) ou un GESTE (la croix, « Passer »,
//! « Lire maintenant »…) ; le cœur rend la VUE : l'habillage à montrer (bouton
//! de saut, carte ou pilule de l'épisode suivant, affiche de fin), la durée des
//! glissières, les passages en sourdine, et les gestes que le lecteur joue
//! lui-même (aller à une position, l'épisode suivant, sortir). Le temps écoulé
//! se compte à l'horloge du cœur, d'un pas d'horloge au suivant ; la vue dit
//! quand redonner les faits (250 ms pendant un décompte, 1 s sinon).
//!
//! Les règles sont celles des passages (`segments/` : candidat, arbitre,
//! réducteurs du saut et de l'enchaînement) ; ce module ne porte que leur
//! ÉTAT d'un pas à l'autre — ce que `usePlaybackOverlay` (api-client) tenait
//! dans React. Une séance par lecteur monté (`session`, une clé donnée par le
//! client) ; au plus quatre retenues, la plus ancienne oubliée.

mod facts;
pub mod flash;
#[cfg(test)]
mod flash_tests;
mod frame;
mod gestures;
mod session;
#[cfg(test)]
mod tests;
mod view;

pub use facts::{PlaybackOverlayFacts, PlaybackOverlayGesture, PlaybackOverlayGroupSkip};
pub use session::{OVERLAY_FRAME_COUNTING_MS, OVERLAY_FRAME_IDLE_MS};
pub use view::{PlaybackOverlayEffect, PlaybackOverlayMuted, PlaybackOverlayTotals, PlaybackOverlayView};

use crate::context::CoreContext;
use session::OverlaySession;

/// Au-delà, la plus ancienne séance est oubliée (un lecteur démonté sans `overlayClose`).
const MAX_OVERLAY_SESSIONS: usize = 4;

/// Les séances de la coquille : une case du domaine (`context.with_state`).
#[derive(Default)]
pub struct PlaybackOverlays {
    sessions: Vec<(String, OverlaySession)>,
}

impl PlaybackOverlays {
    fn session(&mut self, key: &str) -> &mut OverlaySession {
        let index = match self.sessions.iter().position(|(known, _)| known == key) {
            Some(index) => index,
            None => {
                if self.sessions.len() >= MAX_OVERLAY_SESSIONS {
                    self.sessions.remove(0);
                }
                self.sessions.push((key.to_owned(), OverlaySession::default()));
                self.sessions.len() - 1
            }
        };
        &mut self.sessions[index].1
    }
}

/// Un pas de la coquille : les faits du lecteur (et un geste) → la vue.
pub fn overlay_frame(
    context: &CoreContext,
    session: &str,
    facts: &PlaybackOverlayFacts,
    gesture: Option<PlaybackOverlayGesture>,
) -> PlaybackOverlayView {
    let now = context.now_ms() as f64;
    context.with_state(|overlays: &mut PlaybackOverlays| overlays.session(session).step(now, facts, gesture))
}

/// Le lecteur est démonté : sa séance est oubliée.
pub fn overlay_close(context: &CoreContext, session: &str) {
    context.with_state(|overlays: &mut PlaybackOverlays| overlays.sessions.retain(|(known, _)| known != session));
}
