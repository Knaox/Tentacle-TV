//! CE QUE DIT UNE TÉLÉ (Google Cast), en faits. Elle a sa télécommande et son application : l'écran la suit.

use super::native::{PlayerTvIdle, PlayerTvState};
use super::native_news::known;
use super::report::{PlayerFault, PlayerNotice, PlayerPhase};
use super::seat::Seat;
use super::state::Session;

/// Ce qu'une télé vient de dire : ses pistes n'en sont jamais.
pub(super) type TvTold = Option<(bool, Option<PlayerNotice>)>;

impl Session {
    /// L'état de la télé, en faits. `None` : elle parle encore du titre d'avant, ou ne dit rien.
    pub(super) fn tv(
        &mut self,
        state: PlayerTvState,
        idle: Option<PlayerTvIdle>,
        position: f64,
        duration: f64,
        content_id: Option<&str>,
        now: f64,
    ) -> TvTold {
        let url = self.load.as_ref().map(|load| load.url.as_str());
        if content_id.is_some_and(|content| Some(content) != url) {
            return None;
        }
        let facts = &mut self.port.facts;
        if state == PlayerTvState::Idle {
            return match idle? {
                PlayerTvIdle::Finished => {
                    facts.phase = PlayerPhase::Ended;
                    Some((false, Some(PlayerNotice::Ended)))
                }
                PlayerTvIdle::Error => {
                    self.failed_natively(PlayerFault::EngineFailed);
                    Some((false, None))
                }
                PlayerTvIdle::Cancelled | PlayerTvIdle::Interrupted => None,
            };
        }
        let plays = matches!(state, PlayerTvState::Playing | PlayerTvState::Paused);
        let first = plays && !facts.started;
        let landed = plays && facts.seeking;
        facts.phase = PlayerPhase::Ready;
        facts.started |= plays;
        facts.buffering = !plays;
        facts.seeking = false;
        facts.duration_seconds = known(duration);
        self.placed(position, now);
        // Sa télécommande, sa notification : l'écran suivra (`settle_the_tv`).
        let still = state == PlayerTvState::Paused;
        self.port.tv_still = plays.then_some((still, first));
        let notice = if first {
            Some(PlayerNotice::FirstFrame)
        } else {
            landed.then_some(PlayerNotice::SeekLanded { seconds: position })
        };
        Some((false, notice))
    }
}

impl Seat {
    /// La télé est-elle dans l'état qu'on veut ? Son premier mot : le geste fait pendant qu'elle chargeait l'emporte.
    /// Ensuite, si elle s'arrête ou reprend, c'est sa télécommande.
    pub(super) fn settle_the_tv(&self) {
        let step = self.with(|session| {
            let (still, first) = session.port.tv_still.take()?;
            (still != session.port.paused).then_some((still, first, session.port.paused))
        });
        match step.flatten() {
            Some((_, true, wanted)) => self.pause_the_player(wanted),
            Some((still, false, _)) => self.paused_by_itself(still),
            None => {}
        }
    }
}
