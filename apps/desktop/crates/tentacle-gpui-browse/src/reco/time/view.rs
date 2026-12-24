//! LE DESSIN de « Combien de temps avez-vous ? » : le temps en grand, sa glissière, l'heure de fin et le nombre
//! de titres possibles ; dessous, les affiches du plus court au plus long, allumées tant qu'elles tiennent.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{AnyElement, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px, size};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::components::{Range, panel, tip};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, TextScaleExt, TitleSize, WEIGHT_650};
use tentacle_gpui_kit::{arrival, bench, device, page, rail, route, t};

use super::TimeBudget;
use super::pick::{Pick, ends, fitting, longest};

/// La plus petite affiche, et les écarts (`minmax(104px, 1fr)`, 22 sur 14).
const NARROWEST: f32 = 104.0;
const GAP: (f32, f32) = (14.0, 22.0);
/// Les rangées montrées au plus.
const ROWS: usize = 3;
/// La lumière d'une affiche qui ne tient pas, et le temps qu'elle met à changer.
const DIM: f32 = 0.16;
const FADE: Duration = Duration::from_millis(250);

/// Les secondes de l'horloge de l'appareil, dans son fuseau.
pub(super) fn now_seconds() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    since.as_secs() as i64 + i64::from(device::tz_offset_minutes()) * 60
}

/// « 1 h 40 », « 45 min ».
fn duration(minutes: i64) -> String {
    match minutes / 60 {
        0 => t!("mueDiscover:minutes", count = minutes),
        hours => t!(
            "mueDiscover:hours",
            hours = hours,
            minutes = format!("{:02}", minutes % 60)
        ),
    }
}

/// `(colonnes, largeur d'une affiche)`. PUR.
fn columns(width: f32) -> (usize, f32) {
    let count = (((width + GAP.0) / (NARROWEST + GAP.0)).floor() as usize).max(1);
    // En points entiers : l'arrondi de la mise en page ne renvoie pas la dernière à la ligne.
    (count, ((width - GAP.0 * (count - 1) as f32) / count as f32).floor())
}

impl TimeBudget {
    /// La lumière de cette affiche, en route vers la sienne.
    fn light(&mut self, pick: &Pick, window: &mut Window) -> f32 {
        let target = if pick.minutes as f32 <= self.minutes { 1.0 } else { DIM };
        let light = self.lit.entry(pick.id.clone()).or_insert_with(|| Tween::at(target));
        if device::reduced_motion() {
            light.snap(target);
        } else {
            light.go(target, FADE, theme::ease_out());
        }
        if light.is_running() {
            window.request_animation_frame();
        }
        light.value(theme::ease_out())
    }

    fn poster(&mut self, pick: &Pick, width: f32, window: &mut Window) -> AnyElement {
        let p = theme::palette();
        let height = width * 1.5;
        let light = self.light(pick, window);
        let name = SharedString::from(format!("reco.time.{}", pick.id));
        let address = format!("/media/{}", pick.id);
        let time = duration(pick.minutes);
        let label = if pick.started {
            t!("mueDiscover:timeLeft", time = time)
        } else {
            time
        };
        div()
            .id(name.clone())
            .relative()
            .children(bench::probe(name))
            .w(px(width))
            .opacity(light)
            .cursor_pointer()
            .tooltip(tip(pick.name.clone()))
            .on_click(move |_, _, cx| route::navigate(address.as_str(), cx))
            .child(
                div()
                    .relative()
                    .w(px(width))
                    .h(px(height))
                    .rounded(px(8.0))
                    .bg(p.surface_2)
                    .child(arrival::source(&pick.id, px(8.0)))
                    // Son nom, que l'affiche recouvre : un film qui n'en a pas n'est jamais une case muette.
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .p(px(8.0))
                            .overflow_hidden()
                            .text_size(px(13.0))
                            .line_height(px(17.0))
                            .font_weight(WEIGHT_650)
                            .text_color(p.text_secondary)
                            .child(pick.name.clone()),
                    )
                    .child(
                        ImageBox::new(
                            SharedString::from(format!("reco-time-{}", pick.id)),
                            pick.poster.clone(),
                        )
                        .placeholder(Placeholder::None)
                        .display_size(size(px(width), px(height)))
                        .rounded(px(8.0)),
                    ),
            )
            .child(
                div()
                    .mt(px(7.0))
                    .truncate()
                    .text_size(px(12.5))
                    .line_height(px(18.0))
                    .text_color(if pick.started { p.accent } else { p.text_tertiary })
                    .child(label),
            )
            .into_any_element()
    }

    /// Le temps, la glissière, ce qui en sort.
    fn controls(&self, shown: &[Pick], cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = theme::palette();
        let top = longest(shown);
        let minutes = self.minutes.min(top);
        let count = fitting(shown, minutes as i64);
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
                    .text_scale(big)
                    .text_color(p.text_primary)
                    .child(duration(minutes as i64)),
            )
            .child(
                div().flex_1().min_w_0().child(
                    Range::new("reco.time.range", minutes, 5.0..=top)
                        .step(5.0)
                        .on_change(move |minutes, _, cx| {
                            let _ = change.update(cx, |time, cx| time.set(minutes, cx));
                        })
                        // Le temps réglé, pas celui que la glissière avait à son dernier dessin : un clic bref
                        // appuie et relâche dans la même image.
                        .on_commit(move |_, _, cx| {
                            let _ = commit.update(cx, |time, cx| time.keep(cx));
                        }),
                ),
            )
            .child(
                div()
                    .w(px(150.0))
                    .flex_none()
                    .text_right()
                    .text_size(px(14.5))
                    .line_height(px(22.0))
                    .child(
                        div()
                            .text_color(p.text_primary)
                            .font_weight(WEIGHT_650)
                            .child(t!("mueDiscover:timeEnd", time = time)),
                    )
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
        let shown: Vec<Pick> = self.picks.iter().take(columns * ROWS).cloned().collect();
        let controls = self.controls(&shown, cx);
        let posters: Vec<AnyElement> = shown.iter().map(|pick| self.poster(pick, width, window)).collect();
        let title = SharedString::from(t!("mueDiscover:timeTitle"));
        let hint = Some(SharedString::from(t!("mueDiscover:timeHint")));
        div()
            .relative()
            .children(bench::probe("reco.time"))
            .mb(px(rail::ROW_FOOT + rail::TRACK_FOOT))
            .child(rail::row_header_animated("reco-time", title, hint, None, window, cx).mb(px(18.0)))
            .child(
                div().pl(page::PAD_LEFT).pr(page::PAD_RIGHT).child(controls).child(
                    div()
                        .mt(px(22.0))
                        .flex()
                        .flex_wrap()
                        .gap_x(px(GAP.0))
                        .gap_y(px(GAP.1))
                        .children(posters),
                ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn nine_posters_in_the_reference_window() {
        let (count, width) = columns(1140.0);
        assert_eq!(count, 9);
        assert_eq!(width, 114.0);
    }
}
