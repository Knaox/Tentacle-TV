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
use tentacle_gpui_kit::theme::{self, Scope, Skin, WEIGHT_650, WEIGHT_BOLD, scoped};
use tentacle_gpui_kit::{bench, cards, comeback, i18n, route};

use super::PersonPage;
use super::shape::{BELOW, BETWEEN, DOT, GAP, Shape};
use crate::media::episode_list::{bound_course, window_of};
use crate::media::geometry::Geometry;

fn cell(title: &PersonTitle, repeated: bool, shape: Shape, cx: &mut Context<PersonPage>) -> Stateful<Div> {
    let p = theme::palette();
    let card = &title.card;
    let id = SharedString::from(format!("detail.title.{}", card.id));
    let (width, height) = shape.poster();
    let radius = px(10.0);
    let year = card
        .year
        .map_or_else(|| i18n::tr("mueDetail:noYear"), |year| format!("{year}"));
    let year_size = px(if card.year.is_some() { shape.year } else { shape.title });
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
                .font_family(theme::title_family(year_size))
                .font_weight(WEIGHT_BOLD)
                .text_size(year_size)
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
                                .font_family(theme::title_family(px(shape.title)))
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
    let rows: Vec<Div> = (shown.clone())
        .map(|line| {
            let first = line * shape.columns;
            let last = (first + shape.columns).min(page.titles.len());
            let cells: Vec<Stateful<Div>> = (first..last)
                .map(|rank| {
                    let title = &page.titles[rank];
                    let repeated = rank > first && page.titles[rank - 1].card.year == title.card.year;
                    // Le rang dans l'identité : le même titre deux fois ne partage pas son image.
                    dressed(title, page.skins.get(rank).copied().flatten(), repeated, shape, cx)
                        .id(("person-title", rank))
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
