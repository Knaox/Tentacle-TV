//! LA SALLE de « Regarder ensemble » DITE PAR L'APP, quand c'est encore elle qui la tient (le mobile, jusqu'à ce que la
//! séance commune passe au moteur). Quand le moteur la tient lui-même (`watch_together::playback_link`), rien de ceci ne
//! sert : il la lit sur place.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::seat::Seat;
use super::view::PlayerSessionNews;
use crate::playback::overlay::{PlaybackOverlayEffect, PlaybackOverlayFacts, PlaybackOverlayGroupSkip};

/// Ce que la salle impose à ce lecteur.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerRoom {
    /// Quelqu'un n'est pas prêt : ni saut de passage, ni enchaînement.
    pub held: bool,
    /// Le décompte de saut que le serveur a armé pour tous.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub skip: Option<PlaybackOverlayGroupSkip>,
}

impl PlayerRoom {
    /// Pose la salle dans les faits de la coquille.
    pub fn fill(self, facts: &mut PlaybackOverlayFacts) {
        facts.group_session = Some(true);
        facts.group_skip = self.skip;
        facts.group_skip_held = Some(self.held);
        facts.proposes_skip = true;
    }
}

impl Seat {
    /// L'app entre dans une salle, en sort (`None`), ou dit ce qui y a changé.
    pub(super) fn room(&self, room: Option<PlayerRoom>) {
        self.with(|session| {
            session.in_group = room.is_some();
            session.room = room;
        });
        self.overlay_step(None);
    }

    /// Ce que la salle doit entendre de cette coquille.
    pub(super) fn tell_room(&self, effect: PlaybackOverlayEffect) {
        if self.with(|session| session.room.is_some()) == Some(true) {
            self.say(PlayerSessionNews::Room { effect });
        }
    }
}
