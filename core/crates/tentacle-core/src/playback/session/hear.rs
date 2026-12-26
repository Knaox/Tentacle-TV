//! CE QUE LE LECTEUR RACONTE, rangé puis suivi. Un écho d'une ouverture précédente s'écarte.

use super::order::PlayerOrder;
use super::report::{PlayerNotice, PlayerReport};
use super::seat::Seat;

impl Seat {
    pub(super) fn hear(&self, report: PlayerReport) {
        let current = self.with(|session| session.load.as_ref().map(|load| load.load));
        if current.flatten() != Some(report.load) {
            return;
        }
        self.with(|session| {
            if let Some(tracks) = report.tracks {
                session.tracks = tracks;
                session.list_kept_tracks();
            }
            if let Some(facts) = report.facts {
                session.facts = facts;
            }
        });
        for notice in report.notices {
            self.heard(notice);
        }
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
                self.report_seek(seconds + offset);
                self.overlay_step(None);
            }
            PlayerNotice::PauseChanged | PlayerNotice::Ended => self.overlay_step(None),
            PlayerNotice::StreamChecked { ended, until_seconds } => self.stream_checked(ended, until_seconds),
        }
    }
}
