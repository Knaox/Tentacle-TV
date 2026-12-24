//! LES ÉPISODES de la saison ouverte, en grandes lignes, et leurs trois états : l'attente à la FORME d'un
//! épisode, le refus, la saison vide.
//!
//! Une saison de deux cents épisodes ne construit que les lignes proches de l'écran : elles ont toutes la
//! même hauteur, des cales tiennent la place des autres.
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{Context, Div, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::components::skeleton;
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{i18n, theme};

use super::MediaPage;
use super::episodes::{Shape, row};
use super::geometry::Geometry;

/// Les lignes construites hors de l'écran, de chaque côté.
const MARGIN: usize = 3;
/// L'approche d'une image (`images::approach`) : une ligne doit exister quand la sienne se demande.
const APPROACH: f32 = 400.0;

/// Où commence la liste dans le contenu de la page (relevé à sa peinture).
pub type ListTop = Rc<Cell<Option<f32>>>;

/// Les lignes à construire : `top`, le haut de la liste par rapport à la fenêtre. PUR.
pub fn window_of(count: usize, row: f32, top: f32, height: f32) -> Range<usize> {
    let first = ((-top / row).floor().max(0.0) as usize).saturating_sub(MARGIN);
    let last = ((height - top) / row).ceil().max(0.0) as usize + MARGIN;
    first.min(count)..last.min(count).max(first.min(count))
}

/// Portée avec sa page, une liste de `window_of` se reconstruit avant d'avoir usé ses lignes d'avance : elles couvrent
/// l'écran, et l'approche de leurs images, sur cette course.
pub fn bound_course(row: f32, window: &mut Window) {
    let course = (MARGIN as f32 * row - APPROACH).max(0.0);
    window.limit_carry(px(-1.0e6)..px(1.0e6), px(-course)..px(course));
}

fn note(text: String) -> Div {
    div()
        .py(px(14.0))
        .text_size(px(15.0))
        .text_color(theme::palette().text_secondary)
        .child(text)
}

pub fn list(
    page: &MediaPage,
    current: Option<&str>,
    geometry: &Geometry,
    window: &Window,
    cx: &mut Context<MediaPage>,
) -> Div {
    let shape = Shape::of(geometry);
    let (width, height) = shape.thumb;
    let episodes = match page.seasons.episodes.state() {
        Loadable::Loading => {
            return div().children((0..3usize).map(|index| {
                div()
                    .h(px(shape.row))
                    .flex()
                    .items_center()
                    .gap(px(26.0))
                    .child(skeleton(("episode-skeleton", index), px(width), px(height), px(13.0)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(skeleton(
                                ("episode-skeleton-title", index),
                                px(260.0),
                                px(38.0),
                                theme::RADIUS_SM,
                            ))
                            .child(skeleton(
                                ("episode-skeleton-text", index),
                                px(420.0),
                                px(14.0),
                                theme::RADIUS_SM,
                            )),
                    )
            }));
        }
        Loadable::Failed(_) => return note(i18n::tr("common:error")),
        Loadable::Ready(episodes) if episodes.is_empty() => return note(i18n::tr("player:noEpisodes")),
        Loadable::Ready(episodes) => episodes,
    };
    let scrolled = f32::from(page.scroll.offset().y);
    let top = page.seasons.list_top.get();
    // Pas encore relevée : la liste est sous la scène, ses premières lignes suffisent.
    let shown = match top {
        Some(top) => window_of(episodes.len(), shape.row, top + scrolled, geometry.window_height),
        None => 0..episodes.len().min(2 * MARGIN),
    };
    let probe = {
        let (place, view, row) = (page.seasons.list_top.clone(), cx.weak_entity(), shape.row);
        canvas(
            move |bounds, window, cx| {
                bound_course(row, window);
                let at = f32::from(bounds.top()) - scrolled;
                if place.get().is_none_or(|known| (known - at).abs() > 1.0) {
                    place.set(Some(at));
                    view.update(cx, |_, cx| cx.notify()).ok();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .size_full()
    };
    let rows = shown.clone().map(|index| {
        let episode = &episodes[index];
        // En mode sélection, la ligne porte sa case.
        let selected = (page.seasons.selection.as_ref()).map(|selection| selection.contains(&episode.id));
        let device = (
            page.device_file(&episode.id, cx),
            page.device_in_flight(&episode.id, cx),
        );
        row(
            page,
            episode,
            (current == Some(episode.id.as_str()), selected),
            device,
            geometry,
            (window, cx),
        )
    });
    let rows: Vec<_> = rows.collect();
    div()
        .relative()
        .mx(px(-14.0))
        .child(probe)
        .child(div().h(px(shape.row * shown.start as f32)))
        .children(rows)
        .child(div().h(px(shape.row * (episodes.len() - shown.end) as f32)))
}

#[cfg(test)]
mod tests {
    use super::window_of;

    #[test]
    fn only_the_lines_near_the_screen_exist() {
        // Deux cents lignes de 197 ; la liste commence 1000 sous le haut d'une fenêtre de 900.
        assert_eq!(window_of(200, 197.0, 1000.0, 900.0), 0..3);
        // Défilée de cent lignes.
        let middle = window_of(200, 197.0, -19_700.0, 900.0);
        assert_eq!(middle, 97..108);
        // Au bout, et une saison d'un seul épisode.
        assert_eq!(window_of(200, 197.0, -39_000.0, 900.0).end, 200);
        assert_eq!(window_of(1, 197.0, 200.0, 900.0), 0..1);
        assert_eq!(window_of(3, 197.0, -5_000.0, 900.0), 3..3);
    }
}
