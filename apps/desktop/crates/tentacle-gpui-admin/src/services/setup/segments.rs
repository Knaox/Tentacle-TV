//! « Détection des passages » (`SegmentDetectionSection.tsx` + `SegmentPluginsRepair.tsx`) : les trois
//! greffons que Tentacle installe et règle (Intro Skipper, TheIntroDB, SkipMe.db), chacun avec son
//! état sur le Jellyfin connecté (lu dans les réglages recommandés, par son dépôt), puis « Installer /
//! réparer » (`/api/admin/jellyfin/segment-plugins` : `POST` lance, `GET` suit toutes les 1,5 s ; à
//! la fin les réglages se relisent) — derrière la capacité `admin.segmentPlugins`, sans elle la phrase
//! d'avant —, et « Comment ça marche ».
use std::time::Duration;

use gpui::{
    App, Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use serde_json::json;
use tentacle_client::{AdminButtonStatus, AdminCallMethod};
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use super::run::{PLUGINS, offers_restart_anyway, read_run};
use super::{SetupSection, call, load};
use crate::kit::{self, Tone};
use crate::sessions::pills::{PillTone, action_pill};

const PATH: &str = "/api/admin/jellyfin/segment-plugins";
const RUN_FOLLOW_EVERY: Duration = Duration::from_millis(1_500);

fn small(text: String, color: gpui::Rgba) -> Div {
    div()
        .text_size(px(12.0))
        .line_height(px(19.5))
        .text_color(color)
        .child(text)
}

impl SetupSection {
    /// La page sait si le serveur a « Installer / réparer » : le passage en cours se lit alors.
    pub fn set_segment_plugins(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.segment_plugins == Some(on) {
            return;
        }
        self.segment_plugins = Some(on);
        if on {
            self.read_run(cx);
        }
        cx.notify();
    }

    /// « Revérifier » de la page : les réglages et le passage se relisent.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.report.reload(cx, |section| &mut section.report, load);
        if self.segment_plugins == Some(true) && self._run_follow.is_none() {
            self.read_run(cx);
        }
        cx.notify();
    }

    fn read_run(&mut self, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        self._run_follow = Some(cx.spawn(async move |section, cx| {
            let answer = call(&client, AdminCallMethod::Get, PATH, None).await;
            let _ = section.update(cx, |section, cx| {
                section._run_follow = None;
                let was_running = section.run.as_ref().is_some_and(|run| run.running);
                if let Some(run) = answer.ok().as_ref().and_then(read_run) {
                    // Il vient de finir : les greffons et le tableau de bord relisent l'état réel.
                    if was_running && !run.running {
                        section.report.reload(cx, |section| &mut section.report, load);
                    }
                    section.run = Some(run);
                }
                section.follow_run(cx);
                cx.notify();
            });
        }));
    }

    fn follow_run(&mut self, cx: &mut Context<Self>) {
        if !self.run.as_ref().is_some_and(|run| run.running) || self._run_follow.is_some() {
            return;
        }
        self._run_follow = Some(cx.spawn(async move |section, cx| {
            cx.background_executor().timer(RUN_FOLLOW_EVERY).await;
            let _ = section.update(cx, |section, cx| {
                section._run_follow = None;
                section.read_run(cx);
            });
        }));
    }

    fn start_run(&mut self, restart_while_playing: bool, cx: &mut Context<Self>) {
        if self.run_starting || self.run.as_ref().is_some_and(|run| run.running) {
            return;
        }
        self.run_starting = true;
        self.run_failed = false;
        let body = if restart_while_playing {
            json!({ "restartWhilePlaying": true })
        } else {
            json!({})
        };
        let client = engine::client(cx);
        cx.spawn(async move |section, cx| {
            let answer = call(&client, AdminCallMethod::Post, PATH, Some(body)).await;
            let _ = section.update(cx, |section, cx| {
                section.run_starting = false;
                match answer.ok().as_ref().and_then(read_run) {
                    Some(run) => {
                        section.run = Some(run);
                        section.follow_run(cx);
                    }
                    None => section.run_failed = true,
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn plugin_cards(&self) -> Div {
        let p = theme::palette();
        let states: Vec<(String, String)> = self
            .report()
            .and_then(|report| report.checks.iter().find(|check| check.id == "segmentsProvider"))
            .and_then(|check| check.plugins.clone())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|plugin| Some((plugin.homepage?, plugin.state)))
            .collect();
        let mut grid = div().grid().grid_cols(3).gap(px(8.0));
        for (index, (key, url)) in PLUGINS.into_iter().enumerate() {
            let state = states
                .iter()
                .find(|(home, _)| home == url)
                .map(|(_, state)| state.as_str());
            let pill = state.map(|state| {
                let (tone, word) = match state {
                    "active" => (Tone::Success, "pluginActive"),
                    "restart" => (Tone::Warning, "pluginRestart"),
                    "disabled" => (Tone::Neutral, "pluginDisabled"),
                    _ => (Tone::Neutral, "pluginMissing"),
                };
                kit::pill(tone, t!(&format!("adminJellyfin:{word}")), true)
            });
            grid = grid.child(
                div()
                    .id(("segment-plugin", index))
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .rounded(theme::RADIUS_XL)
                    .bg(p.surface_2)
                    .px(px(12.0))
                    .py(px(10.0))
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::palette().surface_3))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text_primary)
                                    .child(t!(&format!("segmentPlugins:plugin_{key}")))
                                    .children(pill),
                            )
                            .child(small(t!(&format!("segmentPlugins:role_{key}")), p.text_tertiary).mt(px(2.0))),
                    )
                    .child(icon(Icon::ArrowSquareOut, px(14.0), p.text_quaternary).mt(px(4.0)))
                    .on_click(move |_, _, cx: &mut App| cx.open_url(url)),
            );
        }
        grid
    }

    fn repair(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let busy = self.run_starting || self.run.as_ref().is_some_and(|run| run.running);
        let restart = offers_restart_anyway(self.run.as_ref()) && !busy;
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(action_pill(
                        "segment-repair",
                        Some(Icon::Gear),
                        t!(if busy {
                            "segmentPlugins:running"
                        } else {
                            "segmentPlugins:repair"
                        }),
                        PillTone::Brand,
                        if busy {
                            AdminButtonStatus::Busy
                        } else {
                            AdminButtonStatus::Idle
                        },
                        true,
                        (None, None, None),
                        cx.listener(|section, _, _, cx| section.start_run(false, cx)),
                    ))
                    .when(restart, |row| {
                        row.child(action_pill(
                            "segment-restart",
                            Some(Icon::ArrowClockwiseBold),
                            t!("segmentPlugins:restartAnyway"),
                            PillTone::Neutral,
                            AdminButtonStatus::Idle,
                            true,
                            (None, None, None),
                            cx.listener(|section, _, _, cx| section.start_run(true, cx)),
                        ))
                    }),
            )
            .when(restart, |block| {
                block.child(small(t!("segmentPlugins:restartAnywayHint"), p.text_tertiary))
            })
            .when(self.run_failed, |block| {
                block.child(small(t!("segmentPlugins:requestError"), p.status_error_fg))
            })
            .children(self.run_view())
    }

    pub(super) fn segments_panel(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let repair = self.segment_plugins == Some(true);
        let open = self.learn_more;
        let body = div()
            .child(crate::form::eyebrow(t!("adminServices:segmentsPlugins")).mb(px(8.0)))
            .child(self.plugin_cards())
            .child(div().mt(px(12.0)).child(if repair {
                self.repair(cx)
            } else {
                small(t!("adminServices:segmentsStackHelp"), p.text_tertiary)
            }))
            .child(
                div()
                    .id("segments-learn-more")
                    .mt(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .py(px(6.0))
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.accent)
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.8))
                    .child(t!("adminServices:segmentsLearnMore"))
                    .child(icon(
                        if open { Icon::CaretUp } else { Icon::CaretDown },
                        px(14.0),
                        p.accent,
                    ))
                    .on_click(cx.listener(|section, _, _, cx| {
                        section.learn_more = !section.learn_more;
                        cx.notify();
                    })),
            )
            .when(open, |body| {
                body.when(repair, |body| {
                    body.child(small(t!("adminServices:segmentsScanHelp"), p.text_tertiary).mt(px(8.0)))
                })
                .child(small(t!("adminServices:segmentsFrameNote"), p.text_tertiary).mt(px(8.0)))
            });
        crate::form::scoped_section(
            t!("adminServices:segmentsTitle"),
            Some(t!("adminServices:segmentsDescription")),
            Vec::new(),
            body,
        )
    }
}
