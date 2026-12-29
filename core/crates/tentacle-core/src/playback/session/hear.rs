//! CE QUE LE LECTEUR RACONTE, rangé puis suivi. Un écho d'une ouverture précédente s'écarte.

use super::order::PlayerOrder;
use super::report::{PlayerFacts, PlayerFault, PlayerNotice, PlayerPhase, PlayerReport, cut_short};
use super::seat::Seat;
use super::state::Session;

impl Session {
    /// « Fini », loin de la fin d'un film qui vient du réseau : la connexion s'est perdue.
    fn sure_of_the_end(&self, mut facts: PlayerFacts) -> PlayerFacts {
        let film = self.watch().and_then(|watch| watch.runtime_seconds);
        let position = facts.position_seconds.map(|seconds| seconds + self.offset());
        let duration = facts.duration_seconds.map(|seconds| seconds + self.offset()).or(film);
        if facts.phase == PlayerPhase::Ended && self.kept.is_none() && cut_short(position, duration) {
            facts.phase = PlayerPhase::Failed;
            facts.fault = Some(PlayerFault::StreamLost);
        }
        facts
    }
}

impl Seat {
    pub(super) fn hear(&self, report: PlayerReport) {
        let current = self.with(|session| session.load.as_ref().map(|load| load.load));
        if current.flatten() != Some(report.load) {
            return;
        }
        let clock = self.clock();
        self.with(|session| {
            if let Some(tracks) = report.tracks {
                session.tracks = tracks;
                session.list_kept_tracks();
            }
            if let Some(facts) = report.facts {
                let facts = session.or_lost_on_the_way(facts);
                if facts.paused != session.facts.paused {
                    session.quiet_since = facts.paused.then_some(clock);
                }
                session.facts = session.sure_of_the_end(facts);
                session.screen.seen |= session.facts.started;
            }
        });
        for notice in report.notices {
            // Une coupure n'est ni la fin du film, ni un saut atterri.
            let ends = matches!(notice, PlayerNotice::Ended | PlayerNotice::SeekLanded { .. });
            let cut = ends && self.with(|session| session.failed()) == Some(true);
            if !cut {
                self.heard(notice);
            }
        }
        self.follow_room();
        self.follow_waits();
        self.follow_motion();
        self.follow_dry();
        self.save_kept_due();
        self.report_position();
        self.watch_failures();
        self.watch_stall();
        self.check_drop();
        self.settle_tracks();
        self.settle_kept_tracks();
        self.tell();
    }

    fn heard(&self, notice: PlayerNotice) {
        match notice {
            PlayerNotice::FirstFrame => {
                let backoff = self.with(|session| session.engine.backoff_after.take());
                if let Some(seconds) = backoff.flatten() {
                    self.order(PlayerOrder::Tune {
                        seek_backoff_seconds: Some(seconds),
                        reserve_seconds: None,
                    });
                }
                self.report_start();
                self.overlay_step(None);
            }
            PlayerNotice::SeekLanded { seconds } => {
                let offset = self.with(|session| session.offset()).unwrap_or(0.0);
                self.seek_told_landed();
                self.report_seek(seconds + offset);
                self.landed_in_the_room(seconds + offset);
                self.overlay_step(None);
            }
            PlayerNotice::PauseChanged | PlayerNotice::Ended => self.overlay_step(None),
            PlayerNotice::StreamChecked { ended, until_seconds } => self.stream_checked(ended, until_seconds),
        }
    }
}
