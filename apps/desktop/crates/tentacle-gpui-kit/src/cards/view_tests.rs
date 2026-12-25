//! OÙ LA CARTE POSE SON IMAGE, dans une vraie fenêtre GPUI (plateforme d'essai) : en haut, la légende dessous, pour les
//! deux formats, au repos comme sous le pointeur. Le 24/12, l'image des vignettes 16:9 se dessinait SOUS leur légende.
use gpui::{AppContext, Context, Entity, IntoElement, Modifiers, Render, TestAppContext, Window, div, prelude::*, px};

use super::outside::OutsideTitle;
use super::{CardShape, TitleCard};
use crate::init;

const WIDTH: f32 = 220.0;
const LEFT: f32 = 40.0;
const TOP: f32 = 60.0;

struct Shelf {
    card: Entity<TitleCard>,
}

impl Render for Shelf {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = div().absolute().left(px(LEFT)).top(px(TOP)).flex();
        div().size_full().child(row.child(self.card.clone()))
    }
}

/// Les aplats de la taille de l'image, à leur place : une carte sans image tient son affiche d'un fond uni.
fn pictures(window: &Window, height: f32) -> Vec<(f32, f32)> {
    let scale = window.scale_factor();
    let near = |side: f32, wanted: f32| (side / scale - wanted).abs() < 1.0;
    let quads = window.painted_quads();
    let grounds = quads.iter().filter(|quad| {
        let size = quad.bounds.size;
        near(size.width.0, WIDTH) && near(size.height.0, height)
    });
    grounds
        .map(|quad| (quad.bounds.origin.x.0 / scale, quad.bounds.origin.y.0 / scale))
        .collect()
}

fn image_is_on_top(shape: CardShape, in_rail: bool, cx: &mut TestAppContext) {
    let height = match shape {
        CardShape::Poster => WIDTH * 1.5,
        CardShape::Landscape => WIDTH * 9.0 / 16.0,
    };
    cx.update(init);
    let (_, cx) = cx.add_window_view(move |_, cx| {
        let title = OutsideTitle {
            key: "movie:1".into(),
            name: "Un film".into(),
            ..OutsideTitle::default()
        };
        let card = cx.new(|cx| {
            let card = TitleCard::new(title.model(), shape, cx);
            if in_rail { card.in_rail() } else { card }
        });
        card.update(cx, |card, cx| card.set_width(px(WIDTH), cx));
        Shelf { card }
    });
    let told = |cx: &mut gpui::VisualTestContext| cx.update(|window, _| pictures(window, height));
    let rest = told(cx);
    assert!(!rest.is_empty(), "{shape:?} : aucune image dessinée");
    let on_top = |(x, y): &(f32, f32)| (x - LEFT).abs() < 1.0 && (y - TOP).abs() < 1.0;
    assert!(rest.iter().all(on_top), "{shape:?} au repos : {rest:?}");
    let middle = gpui::point(px(LEFT + WIDTH / 2.0), px(TOP + height / 2.0));
    cx.simulate_mouse_move(middle, None, Modifiers::default());
    cx.run_until_parked();
    // Dans une rangée elle peut se lever de quelques points, jamais descendre vers sa légende ; dans une page qu'on
    // parcourt (`still`), elle ne bouge pas du tout.
    let hovered = told(cx);
    let (dx, dy) = if in_rail { (8.0, 12.0) } else { (0.5, 0.5) };
    let near = |(x, y): &(f32, f32)| (x - LEFT).abs() < dx && (y - TOP).abs() < dy;
    assert!(
        !hovered.is_empty() && hovered.iter().all(near),
        "{shape:?} survolée : {hovered:?}"
    );
}

/// La fiche et le lecteur reprennent ce que la carte leur remet par son TYPE : un titre partagé (`Rc`) n'y serait pas
/// reconnu, et la page s'ouvrirait sans rien savoir.
#[gpui::test]
fn a_card_hands_over_a_title_its_page_can_read(cx: &mut TestAppContext) {
    cx.update(init);
    let title = OutsideTitle {
        key: "movie:1".into(),
        name: "Un film".into(),
        ..OutsideTitle::default()
    };
    let model = title.model();
    let id = model.item.id.clone();
    let card = cx.new(|cx| TitleCard::new(model, CardShape::Poster, cx));
    card.update(cx, |card, cx| card.open_details(cx));
    let known = cx.update(|cx| crate::arrival::received::<tentacle_client::CardModel>(cx, &id));
    assert_eq!(known.map(|card| card.item.name), Some("Un film".to_owned()));
}

#[gpui::test]
fn a_wide_card_shows_its_picture_above_its_caption(cx: &mut TestAppContext) {
    image_is_on_top(CardShape::Landscape, true, cx);
}

#[gpui::test]
fn a_poster_shows_its_picture_above_its_caption_in_a_row(cx: &mut TestAppContext) {
    image_is_on_top(CardShape::Poster, true, cx);
}

#[gpui::test]
fn a_wide_card_does_not_move_under_the_pointer_outside_a_row(cx: &mut TestAppContext) {
    image_is_on_top(CardShape::Landscape, false, cx);
}

#[gpui::test]
fn a_poster_does_not_move_under_the_pointer_outside_a_row(cx: &mut TestAppContext) {
    image_is_on_top(CardShape::Poster, false, cx);
}

/// Une carte à qui il n'arrive rien tient sa place hors champ, et se porte avec sa page. Le 24/12, un halo rendu pour tout
/// titre l'en empêchait : une grille redessinait toutes ses cartes à chaque image.
#[gpui::test]
fn a_card_nobody_looks_at_is_at_rest(cx: &mut TestAppContext) {
    cx.update(init);
    let (shelf, cx) = cx.add_window_view(|_, cx| {
        let title = OutsideTitle {
            key: "movie:1".into(),
            name: "Un film".into(),
            ..OutsideTitle::default()
        };
        let mut model = title.model();
        model.item.id = "0123456789abcdef".into();
        let card = cx.new(|cx| TitleCard::new(model, CardShape::Poster, cx));
        card.update(cx, |card, cx| card.set_width(px(WIDTH), cx));
        Shelf { card }
    });
    cx.run_until_parked();
    let waits = cx.update(|_, cx| shelf.read(cx).card.read(cx).away(cx).is_some());
    assert!(waits, "dessinée une fois, sa place suffit");
}
