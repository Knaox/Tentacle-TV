//! LA FRISE d'une personne : ses titres de la bibliothèque dans l'ordre des années, le long d'un trait. Un
//! point à la couleur de chaque film, son affiche, ce qu'elle y a fait, « Vu ».
//!
//! Peu de titres : trois de front, comme une frise. Beaucoup : elle se serre et passe à la ligne, et seules
//! les lignes proches de l'écran existent.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, Context, Div, Pixels, SharedString, Stateful, canvas, div, prelude::*, px, size};
use tentacle_client::PersonTitle;
use tentacle_gpui_kit::components::panel;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, FONT_TITLE, Scope, Skin, WEIGHT_650, WEIGHT_BOLD, scoped};
use tentacle_gpui_kit::{bench, cards, comeback, i18n, route};

use super::PersonPage;
use crate::media::episode_list::window_of;
use crate::media::geometry::Geometry;

const GAP: f32 = 26.0;
/// Jusqu'à tant de titres, la frise garde ses grandes cases.
const FEW: usize = 9;
const LARGE: f32 = 280.0;
const SMALL: f32 = 236.0;
/// La part de l'affiche dans sa case.
const POSTER: f32 = 0.44;
/// Le trait et ses points : l'année au-dessus, l'affiche dessous.
const DOT: f32 = 15.0;
const BELOW: f32 = 26.0;
const BETWEEN: f32 = 44.0;

/// Les cotes de la frise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub columns: usize,
    pub cell: f32,
    year: f32,
    title: f32,
}

impl Shape {
    /// PUR.
    pub fn of(count: usize, width: f32) -> Self {
        let large = count <= FEW;
        let least = if large { LARGE } else { SMALL };
        let fit = (((width + GAP) / (least + GAP)).floor() as usize).max(1);
        let columns = if large { fit.min(3) } else { fit };
        Self {
            columns,
            cell: (width - GAP * (columns as f32 - 1.0)) / columns as f32,
            year: if large { 60.0 } else { 40.0 },
            title: if large { 30.0 } else { 22.0 },
        }
    }

    fn poster(&self) -> (f32, f32) {
        let width = (self.cell * POSTER).round();
        (width, width * 1.5)
    }

    fn line_top(&self) -> f32 {
        self.year + 7.0 + (DOT - 3.0) / 2.0
    }

    pub fn row(&self) -> f32 {
        self.year + 7.0 + DOT + BELOW + self.poster().1 + BETWEEN
    }
}

/// Du plus ancien au plus récent ; sans année, à la fin. PUR.
pub fn in_time(titles: &[PersonTitle]) -> Vec<PersonTitle> {
    let mut titles = titles.to_vec();
    titles.sort_by(|a, b| {
        let year = |title: &PersonTitle| title.card.year.unwrap_or(f64::MAX);
        year(a).total_cmp(&year(b))
    });
    titles
}

fn cell(title: &PersonTitle, repeated: bool, shape: Shape, cx: &mut Context<PersonPage>) -> Stateful<Div> {
    let p = theme::palette();
    let card = &title.card;
    let id = SharedString::from(format!("detail.title.{}", card.id));
    let (width, height) = shape.poster();
    let radius = px(10.0);
    let year = card
        .year
        .map_or_else(|| i18n::tr("mueDetail:noYear"), |year| format!("{year}"));
    // La place de l'affiche : d'elle part l'ouverture de la fiche.
    let place: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
    let probe = {
        let place = place.clone();
        canvas(move |bounds, _, _| place.set(Some(bounds)), |_, _, _, _| {})
            .absolute()
            .inset_0()
            .size_full()
    };
    let role = (title.role.as_ref())
        .filter(|role| *role != "Other")
        .map(|role| i18n::tr(&format!("media:role{role}")))
        .or_else(|| (card.kind == "Series").then(|| i18n::tr("media:kindSeries")));
    let (item_id, image_url) = (card.id.clone(), card.image_url.clone());
    div()
        .id(id.clone())
        .children(bench::probe(id))
        .relative()
        .w(px(shape.cell))
        .h(px(shape.row() - BETWEEN))
        .flex_none()
        .cursor_pointer()
        .hover(|style| style.opacity(0.9))
        .child(
            div()
                .h(px(shape.year))
                .truncate()
                .font_family(FONT_TITLE)
                .font_weight(WEIGHT_BOLD)
                .text_size(px(if card.year.is_some() { shape.year } else { shape.title }))
                .line_height(px(shape.year))
                // La même année que le titre d'avant se répète à mi-voix.
                .text_color(if repeated { p.text_quaternary } else { p.text_primary })
                .child(year),
        )
        .child(
            div()
                .mt(px(7.0))
                .mb(px(BELOW))
                .size(px(DOT))
                .rounded_full()
                .bg(p.accent),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(18.0))
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .w(px(width))
                        .h(px(height))
                        .rounded(radius)
                        .bg(p.surface_2)
                        .child(probe)
                        .child(
                            ImageBox::new(
                                SharedString::from(format!("title-poster-{}", card.id)),
                                card.image_url.clone(),
                            )
                            .display_size(size(px(width), px(height)))
                            .rounded(radius),
                        )
                        .children(comeback::halo(&card.id, radius, cx)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_family(FONT_TITLE)
                                .font_weight(WEIGHT_BOLD)
                                .text_size(px(shape.title))
                                .line_height(px((shape.title * 1.05).round()))
                                .text_color(p.text_primary)
                                .line_clamp(4)
                                .text_ellipsis()
                                .child(theme::title_text(card.name.clone())),
                        )
                        .children(role.map(|role| {
                            div()
                                .mt(px(6.0))
                                .text_size(px(15.0))
                                .line_height(px(22.5))
                                .text_color(p.text_tertiary)
                                .child(role)
                        }))
                        .children(card.watched.then(|| {
                            div()
                                .mt(px(8.0))
                                .text_size(px(15.0))
                                .line_height(px(22.5))
                                .font_weight(WEIGHT_650)
                                .text_color(p.accent)
                                .child(i18n::tr("mueDetail:watched"))
                        })),
                ),
        )
        .on_click(move |_, _, cx| {
            if let Some(bounds) = place.get() {
                cards::set_detail_origin(cx, item_id.clone(), bounds, image_url.clone());
            }
            route::navigate(format!("/media/{item_id}").as_str(), cx);
        })
}

/// Une case aux couleurs de SON film, dès qu'on les connaît.
fn dressed(title: &PersonTitle, skin: Option<Skin>, repeated: bool, shape: Shape, cx: &mut Context<PersonPage>) -> Div {
    let slot = div().flex_none();
    match skin {
        Some(skin) => slot.child(scoped(Scope::Film(skin), || cell(title, repeated, shape, cx))),
        None => slot.child(cell(title, repeated, shape, cx)),
    }
}

/// La frise ; une bibliothèque sans aucun de ses titres le dit dans un panneau.
pub fn frieze(page: &PersonPage, geometry: &Geometry, cx: &mut Context<PersonPage>) -> Div {
    let p = theme::palette();
    if page.titles.is_empty() {
        return panel()
            .max_w(px(666.0))
            .px(px(22.0))
            .py(px(18.0))
            .text_size(px(15.0))
            .text_color(p.text_secondary)
            .child(i18n::tr("media:personLibraryEmpty"));
    }
    let shape = Shape::of(page.titles.len(), geometry.content());
    let (row, count) = (shape.row(), page.titles.len().div_ceil(shape.columns));
    let scrolled = f32::from(page.scroll.offset().y);
    let shown = match page.list_top.get() {
        Some(top) => window_of(count, row, top + scrolled, geometry.window_height),
        None => 0..count.min(3),
    };
    let probe = {
        let (place, view) = (page.list_top.clone(), cx.weak_entity());
        canvas(
            move |bounds, _, cx| {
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
    let rows: Vec<Div> = (shown.clone())
        .map(|line| {
            let first = line * shape.columns;
            let last = (first + shape.columns).min(page.titles.len());
            let cells: Vec<Div> = (first..last)
                .map(|rank| {
                    let title = &page.titles[rank];
                    let repeated = rank > first && page.titles[rank - 1].card.year == title.card.year;
                    dressed(title, page.skins.get(rank).copied().flatten(), repeated, shape, cx)
                })
                .collect();
            div()
                .relative()
                .h(px(row))
                .flex()
                .items_start()
                .gap(px(GAP))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(shape.line_top()))
                        .h(px(3.0))
                        .rounded(px(2.0))
                        .bg(p.fill_medium),
                )
                .children(cells)
        })
        .collect();
    div()
        .relative()
        .w_full()
        .child(probe)
        .child(div().h(px(row * shown.start as f32)))
        .children(rows)
        .child(div().h(px(row * (count - shown.end) as f32)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(name: &str, year: Option<f64>) -> PersonTitle {
        serde_json::from_value(serde_json::json!({ "role": null, "card": {
            "id": name, "kind": "Movie", "name": name, "year": year, "episodeCode": null, "overview": null,
            "imageUrl": null, "wide": false, "progressPercent": 0.0, "watched": false,
            "communityRating": null, "selected": false, "episodeCount": null } }))
        .expect("un titre")
    }

    #[test]
    fn a_life_is_told_in_order() {
        let told = in_time(&[title("c", Some(1963.0)), title("?", None), title("a", Some(1940.0))]);
        assert_eq!(
            told.iter().map(|title| title.card.id.as_str()).collect::<Vec<_>>(),
            ["a", "c", "?"]
        );
    }

    #[test]
    fn three_large_cells_then_a_tighter_frieze() {
        let few = Shape::of(3, 1140.0);
        assert_eq!((few.columns, few.poster().0), (3, 160.0));
        let many = Shape::of(80, 1140.0);
        assert!(many.columns == 4 && many.row() < few.row());
        assert_eq!(Shape::of(80, 200.0).columns, 1);
    }
}
