//! Le MESSAGE de la panne de Jellyfin (`JellyfinOutageNotice.tsx`) : temporaire, compte à rebours
//! visible, suspendu au survol ; il paraît à chaque nouvel état (le moteur dit l'« occasion » :
//! `outage_notice_of`), puis s'efface — la lecture continue sur sa réserve. Quand la panne DURE,
//! « ne répond toujours pas » est bloquant et propose « Réessayer » (le flux rouvert, position
//! gardée). Sous la barre du haut, au centre, comme l'avis « Qualité réduite ».

use std::time::{Duration, Instant};

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};
use tentacle_core::library::health::outage::OutageView;
use tentacle_core::playback::recovery::{OutageNoticeModel, outage_notice_of};
use tentacle_gpui_kit::components::{NoticeCard, NoticeCountdown, NoticeSeverity, NoticeSurface};
use tentacle_gpui_kit::{Icon, i18n};

use super::PlayerStage;
use super::outage::{playback_phase, playback_state};
use crate::chrome::tokens::{ROUND, head_top};

struct Shown {
    model: OutageNoticeModel,
    since: Instant,
    paused: Duration,
    hover_since: Option<Instant>,
}

#[derive(Default)]
pub(super) struct OutageNoticeState {
    shown: Option<Shown>,
    /// L'occasion dont le compte est fini, ou chassée : elle ne reparaît pas.
    done: Option<String>,
}

impl Shown {
    fn remaining(&self, now: Instant) -> Duration {
        let held = self.paused + self.hover_since.map_or(Duration::ZERO, |at| now - at);
        let total = Duration::from_secs_f64(self.model.duration_ms / 1000.0);
        total.saturating_sub((now - self.since).saturating_sub(held))
    }
}

impl PlayerStage {
    /// La vue a changé : le message de cette occasion (ou plus rien).
    pub(super) fn update_outage_notice(&mut self, view: OutageView, _cx: &mut Context<Self>) {
        let notice = &mut self.outage.notice;
        let model = self.playing.as_ref().and_then(|_| {
            outage_notice_of(
                playback_phase(view.phase),
                playback_state(view.state),
                f64::from(view.recoveries),
                notice.done.as_deref(),
            )
        });
        match model {
            None => notice.shown = None,
            Some(model) => {
                if notice.shown.as_ref().map(|shown| &shown.model.occasion) != Some(&model.occasion) {
                    notice.shown = Some(Shown {
                        model,
                        since: Instant::now(),
                        paused: Duration::ZERO,
                        hover_since: None,
                    });
                }
            }
        }
    }

    fn outage_notice_done(&mut self) {
        let notice = &mut self.outage.notice;
        if let Some(shown) = notice.shown.take() {
            notice.done = Some(shown.model.occasion);
        }
    }

    pub(super) fn outage_notice_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let remaining = self.outage.notice.shown.as_ref()?.remaining(Instant::now());
        if remaining.is_zero() {
            self.outage_notice_done();
            return None;
        }
        window.request_animation_frame();
        let shown = self.outage.notice.shown.as_ref()?;
        let total = shown.model.duration_ms / 1000.0;
        let countdown = NoticeCountdown {
            seconds_left: remaining.as_secs_f64().ceil() as u32,
            running: shown.hover_since.is_none(),
            remaining: (remaining.as_secs_f64() / total).clamp(0.0, 1.0) as f32,
        };
        let severity = if shown.model.long {
            NoticeSeverity::Blocking
        } else {
            NoticeSeverity::Info
        };
        let stage = cx.entity().downgrade();
        let (hover, close) = (stage.clone(), stage.clone());
        let mut card = NoticeCard::new("player-jellyfin-outage", severity, Icon::HardDrives)
            .surface(NoticeSurface::Player)
            .title(i18n::tr(shown.model.copy.title_key))
            .line(i18n::tr(shown.model.copy.hint_key))
            .countdown(Some(countdown))
            .on_hover(move |hovered, _, cx| {
                let _ = hover.update(cx, |stage, cx| {
                    if let Some(shown) = stage.outage.notice.shown.as_mut() {
                        let now = Instant::now();
                        match (hovered, shown.hover_since) {
                            (true, None) => shown.hover_since = Some(now),
                            (false, Some(at)) => {
                                shown.paused += now - at;
                                shown.hover_since = None;
                            }
                            _ => {}
                        }
                    }
                    cx.notify();
                });
            })
            .on_close(move |_, _, cx| {
                let _ = close.update(cx, |stage, cx| {
                    stage.outage_notice_done();
                    cx.notify();
                });
            });
        if shown.model.long {
            card = card.primary(i18n::tr("player:jellyfinOutage.retry"), move |_, _, cx| {
                let _ = stage.update(cx, |stage, cx| {
                    stage.outage_notice_done();
                    stage.reopen_after_outage(cx);
                    cx.notify();
                });
            });
        }
        Some(
            div()
                .absolute()
                .top(head_top(window) + ROUND + px(18.0))
                .left_0()
                .right_0()
                .px(px(16.0))
                .flex()
                .justify_center()
                .child(div().w(px(416.0)).child(card))
                .into_any_element(),
        )
    }
}
