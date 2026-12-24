//! LE HAUT DES RÉSULTATS (« Tout ») : le premier en grand dans son panneau — affiche, titre étroit, faits,
//! résumé, « Lire » au dégradé de son film —, et à sa droite la personne trouvée puis les titres suivants,
//! en lignes. Une personne en tête : son portrait à la place de l'affiche. Dessous, les genres et les
//! studios trouvés, en puces.
use gpui::{AnyElement, Div, SharedString, div, prelude::*, px, size};
use tentacle_client::{CardModel, OmniboxLine};
use tentacle_gpui_kit::cards::card_title;
use tentacle_gpui_kit::components::{Chip, panel};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TextScaleExt, TitleSize, WEIGHT_650, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon, page, route};

use super::hero::hero;
use super::load::{PersonHit, SearchFound};
use super::palette::rows::said;
use crate::departure::Departure;
use crate::titles::seasons::SeasonTarget;

/// Les titres en lignes, à côté du premier : la colonne ne dépasse pas son panneau.
const ROWS: usize = 3;
/// Sous cette largeur utile, la colonne de droite passe dessous (`@media (max-width: 1100px)`).
const TWO_COLUMNS_FROM: f32 = 780.0;
/// Le panneau du premier résultat, en part de la ligne (`1.6fr 1fr`).
const HERO_SHARE: f32 = 1.6 / 2.6;
pub(super) const POSTER: (f32, f32) = (170.0, 255.0);

/// Une image à sa taille ; sans image, les initiales d'une personne.
pub(super) fn picture(
    id: String,
    url: Option<String>,
    initials: Option<String>,
    (w, h): (f32, f32),
    radius: f32,
) -> Div {
    let p = theme::palette();
    let frame = div()
        .flex_none()
        .w(px(w))
        .h(px(h))
        .rounded(px(radius))
        .bg(p.fill_subtle);
    match (url, initials) {
        (None, Some(initials)) => frame
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(h * 0.3))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_secondary)
            .child(initials),
        // Un titre sans affiche : une claquette, pas un trou.
        (None, None) => frame.flex().items_center().justify_center().child(icon(
            Icon::FilmSlate,
            px((w * 0.3).clamp(16.0, 44.0)),
            p.text_quaternary,
        )),
        (url, _) => frame.child(
            ImageBox::new(SharedString::from(format!("search-top-{id}")), url)
                .display_size(size(px(w), px(h)))
                .rounded(px(radius)),
        ),
    }
}

fn small(text: String) -> Div {
    div()
        .truncate()
        .text_size(px(14.0))
        .line_height(px(21.0))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

/// Une personne trouvée, dans son panneau.
fn person_panel(person: &PersonHit) -> AnyElement {
    let p = theme::palette();
    let address = format!("/person/{}", person.id);
    let initial = person.name.chars().next().map(String::from);
    panel()
        .id("search.top.person")
        .relative()
        .children(bench::probe("search.top.person"))
        .flex()
        .items_center()
        .gap(px(16.0))
        .px(px(22.0))
        .py(px(20.0))
        .mb(px(14.0))
        .cursor_pointer()
        .hover(move |style| style.bg(p.surface_2))
        .on_click(move |_, _, cx| route::navigate(address.as_str(), cx))
        .child(picture(
            person.id.clone(),
            person.photo.clone(),
            initial,
            (62.0, 62.0),
            31.0,
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_size(px(16.0))
                        .line_height(px(22.0))
                        .font_weight(WEIGHT_650)
                        .text_color(p.text_primary)
                        .child(person.name.clone()),
                )
                .children(person.line.clone().map(small)),
        )
        .into_any_element()
}

/// Un titre en ligne.
fn title_row(index: usize, card: &CardModel) -> AnyElement {
    let p = theme::palette();
    let item = &card.item;
    let genre = item.genres.as_ref().and_then(|genres| genres.first().cloned());
    let facts: Vec<String> = [item.production_year.map(|year| year.to_string()), genre]
        .into_iter()
        .flatten()
        .collect();
    let address = format!("/media/{}", item.id);
    let name = SharedString::from(format!("search.row.{}", item.id));
    let place = Departure::new(&item.id, card.poster_url.clone());
    let from = place.clone();
    div()
        .id(name.clone())
        .relative()
        .children(bench::probe(name))
        .flex()
        .items_center()
        .gap(px(16.0))
        .py(px(14.0))
        .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
        .cursor_pointer()
        .group("search-row")
        .on_click(move |_, _, cx| {
            from.leave(cx);
            route::navigate(address.as_str(), cx)
        })
        .child(
            picture(item.id.clone(), card.poster_url.clone(), None, (42.0, 63.0), 6.0)
                .relative()
                .child(place.probe()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .group_hover("search-row", move |style| style.text_color(p.accent))
                        .child(card_title(card)),
                )
                .children((!facts.is_empty()).then(|| small(facts.join(" · ")))),
        )
        .into_any_element()
}

/// La personne montrée à côté du premier résultat.
fn beside_person(found: &SearchFound) -> Option<&PersonHit> {
    found.people.first().filter(|_| !found.top_is_person)
}

/// Les titres montrés en lignes à côté du premier.
fn rows_of(found: &SearchFound) -> Vec<&CardModel> {
    let top = found.top_card.as_ref().map(|card| card.item.id.as_str());
    (found.movies.iter())
        .chain(&found.series)
        .chain(&found.collections)
        .filter(|card| Some(card.item.id.as_str()) != top)
        .take(match (&found.top, beside_person(found)) {
            (None, _) => 0,
            (Some(_), None) => ROWS,
            (Some(_), Some(_)) => ROWS - 1,
        })
        .collect()
}

/// Ce titre est-il déjà dans le haut des résultats ? Sa section ne le répète pas.
pub fn in_top(found: &SearchFound, id: &str) -> bool {
    found.top_card.as_ref().is_some_and(|card| card.item.id == id)
        || rows_of(found).iter().any(|card| card.item.id == id)
}

/// Le haut des résultats ; `width` : la largeur utile de la page.
pub fn top(found: &SearchFound, gap: Option<(usize, SeasonTarget)>, width: f32) -> Option<AnyElement> {
    let line = found.top.as_ref()?;
    let rows = rows_of(found);
    let person = beside_person(found);
    let beside = width >= TWO_COLUMNS_FROM && (person.is_some() || !rows.is_empty());
    let hero_width = if beside { (width - 14.0) * HERO_SHARE } else { width };
    let side = (person.is_some() || !rows.is_empty()).then(|| {
        div()
            .min_w_0()
            .flex_1()
            .children(person.map(person_panel))
            .children(rows.iter().enumerate().map(|(index, card)| title_row(index, card)))
    });
    let hero = hero(found, line, gap, hero_width);
    Some(
        div()
            .flex()
            .when(!beside, |row| row.flex_col())
            .items_start()
            .gap(px(14.0))
            .child(div().w(px(hero_width)).flex_none().child(hero))
            .children(side.map(|side| if beside { side } else { side.w_full() }))
            .into_any_element(),
    )
}

/// Les genres et les studios trouvés : leur nom, leur nombre, ce qu'ils sont.
pub fn facet_chips(facets: &[OmniboxLine]) -> Option<AnyElement> {
    if facets.is_empty() {
        return None;
    }
    let chips = facets.iter().enumerate().map(|(index, facet)| {
        let path = facet.path.clone().unwrap_or_default();
        let kind = facet.meta.first().map(said);
        let count = facet.count.map(|count| (count as i64).to_string());
        let label = [Some(facet.title.clone()), count]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("  ");
        let chip = Chip::new(SharedString::from(format!("search.facet.{index}")), label)
            .on_click(move |_, _, cx| route::navigate(path.as_str(), cx));
        match kind {
            Some(kind) => chip.title(kind),
            None => chip,
        }
    });
    Some(
        div()
            .mt(px(28.0))
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .children(chips)
            .into_any_element(),
    )
}

/// La forme du haut des résultats, à la toute première recherche.
pub fn skeleton(width: f32) -> AnyElement {
    use tentacle_gpui_kit::components::skeleton;
    let beside = width >= TWO_COLUMNS_FROM;
    let hero = if beside { (width - 14.0) * HERO_SHARE } else { width };
    div()
        .children(bench::probe("search-loading"))
        .flex()
        .gap(px(14.0))
        .child(skeleton("search-wait-hero", px(hero), px(POSTER.1 + 40.0), px(18.0)))
        .when(beside, |row| {
            row.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .children((0..3usize).map(|index| {
                        skeleton(("search-wait-row", index), px(width - hero - 14.0), px(80.0), px(12.0))
                    })),
            )
        })
        .into_any_element()
}

/// Les images dont la page prend les couleurs : le décor du premier résultat, sinon son affiche.
pub fn pictures(found: &SearchFound) -> [Option<&str>; 2] {
    let poster = found.top.as_ref().filter(|_| !found.top_is_person);
    [
        found.top_backdrop.as_deref().filter(|_| !found.top_is_person),
        poster.and_then(|line| line.image_url.as_deref()),
    ]
}

/// Le titre d'une section : D3, son nombre, « Tout voir » à droite.
pub fn heading(text: String) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_scale(theme::title_at(TitleSize::D3, px(0.0)))
        .text_color(theme::palette().text_primary)
        .child(theme::title_text(text))
}

/// La largeur utile de la page.
pub fn room(window: &gpui::Window) -> f32 {
    f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT)
}
