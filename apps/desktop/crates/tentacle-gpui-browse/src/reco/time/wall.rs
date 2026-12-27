//! LES AFFICHES de « Combien de temps avez-vous ? » : du plus court au plus long, allumées tant qu'elles tiennent
//! dans le temps choisi. Trois rangées à la fois ; elles glissent avec lui, jusqu'aux films les plus longs.
use std::time::Duration;

use gpui::{AnyElement, Div, SharedString, Window, div, prelude::*, px, size};
use tentacle_client::time_budget::pick::{Pick, fitting};
use tentacle_client::time_budget::scale::{endless, first_row};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{arrival, bench, device, route, t};

use super::TimeBudget;
use super::view::duration;

/// La plus petite affiche, et les écarts (`minmax(104px, 1fr)`, 22 sur 14).
const NARROWEST: f32 = 104.0;
const GAP: (f32, f32) = (14.0, 22.0);
/// Les rangées montrées au plus.
const ROWS: usize = 3;
/// La lumière d'une affiche qui ne tient pas, et le temps qu'elle met à changer.
const DIM: f32 = 0.16;
const FADE: Duration = Duration::from_millis(250);
/// Une rangée qui glisse.
const SLIDE: Duration = Duration::from_millis(380);
/// Sous une affiche : l'écart et son temps.
const FOOT: f32 = 7.0 + 18.0;

/// `(colonnes, largeur d'une affiche)`. PUR.
pub(super) fn columns(width: f32) -> (usize, f32) {
    let count = (((width + GAP.0) / (NARROWEST + GAP.0)).floor() as usize).max(1);
    // En points entiers : l'arrondi de la mise en page ne renvoie pas la dernière à la ligne.
    (count, ((width - GAP.0 * (count - 1) as f32) / count as f32).floor())
}

/// Le film ; d'un épisode, sa série et son numéro.
fn named(pick: &Pick) -> String {
    match pick.episode {
        Some((season, episode)) => format!(
            "{}, {}",
            pick.name,
            t!("mue:scene.episode", season = season, episode = episode)
        ),
        None => pick.name.clone(),
    }
}

impl TimeBudget {
    /// La lumière de cette affiche, en route vers la sienne.
    fn light(&mut self, pick: &Pick, window: &mut Window) -> f32 {
        // Au bout, tout tient, un film de quatre heures aussi.
        let fits = endless(self.minutes) || pick.minutes as f32 <= self.minutes;
        let target = if fits { 1.0 } else { DIM };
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
            .tooltip(tip(named(pick)))
            .on_click(move |_, _, cx| route::navigate(address.as_str(), cx))
            .child(
                div()
                    .relative()
                    .w(px(width))
                    .h(px(height))
                    .rounded(px(8.0))
                    .bg(p.surface_2)
                    .child(arrival::source(&pick.id, px(8.0)))
                    // Un film sans affiche n'est jamais une case muette. (Dessous une affiche éteinte, le nom se verrait.)
                    .children(pick.poster.is_none().then(|| {
                        div()
                            .absolute()
                            .inset_0()
                            .p(px(8.0))
                            .overflow_hidden()
                            .text_size(px(13.0))
                            .line_height(px(17.0))
                            .font_weight(WEIGHT_650)
                            .text_color(p.text_secondary)
                            .child(named(pick))
                    }))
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

    /// Combien de titres tiennent dans le temps choisi.
    pub(super) fn possible(&self) -> usize {
        if endless(self.minutes) {
            self.picks.len()
        } else {
            fitting(&self.picks, self.minutes as i64)
        }
    }

    /// Les affiches, trois rangées à la fois.
    pub(super) fn wall(&mut self, columns: usize, width: f32, window: &mut Window) -> Div {
        let picks = self.picks.clone();
        let count = self.possible();
        let target = first_row(count, picks.len(), columns, ROWS) as f32;
        let row = self.row.get_or_insert_with(|| Tween::at(target));
        if device::reduced_motion() {
            row.snap(target);
        } else {
            row.go(target, SLIDE, theme::ease_out());
        }
        if row.is_running() {
            window.request_animation_frame();
        }
        let first = row.value(theme::ease_out());
        let stride = width * 1.5 + FOOT + GAP.1;
        let rows = picks.len().div_ceil(columns);
        let height = stride * rows.min(ROWS) as f32 - GAP.1;
        // Seules celles que le cadre laisse voir se dessinent.
        let seen = first.floor() as usize..((first.ceil() as usize) + ROWS).min(rows);
        let lines: Vec<Div> = seen
            .map(|at| {
                let line = &picks[at * columns..((at + 1) * columns).min(picks.len())];
                let posters: Vec<AnyElement> = line.iter().map(|pick| self.poster(pick, width, window)).collect();
                div()
                    .absolute()
                    .left_0()
                    .top(px((at as f32 - first) * stride))
                    .flex()
                    .gap(px(GAP.0))
                    .children(posters)
            })
            .collect();
        div()
            .relative()
            .children(bench::probe("reco.time.wall"))
            .w_full()
            .h(px(height))
            .overflow_hidden()
            .children(lines)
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
