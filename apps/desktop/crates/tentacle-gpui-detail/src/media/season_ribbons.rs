//! LA SAISON EN RUBANS, bout à bout : un ruban par épisode, large comme il dure. Vu, il est allumé ; en
//! cours, un trait blanc dit où ; pas encore vu, il dort. Un clic lance l'épisode.
//!
//! Une saison de deux cents épisodes défile de côté, et seuls les rubans visibles existent : chacun est
//! une texture à lui, et le kit n'en garde que cent soixante.
use gpui::{AnyElement, Context, SharedString, div, point, prelude::*, px};
use tentacle_client::FicheCard;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{bench, route};

use super::facts::duration;
use super::geometry::{Geometry, PAD_LEFT, PAD_RIGHT};
use super::{MediaPage, strip};

const GAP: f32 = 6.0;
/// Un ruban plus étroit ne se lit plus.
const THINNEST: f32 = 44.0;
/// En dessous, le nom de l'épisode laisse sa place à son numéro ; puis la durée se tait.
const NAMED: f32 = 128.0;
const TIMED: f32 = 84.0;
const RIBBON: f32 = 74.0;
/// Ce qu'on construit hors de l'écran, de chaque côté.
const MARGIN: f32 = 200.0;

/// La largeur de chaque épisode : sa part de la durée, jamais sous `THINNEST` ; ensemble ils remplissent
/// `room` quand ils y tiennent. PUR.
pub fn widths(minutes: &[f64], room: f32) -> Vec<f32> {
    let count = minutes.len();
    if count == 0 {
        return Vec::new();
    }
    // Une durée inconnue vaut celle des autres.
    let known: Vec<f64> = minutes.iter().copied().filter(|m| *m > 0.0).collect();
    let usual = if known.is_empty() {
        1.0
    } else {
        known.iter().sum::<f64>() / known.len() as f64
    };
    let minutes: Vec<f32> = minutes
        .iter()
        .map(|m| if *m > 0.0 { *m } else { usual } as f32)
        .collect();
    let room = room - GAP * (count as f32 - 1.0);
    if room < THINNEST * count as f32 {
        return vec![THINNEST; count];
    }
    // Les plus courts prennent leur plancher, les autres se partagent le reste.
    let mut fixed = vec![false; count];
    loop {
        let left = room - THINNEST * fixed.iter().filter(|fixed| **fixed).count() as f32;
        let total: f32 = (minutes.iter().zip(&fixed))
            .filter(|(_, fixed)| !**fixed)
            .map(|(m, _)| m)
            .sum();
        let share = |rank: usize| left * minutes[rank] / total.max(f32::EPSILON);
        let short = (0..count).find(|rank| !fixed[*rank] && share(*rank) < THINNEST);
        match short {
            Some(rank) => fixed[rank] = true,
            None => {
                return (0..count)
                    .map(|rank| if fixed[rank] { THINNEST } else { share(rank) })
                    .collect();
            }
        }
    }
}

/// Le début de chaque épisode, et la longueur de la bande. PUR.
fn places(widths: &[f32]) -> (Vec<f32>, f32) {
    let mut at = 0.0;
    let starts = (widths.iter())
        .map(|width| {
            let start = at;
            at += width + GAP;
            start
        })
        .collect();
    (starts, (at - GAP).max(0.0))
}

fn episode_minutes(episodes: &[FicheCard]) -> Vec<f64> {
    episodes
        .iter()
        .map(|episode| episode.runtime_minutes.unwrap_or(0.0))
        .collect()
}

impl MediaPage {
    /// Une saison qu'on ouvre montre l'épisode où l'on en est, une fois.
    pub(crate) fn center_ribbons(&mut self, geometry: &Geometry) {
        let Some(season) = self.seasons.open_season_id().map(str::to_owned) else {
            return;
        };
        if self.seasons.centered_for.as_ref() == Some(&season) {
            return;
        }
        let Some(episodes) = self.seasons.episodes.get() else {
            return;
        };
        let room = geometry.content();
        let widths = widths(&episode_minutes(episodes), room);
        let (starts, length) = places(&widths);
        let current = (episodes.iter())
            .position(|episode| episode.progress_percent > 0.0 && !episode.watched)
            .or_else(|| episodes.iter().position(|episode| !episode.watched))
            .unwrap_or(0);
        let wanted = starts.get(current).map_or(0.0, |start| start - room / 3.0);
        let offset = wanted.clamp(0.0, (length - room).max(0.0));
        self.seasons.ribbons.scroll.set_offset(point(px(-offset), px(0.0)));
        self.seasons.centered_for = Some(season);
    }
}

fn ribbon(episode: &FicheCard, (left, width): (f32, f32)) -> AnyElement {
    let p = theme::palette();
    let number = episode.index_number.map(|number| format!("{number}"));
    let minutes = episode.runtime_minutes.filter(|minutes| *minutes > 0.0).map(duration);
    let name = match &number {
        Some(number) => format!("{number}. {}", episode.name),
        None => episode.name.clone(),
    };
    let named = width >= NAMED;
    let label = if named {
        name.clone()
    } else {
        number.unwrap_or_else(|| "·".to_owned())
    };
    let whole = (minutes.iter()).fold(name, |name, minutes| format!("{name} ({minutes})"));
    let progress = match (episode.watched, episode.progress_percent) {
        (true, _) => None,
        (false, part) => Some((part / 100.0) as f32),
    };
    let mut colors = Ribbon::new(RibbonSource::new(&episode.id, episode.image_url.as_deref())).look(RibbonLook::Full);
    if let Some(progress) = progress {
        colors = colors.progress(progress);
    }
    let (id, target) = (
        SharedString::from(format!("detail.ribbon.{}", episode.id)),
        format!("/watch/{}", episode.id),
    );
    div()
        .id(id.clone())
        .children(bench::probe(id))
        .absolute()
        .left(px(left))
        .top(px(4.0))
        .w(px(width))
        .cursor_pointer()
        .hover(|style| style.opacity(0.86))
        .tooltip(tip(whole))
        .child(colors)
        .child(
            div()
                .mt(px(8.0))
                .pr(px(12.0))
                .flex()
                .gap(px(8.0))
                .text_size(px(13.5))
                .line_height(px(20.0))
                .child(
                    // Son nom pousse la durée au bout du ruban ; un numéro seul la garde près de lui, loin du suivant.
                    div()
                        .map(|label| {
                            if named {
                                label.flex_1().min_w_0().truncate()
                            } else {
                                label.flex_none()
                            }
                        })
                        .font_weight(WEIGHT_BOLD)
                        .text_color(p.text_primary)
                        .child(label),
                )
                .children(
                    minutes
                        .filter(|_| width >= TIMED)
                        .map(|minutes| div().flex_none().text_color(p.text_tertiary).child(minutes)),
                ),
        )
        .on_click(move |_, _, cx| route::navigate(target.as_str(), cx))
        .into_any_element()
}

/// La bande de la saison ouverte ; rien tant que ses épisodes ne sont pas là.
pub fn band(page: &MediaPage, geometry: &Geometry, cx: &mut Context<MediaPage>) -> Option<AnyElement> {
    let episodes = page.seasons.episodes.get().filter(|episodes| !episodes.is_empty())?;
    let room = geometry.content();
    let widths = widths(&episode_minutes(episodes), room);
    let (starts, length) = places(&widths);
    // La page défilée au-delà : la bande garde sa place, sans construire ses rubans.
    let passed = (page.seasons.list_top.get()).is_some_and(|top| top + f32::from(page.scroll.offset().y) < -MARGIN);
    let scrolled = -f32::from(page.seasons.ribbons.scroll.offset().x);
    let (from, to) = (scrolled - PAD_LEFT - MARGIN, scrolled + geometry.width + MARGIN);
    let shown = (episodes.iter().zip(starts.into_iter().zip(widths)))
        .filter(|(_, (left, width))| !passed && left + width >= from && *left <= to)
        .map(|(episode, place)| ribbon(episode, place));
    let track = div()
        .id("detail-ribbons")
        .flex()
        .pl(px(PAD_LEFT))
        .pr(px(PAD_RIGHT))
        .horizontal_track()
        .track_scroll(&page.seasons.ribbons.scroll)
        .child(
            div()
                .relative()
                .flex_none()
                .w(px(length))
                .h(px(RIBBON + 8.0 + 28.0))
                // Portée par la page, la bande se reconstruit avant de revenir à l'écran, et quand elle en sort.
                .child(tentacle_gpui_kit::carry::watch(MARGIN))
                .children(shown),
        );
    Some(strip::wire("detail.ribbons", track, MediaPage::RIBBONS_STRIP, page, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_season_fills_the_page_and_each_episode_keeps_its_share() {
        let three = widths(&[1.5, 2.4, 2.5], 1140.0);
        assert!((three.iter().sum::<f32>() - (1140.0 - 2.0 * GAP)).abs() < 0.1);
        assert!(three[0] < three[1] && three[1] < three[2]);
        assert_eq!(widths(&[24.0], 1140.0), vec![1140.0]);
        assert!(widths(&[], 1140.0).is_empty());
    }

    #[test]
    fn a_short_one_keeps_a_readable_ribbon_and_two_hundred_scroll() {
        let odd = widths(&[1.0, 120.0, 0.0], 1140.0);
        assert_eq!(odd[0], THINNEST);
        assert!((odd.iter().sum::<f32>() - (1140.0 - 2.0 * GAP)).abs() < 0.1);
        let many = widths(&[24.0; 200], 1140.0);
        assert!(many.iter().all(|width| *width == THINNEST));
        assert!(places(&many).1 > 9_000.0);
    }
}
