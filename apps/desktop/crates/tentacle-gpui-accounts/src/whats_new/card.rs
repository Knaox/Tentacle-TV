//! « Du neuf » › UNE NOUVEAUTÉ de la dernière version : sa scène, son titre, sa phrase, « Essayer ». La scène se
//! joue une fois quand la carte paraît, puis se repose ; elle rejoue sous le pointeur ; un clic l'ouvre en grand.
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Pixels, SharedString, Styled, Window, canvas, div, prelude::*, px,
};
use tentacle_client::WhatsNewFeature;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, modal, panel, title};
use tentacle_gpui_kit::{bench, t, theme};

use super::page::{INNER, NewsPage, open};
use super::try_it;
use super::view::tr;

/// Entre la scène et les mots d'une carte couchée.
const AISLE: f32 = 38.0;
/// La part de la scène dans une carte couchée.
const SCENE_SHARE: f32 = 0.6;
/// La carte paraît quand on en voit cette part.
const SEEN: f32 = 0.55;

/// Comment une carte se compose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Shape {
    /// La scène en haut, les mots dessous.
    Upright,
    /// Côte à côte ; `mirrored` : la scène à droite.
    Lying { mirrored: bool },
}

/// Les cartes d'une version, rangée par rangée : la première couchée, puis deux par deux ; la dernière d'un compte
/// pair se couche aussi, dans l'autre sens. Une page étroite : l'une sous l'autre. PUR.
pub(super) fn rows(count: usize, narrow: bool) -> Vec<(Vec<usize>, Shape)> {
    if narrow {
        return (0..count).map(|index| (vec![index], Shape::Upright)).collect();
    }
    let mut rows = Vec::new();
    let mut next = 0;
    while next < count {
        let lying = next == 0 || next + 1 == count;
        if lying {
            rows.push((vec![next], Shape::Lying { mirrored: next > 0 }));
            next += 1;
        } else {
            rows.push((vec![next, next + 1], Shape::Upright));
            next += 2;
        }
    }
    rows
}

impl NewsPage {
    pub(super) fn card(
        &mut self,
        version: &'static str,
        features: &[WhatsNewFeature],
        index: usize,
        (width, shape): (f32, Shape),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let feature = &features[index];
        let room = width - INNER * 2.0;
        let (scene_width, words_width) = match shape {
            Shape::Upright => (room, room),
            Shape::Lying { .. } => {
                let scene = (room * SCENE_SHARE).round();
                (scene, room - scene - AISLE)
            }
        };
        let hovered = self.hovered == Some(index);
        let covered = modal::is_open(cx);
        let scene = if covered || !(hovered || self.seen.contains(&index)) {
            self.scenes
                .still(feature.scene, scene_width, !self.seen.contains(&index))
        } else {
            self.scenes.playing(feature.scene, scene_width, hovered, window, cx)
        };
        let words = self.words(feature, words_width, shape, cx);
        let all = features.to_vec();
        let watch = (!self.seen.contains(&index)).then(|| self.watch(index, cx));
        let scene_id = feature.scene;
        let body = match shape {
            Shape::Upright => div().flex().flex_col().gap(px(20.0)).child(scene).child(words),
            Shape::Lying { mirrored } => {
                let row = div().flex().items_center().gap(px(AISLE));
                if mirrored {
                    row.child(words).child(scene)
                } else {
                    row.child(scene).child(words)
                }
            }
        };
        panel()
            .id(SharedString::from(format!("news-card-{index}")))
            .relative()
            .children(bench::probe(format!("news.card.{index}")))
            .children(watch)
            .tab_index(0)
            .w(px(width))
            .flex_none()
            .p(px(INNER))
            .cursor_pointer()
            .hover(move |style| style.bg(p.surface_2))
            .on_hover(cx.listener(move |view, over: &bool, _, cx| {
                if *over {
                    view.hovered = Some(index);
                    view.scenes.restart(scene_id);
                } else if view.hovered == Some(index) {
                    view.hovered = None;
                }
                cx.notify();
            }))
            .child(body)
            .on_click(move |_, _, cx| open(version, all.clone(), index, cx))
            .into_any_element()
    }

    fn words(&self, feature: &WhatsNewFeature, width: f32, shape: Shape, _: &mut Context<Self>) -> gpui::Div {
        let p = theme::palette();
        let lying = shape != Shape::Upright;
        let (points, size, leading) = if lying { (54.0, 17.0, 27.0) } else { (36.0, 15.5, 24.0) };
        let points = if width < 340.0 { f32::min(points, 40.0) } else { points };
        div()
            .w(px(width))
            .min_w_0()
            .when(!lying, |words| words.flex_1().flex().flex_col())
            .child(
                title(tr(&feature.title_key), TitleSize::D2)
                    .points(px(points))
                    .max_width(px(width))
                    .lines(if lying { 4 } else { 2 })
                    .color(p.text_primary),
            )
            .child(
                div()
                    .mt(px(if lying { 14.0 } else { 6.0 }))
                    .text_size(px(size))
                    .line_height(px(leading))
                    .text_color(p.text_secondary)
                    .child(tr(&feature.body_key)),
            )
            .children(feature.route.map(|path| {
                div().when(!lying, |place| place.mt_auto()).child(
                    div().pt(px(if lying { 24.0 } else { 16.0 })).flex().child(
                        Button::new(
                            SharedString::from(format!("news.try.{}", feature.id)),
                            t!("mueSettings:news.try"),
                        )
                        .variant(ButtonVariant::Soft)
                        .size(ButtonSize::Small)
                        .on_click(move |_, _, cx| {
                            // La carte, dessous, ne s'ouvre pas en plus.
                            cx.stop_propagation();
                            try_it::go(path, cx);
                        }),
                    ),
                )
            }))
    }

    /// Guette le moment où la carte `index` se voit : sa scène part alors, une fois.
    fn watch(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.weak_entity();
        canvas(
            move |area, window, cx| {
                let height: Pixels = window.viewport_size().height;
                let shown = area.bottom().min(height) - area.top().max(px(0.0));
                if shown < area.size.height * SEEN {
                    return;
                }
                // On dessine : la page se le dit juste après.
                cx.defer(move |cx| {
                    let _ = view.update(cx, |page, cx| {
                        if page.seen.insert(index) {
                            cx.notify();
                        }
                    });
                });
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_cards_make_four_rows_and_every_card_has_its_place() {
        let six = rows(6, false);
        let sizes: Vec<usize> = six.iter().map(|(row, _)| row.len()).collect();
        assert_eq!(sizes, [1, 2, 2, 1]);
        assert_eq!(six[0].1, Shape::Lying { mirrored: false });
        assert_eq!(six[3].1, Shape::Lying { mirrored: true });
        for count in 0..10 {
            for narrow in [false, true] {
                let all: Vec<usize> = rows(count, narrow).into_iter().flat_map(|(row, _)| row).collect();
                assert_eq!(all, (0..count).collect::<Vec<_>>());
            }
        }
        assert!(
            rows(5, true)
                .iter()
                .all(|(row, shape)| row.len() == 1 && *shape == Shape::Upright)
        );
    }
}
