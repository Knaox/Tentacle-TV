//! Les AVIS du lecteur, dits à l'hôte commun (`kit::notice`) : la panne de Jellyfin, la qualité réduite. Leur temps
//! bat ici, un dixième de seconde à la fois, tant que l'un d'eux est là ; jamais au repos.
use std::time::Instant;

use gpui::{App, Context, Window};
use tentacle_gpui_kit::notice::{self, Clock, Notice, Stage, TICK};

use super::{PlayerStage, stage};

/// Pose la source : ce que le lecteur a à dire, seulement sur sa scène (en image dans l'image, rien).
pub(super) fn install(cx: &mut App) {
    notice::source(cx, |place, _, cx| {
        if place != Stage::Film {
            return Vec::new();
        }
        stage(cx).update(cx, |stage, cx| {
            if stage.playing.is_none() {
                return Vec::new();
            }
            (stage.outage_notice(cx).into_iter())
                .chain(stage.quality_notice(cx))
                .collect()
        })
    });
}

/// Un geste d'un avis, joué sur la scène ; l'hôte se redessine.
pub(super) fn act(
    cx: &Context<PlayerStage>,
    run: impl Fn(&mut PlayerStage, &mut Context<PlayerStage>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let stage = cx.entity().downgrade();
    move |_, cx| {
        stage.update(cx, |stage, cx| run(stage, cx)).ok();
        notice::changed(cx);
    }
}

/// Son compte à rebours, suspendu tant qu'on le survole.
pub(super) fn timed(
    notice: Notice,
    clock: &Clock,
    cx: &Context<PlayerStage>,
    find: fn(&mut PlayerStage) -> Option<&mut Clock>,
) -> Notice {
    let stage = cx.entity().downgrade();
    notice
        .countdown(clock.left(Instant::now()), clock.runs())
        .hover(move |hovered, cx| {
            stage
                .update(cx, |stage, _| {
                    if let Some(clock) = find(stage) {
                        clock.hold(hovered, Instant::now());
                    }
                })
                .ok();
        })
}

impl PlayerStage {
    /// Bat la mesure tant qu'un avis court ; un avis échu s'en va.
    pub(super) fn tick_notices(&mut self, cx: &mut Context<Self>) {
        notice::changed(cx);
        self.notice_tick = Some(cx.spawn(async move |stage, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let running = stage.update(cx, |stage, cx| {
                    let now = Instant::now();
                    if stage.outage.notice.clock().is_some_and(|clock| clock.over(now)) {
                        stage.outage.notice.finish();
                    }
                    if stage.quality.clock().is_some_and(|clock| clock.over(now)) {
                        stage.quality.finish();
                    }
                    notice::changed(cx);
                    stage.outage.notice.clock().is_some() || stage.quality.clock().is_some()
                });
                if !running.unwrap_or(false) {
                    break;
                }
            }
        }));
    }
}
