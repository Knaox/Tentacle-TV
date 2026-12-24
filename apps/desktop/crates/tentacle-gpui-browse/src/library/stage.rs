//! UNE SCÈNE dans la page d'une bibliothèque : un grand décor aux coins ronds, le titre du film dessus — la
//! série en cours, le titre tiré « au hasard ». Elle se dessine en sombre dans les deux schémas
//! (`Scope::Dark`) : l'image garde ses couleurs, son bord est net avec la page.
use gpui::{AnyElement, App, Div, Pixels, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use tentacle_client::CardModel;
use tentacle_gpui_kit::cards::{card_title, markers};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, Scope, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::title_logo::film_title;
use tentacle_gpui_kit::{Icon, bench, icon, page};

const RADIUS: Pixels = px(24.0);
/// Sous la scène, avant la suite de la page.
pub const FOOT: f32 = 30.0;

/// Sa hauteur (`min(56vh, 520px)`), assez pour ses mots dans une fenêtre basse.
pub fn height(window: &Window) -> f32 {
    (f32::from(page::height(window)) * 0.56).clamp(340.0, 520.0)
}

/// « 2 h 16 », « 12 min ». PUR.
pub fn length(ticks: i64) -> Option<String> {
    let minutes = (ticks as f64 / 600_000_000.0).round() as i64;
    match minutes {
        ..1 => None,
        1..60 => Some(format!("{minutes} min")),
        _ => Some(format!("{} h {:02}", minutes / 60, minutes % 60)),
    }
}

pub struct Stage<'a> {
    /// Le lieu (« library.pick ») : son repère, et l'identité de son image.
    pub id: &'static str,
    pub card: &'a CardModel,
    /// Au-dessus du titre : pourquoi il est là.
    pub kicker: Option<String>,
    /// Le résumé, en trois lignes au plus.
    pub words: bool,
    pub width: f32,
}

/// L'année, la durée, les genres, la note : « 1958 · 2 h 08 · Thriller ».
fn facts(card: &CardModel) -> Div {
    let p = theme::palette();
    let item = &card.item;
    let film = item.r#type == "Movie";
    let words: Vec<String> = [
        item.production_year.map(|year| year.to_string()),
        item.run_time_ticks.filter(|_| film).and_then(length),
        (item.genres.as_ref())
            .map(|genres| genres.iter().take(2).cloned().collect::<Vec<_>>().join(", "))
            .filter(|genres| !genres.is_empty()),
    ]
    .into_iter()
    .flatten()
    .collect();
    let note = item.community_rating.filter(|note| *note > 0.0).map(|note| {
        div()
            .flex()
            .items_center()
            .gap(px(5.0))
            .child(icon(Icon::StarFill, px(14.0), markers::star_ink()))
            .child(markers::community_rating(note))
    });
    div()
        .mt(px(10.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(14.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_secondary)
        .children((!words.is_empty()).then(|| words.join(" · ")))
        .children(note)
}

fn overview(text: &str, room: f32) -> Div {
    div()
        .mt(px(12.0))
        .max_w(px(room.min(620.0)))
        .text_size(px(15.0))
        .line_height(px(23.0))
        .text_color(theme::palette().text_secondary)
        .line_clamp(3)
        .child(text.to_owned())
}

/// Les voiles : le bas s'enfonce dans la page, la gauche un peu, sous les mots.
fn veils(words: bool) -> [Div; 2] {
    let page = theme::palette().surface_0;
    let stop = |a: f32, at: f32| linear_color_stop(gpui::Rgba { a, ..page }, at);
    let foot = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(relative(0.74))
        .rounded_b(RADIUS)
        .bg(linear_gradient(0.0, stop(0.97, 0.05), stop(0.0, 1.0)));
    let side = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(relative(0.62))
        .rounded_l(RADIUS)
        .bg(linear_gradient(
            90.0,
            stop(if words { 0.62 } else { 0.3 }, 0.0),
            stop(0.0, 1.0),
        ));
    [foot, side]
}

/// La scène. `actions` et `foot` (sous le titre) se construisent dans ses couleurs : ce sont des fermetures.
pub fn stage(
    stage: &Stage<'_>,
    actions: impl FnOnce(&mut Window, &mut App) -> Option<AnyElement>,
    foot: impl FnOnce(&mut Window, &mut App) -> Option<AnyElement>,
    corner: impl FnOnce() -> Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let height = height(window);
    let room = stage.width - 68.0;
    theme::scoped(Scope::Dark, || {
        let p = theme::palette();
        let card = stage.card;
        let name = card_title(card);
        // Une fenêtre basse garde la place des boutons : le titre y est plus petit.
        let points = (f32::from(window.viewport_size().width) * 0.074)
            .clamp(48.0, 124.0)
            .min(height * 0.24);
        let written = title(name.clone(), TitleSize::D0)
            .points(px(points))
            .max_width(px(room * 0.8))
            .lines(2)
            .color(p.text_primary);
        let heading = film_title(stage.id, name, card.logo_url.as_deref(), written)
            .points(px(points))
            .max_height(px(height * 0.34))
            .room(px(room * 0.7));
        let image = card.banner_url.clone().or_else(|| card.poster_url.clone());
        let kicker = stage.kicker.clone().map(|text| {
            div()
                .mb(px(10.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_weight(WEIGHT_650)
                // Un blanc à peine éteint : la couleur vive se perdait sur une image grise.
                .text_color(p.text_secondary)
                .child(text)
        });
        let resume = (card.item.overview.as_deref())
            .filter(|text| stage.words && !text.is_empty() && height > 380.0)
            .map(|text| overview(text, room));
        div()
            .relative()
            .children(bench::probe(stage.id))
            .w(px(stage.width))
            .h(px(height))
            .rounded(RADIUS)
            .bg(p.surface_1)
            .text_color(p.text_primary)
            .child(
                // L'image suit le titre : un autre tirage, une autre image, qui fond par-dessus le fond.
                ImageBox::new(image_id(format!("{}.{}", stage.id, card.item.id)), image)
                    .rounded(RADIUS)
                    .placeholder(Placeholder::None)
                    .eager(),
            )
            .children(veils(stage.words))
            .child(
                div()
                    .absolute()
                    .left(px(34.0))
                    .right(px(34.0))
                    .bottom(px(28.0))
                    .children(kicker)
                    .child(heading)
                    .child(facts(card))
                    .children(resume)
                    .children(actions(window, cx))
                    .children(foot(window, cx)),
            )
            .children(corner().map(|corner| div().absolute().top(px(16.0)).right(px(16.0)).child(corner)))
    })
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::length;

    #[test]
    fn a_length_is_written_short() {
        let minutes = |n: i64| length(n * 600_000_000);
        assert_eq!(minutes(0), None);
        assert_eq!(minutes(12).as_deref(), Some("12 min"));
        assert_eq!(minutes(136).as_deref(), Some("2 h 16"));
        assert_eq!(minutes(1218).as_deref(), Some("20 h 18"));
    }
}
