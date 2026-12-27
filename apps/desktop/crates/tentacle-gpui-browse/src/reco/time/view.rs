//! LE DESSIN de « Combien de temps avez-vous ? » : le temps en grand, sa glissière et ses repères, l'heure de fin et
//! le nombre de titres possibles ; dessous, les affiches (`wall`).
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px, relative};
use tentacle_client::time_budget::pick::ends;
use tentacle_client::time_budget::scale::{self, MARKS, TOP, endless, minutes_at, stop_of};
use tentacle_gpui_kit::components::{Range, panel};
use tentacle_gpui_kit::theme::{self, TextScaleExt, TitleSize, WEIGHT_650};
use tentacle_gpui_kit::{bench, device, page, rail, t};

use super::TimeBudget;
use super::wall::columns;

/// En deçà, la piste n'a la place que de trois repères.
const NARROW: f32 = 420.0;

/// Les secondes de l'horloge de l'appareil, dans son fuseau.
pub(super) fn now_seconds() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    since.as_secs() as i64 + i64::from(device::tz_offset_minutes()) * 60
}

/// « 1 h 40 », « 45 min ».
pub(super) fn duration(minutes: i64) -> String {
    match minutes / 60 {
        0 => t!("mueDiscover:minutes", count = minutes),
        hours => t!(
            "mueDiscover:hours",
            hours = hours,
            minutes = format!("{:02}", minutes % 60)
        ),
    }
}

/// Un repère sous la piste : « 30 min », « 1 h », « 1 h 30 ».
fn mark(minutes: i64) -> String {
    if minutes >= 60 && minutes % 60 == 0 {
        t!("mueDiscover:hour", hours = minutes / 60)
    } else {
        duration(minutes)
    }
}

/// Les repères de la piste, à leur place ; ceux que le temps choisi a passés s'éclairent.
fn marks(minutes: i64, width: f32) -> impl IntoElement {
    const WIDTH: f32 = 64.0;
    let p = theme::palette();
    let kept = move |at: &i64| width >= NARROW || matches!(*at, 60 | 120 | TOP);
    div()
        .relative()
        .h(px(18.0))
        .mt(px(6.0))
        .text_size(px(12.0))
        .line_height(px(18.0))
        .whitespace_nowrap()
        .children(MARKS.into_iter().filter(kept).map(move |at| {
            let ink = if at <= minutes {
                p.text_secondary
            } else {
                p.text_tertiary
            };
            let label = div().absolute().w(px(WIDTH)).text_color(ink);
            if at == TOP {
                // Le bout ne dépasse pas la piste.
                label.right_0().text_right().child(format!("{} +", duration(at)))
            } else {
                label
                    .left(relative(scale::share_of(at)))
                    .ml(px(-WIDTH / 2.0))
                    .text_center()
                    .child(mark(at))
            }
        }))
}

impl TimeBudget {
    /// Le temps, la glissière, ce qui en sort.
    fn controls(&self, room: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = theme::palette();
        let (minutes, all) = (self.minutes, endless(self.minutes));
        let count = self.possible();
        // Le panneau, ses marges, ses écarts et ses deux côtés.
        let track = room - 2.0 * 28.0 - 2.0 * 28.0 - 170.0 - 150.0;
        let (hour, minute) = ends(now_seconds() / 60, minutes as i64);
        let time = t!("mueDiscover:hours", hours = hour, minutes = format!("{minute:02}"));
        let scale = theme::title_at(TitleSize::D3, px(0.0));
        let big = theme::TextScale {
            size: px(44.0),
            line_height: px(48.0),
            ..scale
        };
        let (change, commit) = (cx.entity().downgrade(), cx.entity().downgrade());
        panel()
            .relative()
            .children(bench::probe("reco.time.panel"))
            .flex()
            .items_center()
            .gap(px(28.0))
            .px(px(28.0))
            .py(px(24.0))
            .child(
                div()
                    .w(px(170.0))
                    .flex_none()
                    .whitespace_nowrap()
                    .flex()
                    .items_end()
                    .gap(px(9.0))
                    .child(
                        div()
                            .text_scale(big)
                            .text_color(p.text_primary)
                            .child(duration(minutes as i64)),
                    )
                    .children(all.then(|| {
                        div()
                            .pb(px(5.0))
                            .text_size(px(17.0))
                            .line_height(px(24.0))
                            .font_weight(WEIGHT_650)
                            .text_color(p.accent)
                            .child(t!("mueDiscover:timeMore"))
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .mt(px(10.0))
                    .child(
                        // La glissière compte en CRANS (`scale`), pas en minutes.
                        Range::new(
                            "reco.time.range",
                            stop_of(minutes) as f32,
                            0.0..=stop_of(TOP as f32) as f32,
                        )
                        .step(1.0)
                        .on_change(move |stop, _, cx| {
                            let minutes = minutes_at(stop.round() as usize) as f32;
                            let _ = change.update(cx, |time, cx| time.set(minutes, cx));
                        })
                        // Le temps réglé, pas celui que la glissière avait à son dernier dessin : un clic bref
                        // appuie et relâche dans la même image.
                        .on_commit(move |_, _, cx| {
                            let _ = commit.update(cx, |time, cx| time.keep(cx));
                        }),
                    )
                    .child(marks(minutes as i64, track)),
            )
            .child(
                div()
                    .w(px(150.0))
                    .flex_none()
                    .text_right()
                    .text_size(px(14.5))
                    .line_height(px(22.0))
                    .child(div().text_color(p.text_primary).font_weight(WEIGHT_650).child(if all {
                        t!("mueDiscover:timeWhole")
                    } else {
                        t!("mueDiscover:timeEnd", time = time)
                    }))
                    .child(div().text_color(p.text_tertiary).child(match count {
                        0 => t!("mueDiscover:timeNone"),
                        count => t!("mueDiscover:timeCount", count = count),
                    })),
            )
    }
}

impl Render for TimeBudget {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync(cx);
        // Rien à proposer (encore) : la section ne tient aucune place, la page ne montre pas un cadre vide.
        if self.picks.is_empty() {
            return div().into_any_element();
        }
        self.tick(cx);
        let room = f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT);
        let (columns, width) = columns(room);
        let controls = self.controls(room, cx);
        let posters = self.wall(columns, width, window);
        let title = SharedString::from(t!("mueDiscover:timeTitle"));
        let hint = Some(SharedString::from(t!("mueDiscover:timeHint")));
        div()
            .relative()
            .children(bench::probe("reco.time"))
            .mb(px(rail::ROW_FOOT + rail::TRACK_FOOT))
            .child(rail::row_header_animated("reco-time", title, hint, None, window, cx).mb(px(18.0)))
            .child(
                div()
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT)
                    .child(controls)
                    .child(posters.mt(px(22.0))),
            )
            .into_any_element()
    }
}
