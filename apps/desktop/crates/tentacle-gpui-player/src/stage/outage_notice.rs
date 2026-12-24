//! Le MESSAGE de la panne de Jellyfin (`JellyfinOutageNotice.tsx`) : un avis parmi les autres (`kit::notice`),
//! temporaire, son compte à rebours suspendu au survol ; il paraît à chaque nouvel état (le moteur dit
//! l'« occasion » : `outage_notice_of`), puis s'efface — la lecture continue sur sa réserve. Quand la panne DURE,
//! « ne répond toujours pas » est bloquant et propose « Réessayer » (le flux rouvert, position gardée).

use std::time::{Duration, Instant};

use gpui::Context;
use tentacle_core::library::health::outage::OutageView;
use tentacle_core::playback::recovery::{OutageNoticeModel, outage_notice_of};
use tentacle_gpui_kit::notice::{Clock, Notice, Weight};
use tentacle_gpui_kit::{Icon, i18n};

use super::outage::{playback_phase, playback_state};
use super::{PlayerStage, notices};

struct Shown {
    model: OutageNoticeModel,
    clock: Clock,
}

#[derive(Default)]
pub(super) struct OutageNoticeState {
    shown: Option<Shown>,
    /// L'occasion dont le compte est fini, ou chassée : elle ne reparaît pas.
    done: Option<String>,
}

impl OutageNoticeState {
    pub(super) fn clock(&mut self) -> Option<&mut Clock> {
        self.shown.as_mut().map(|shown| &mut shown.clock)
    }

    /// Son temps est écoulé, ou on l'a chassé.
    pub(super) fn finish(&mut self) {
        if let Some(shown) = self.shown.take() {
            self.done = Some(shown.model.occasion);
        }
    }
}

impl PlayerStage {
    /// La vue a changé : le message de cette occasion (ou plus rien).
    pub(super) fn update_outage_notice(&mut self, view: OutageView, cx: &mut Context<Self>) {
        let notice = &mut self.outage.notice;
        let model = self.playing.as_ref().and_then(|_| {
            outage_notice_of(
                playback_phase(view.phase),
                playback_state(view.state),
                f64::from(view.recoveries),
                notice.done.as_deref(),
            )
        });
        let known = notice.shown.as_ref().map(|shown| &shown.model.occasion);
        if known == model.as_ref().map(|model| &model.occasion) {
            return;
        }
        notice.shown = model.map(|model| Shown {
            clock: Clock::new(Duration::from_secs_f64(model.duration_ms / 1000.0), Instant::now()),
            model,
        });
        self.tick_notices(cx);
    }

    pub(super) fn outage_notice(&self, cx: &Context<Self>) -> Option<Notice> {
        let shown = self.outage.notice.shown.as_ref()?;
        let weight = if shown.model.long {
            Weight::Blocking
        } else {
            Weight::Info
        };
        let notice = Notice::new("player-jellyfin-outage", weight, Icon::HardDrives)
            .title(i18n::tr(shown.model.copy.title_key))
            .line(i18n::tr(shown.model.copy.hint_key))
            .close(notices::act(cx, |stage, _| stage.outage.notice.finish()));
        let notice = notices::timed(notice, &shown.clock, cx, |stage| stage.outage.notice.clock());
        Some(if shown.model.long {
            notice.primary(
                i18n::tr("player:jellyfinOutage.retry"),
                notices::act(cx, |stage, cx| {
                    stage.outage.notice.finish();
                    stage.reopen_after_outage(cx);
                }),
            )
        } else {
            notice
        })
    }
}
