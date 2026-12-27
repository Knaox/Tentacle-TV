//! QUAND redessiner le suivi en direct : la Live Activity d'iOS et la notification d'Android suivent la même cadence
//! — chaque dessin coûte du budget à l'un et de la batterie à l'autre. PUR.
//!
//! Tout de suite : un changement de phase (une attente se DIT dès qu'elle commence), du nombre de titres, ou une fin
//! estimée qui bouge franchement. Pour la barre seule : un pas de 5 %, au plus toutes les dix secondes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::live::{LiveView, OfflineLivePhase};
use crate::offline::rules::live::{
    LIVE_ESTIMATE_TAU_MS, OfflineLiveBarContent, OfflineLiveEstimate, live_bar_start_ms, next_live_estimate,
    should_publish_estimate,
};

const PERCENT_STEP: i64 = 5;
const PROGRESS_EVERY_MS: f64 = 10_000.0;

/// Ce qui s'affiche, tel quel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLiveContent {
    pub phase: OfflineLivePhase,
    pub remaining: i64,
    pub total: i64,
    /// Pour-cent entier ; `null` sans taille connue.
    pub percent: Option<i64>,
    /// La fin estimée (epoch, millisecondes) — seulement en `transferring`.
    pub ends_at_ms: Option<f64>,
    /// Le départ VIRTUEL d'une barre qui avance seule jusqu'à la fin, app suspendue comprise.
    pub bar_start_ms: Option<f64>,
    /// Le titre restant, s'il n'y en a qu'un.
    pub single: Option<String>,
    pub series_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineLiveStep {
    /// Rien d'assez neuf ; `content` : ce qui est affiché.
    None {
        content: Option<OfflineLiveContent>,
    },
    Draw {
        content: OfflineLiveContent,
    },
    End,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Published {
    estimate: Option<OfflineLiveEstimate>,
    shown: Option<OfflineLiveContent>,
    shown_at_ms: f64,
}

fn content_of(view: &LiveView, estimate: Option<&OfflineLiveEstimate>, now_ms: f64) -> OfflineLiveContent {
    let percent = view
        .fraction
        .map(|fraction| (fraction * 100.0).floor().clamp(0.0, 100.0));
    let ends_at_ms = estimate.map(|estimate| estimate.ends_at_ms.round());
    let bar = OfflineLiveBarContent {
        phase: if view.phase == OfflineLivePhase::Transferring {
            "transferring"
        } else {
            ""
        }
        .to_owned(),
        percent,
        ends_at_ms,
    };
    #[allow(clippy::cast_possible_truncation)]
    OfflineLiveContent {
        phase: view.phase,
        remaining: view.remaining,
        total: view.total,
        percent: percent.map(|percent| percent as i64),
        ends_at_ms,
        bar_start_ms: live_bar_start_ms(&bar, now_ms),
        single: view.single.clone(),
        series_name: view.series_name.clone(),
    }
}

impl Published {
    /// `force` : redessiner l'état du moment même sans rien de neuf (l'app passe derrière, un dessin refusé).
    pub fn step(&mut self, view: Option<&LiveView>, now_ms: f64, force: bool) -> OfflineLiveStep {
        let Some(view) = view else {
            let had = std::mem::take(self).shown.is_some();
            return if had {
                OfflineLiveStep::End
            } else {
                OfflineLiveStep::None { content: None }
            };
        };
        self.estimate = (view.phase == OfflineLivePhase::Transferring)
            .then(|| next_live_estimate(self.estimate.as_ref(), view.raw_eta_ms, now_ms, LIVE_ESTIMATE_TAU_MS))
            .flatten();
        let next = content_of(view, self.estimate.as_ref(), now_ms);
        let draw = match &self.shown {
            None => true,
            Some(shown) => force || structural(shown, &next) || self.moved(shown, &next, now_ms),
        };
        if !draw {
            // La fin affichée reste celle à laquelle on compare.
            return OfflineLiveStep::None {
                content: self.shown.clone(),
            };
        }
        self.shown = Some(next.clone());
        self.shown_at_ms = now_ms;
        OfflineLiveStep::Draw { content: next }
    }

    fn moved(&self, shown: &OfflineLiveContent, next: &OfflineLiveContent, now_ms: f64) -> bool {
        let percent = match (shown.percent, next.percent) {
            (Some(shown), Some(next)) => (next - shown).abs() >= PERCENT_STEP,
            (shown, next) => shown != next,
        };
        should_publish_estimate(shown.ends_at_ms, next.ends_at_ms, now_ms)
            || (percent && now_ms - self.shown_at_ms >= PROGRESS_EVERY_MS)
    }
}

fn structural(shown: &OfflineLiveContent, next: &OfflineLiveContent) -> bool {
    shown.phase != next.phase
        || (shown.remaining, shown.total) != (next.remaining, next.total)
        || shown.single != next.single
        || shown.series_name != next.series_name
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(fraction: f64, eta_ms: f64) -> LiveView {
        LiveView {
            phase: OfflineLivePhase::Transferring,
            remaining: 2,
            total: 3,
            fraction: Some(fraction),
            raw_eta_ms: Some(eta_ms),
            single: None,
            series_name: None,
        }
    }

    fn drawn(step: &OfflineLiveStep) -> bool {
        matches!(step, OfflineLiveStep::Draw { .. })
    }

    #[test]
    fn the_first_one_is_drawn_and_nothing_new_draws_nothing() {
        let mut live = Published::default();
        assert!(drawn(&live.step(Some(&view(0.4, 600_000.0)), 0.0, false)));
        let quiet = live.step(Some(&view(0.41, 595_000.0)), 5_000.0, false);
        assert!(matches!(quiet, OfflineLiveStep::None { content: Some(shown) } if shown.percent == Some(40)));
        // Forcé : l'état du moment, avec la barre retenue.
        let forced = live.step(Some(&view(0.42, 595_000.0)), 5_000.0, true);
        assert!(matches!(forced, OfflineLiveStep::Draw { content } if content.percent == Some(42)));
    }

    #[test]
    fn a_wait_and_a_title_less_are_said_at_once() {
        let mut live = Published::default();
        live.step(Some(&view(0.4, 600_000.0)), 0.0, false);
        let waiting = LiveView {
            phase: OfflineLivePhase::WaitingWifi,
            raw_eta_ms: None,
            ..view(0.4, 0.0)
        };
        let step = live.step(Some(&waiting), 1_000.0, false);
        assert!(
            matches!(&step, OfflineLiveStep::Draw { content } if content.ends_at_ms.is_none() && content.bar_start_ms.is_none())
        );
        let fewer = LiveView {
            remaining: 1,
            ..waiting
        };
        assert!(drawn(&live.step(Some(&fewer), 1_500.0, false)));
    }

    #[test]
    fn the_bar_moves_by_five_every_ten_seconds_at_most() {
        let mut live = Published::default();
        live.step(Some(&view(0.4, 600_000.0)), 0.0, false);
        assert!(!drawn(&live.step(Some(&view(0.5, 595_000.0)), 5_000.0, false)));
        assert!(drawn(&live.step(Some(&view(0.5, 585_000.0)), 15_000.0, false)));
    }

    #[test]
    fn the_end_is_said_once() {
        let mut live = Published::default();
        live.step(Some(&view(0.4, 600_000.0)), 0.0, false);
        assert_eq!(live.step(None, 1_000.0, true), OfflineLiveStep::End);
        assert_eq!(live.step(None, 2_000.0, true), OfflineLiveStep::None { content: None });
    }

    /// À quarante pour cent, avec dix minutes devant : la barre est partie six minutes quarante plus tôt.
    #[test]
    fn the_bar_that_moves_alone_is_where_it_should_be() {
        let step = Published::default().step(Some(&view(0.4, 600_000.0)), 1_000_000.0, false);
        assert!(matches!(step, OfflineLiveStep::Draw { content }
            if content.ends_at_ms == Some(1_600_000.0) && content.bar_start_ms == Some(600_000.0)));
    }
}
