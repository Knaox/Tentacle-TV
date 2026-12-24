//! LA SCÈNE des pages de l'appareil : celle d'une fiche (`tentacle-gpui-detail`), nourrie de ce que le
//! disque garde. L'image du titre passe sous la colonne et se fond dans la couleur du film.
use gpui::{App, Div, Window, div, prelude::*, px, size};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::paint::{scene_veil, shore};
use tentacle_gpui_kit::theme::{self, Scope, scoped};
use tentacle_gpui_kit::title_logo::{FilmTitle, film_title};

/// La hauteur de la scène : neuf dixièmes de la fenêtre.
pub fn height(window: &Window) -> f32 {
    (f32::from(page::height(window)) * 0.9).max(600.0)
}

/// La part de la scène que prend une affiche.
const POSTER_SHARE: f32 = 0.5;
/// Et son agrandissement, celui des fiches : ses marges n'y sont plus.
const POSTER_ZOOM: f32 = 1.25;

/// Ce que son texte peut prendre.
pub fn room(window: &Window) -> f32 {
    f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(1000.0)
}

/// Ce qui fait l'image d'une scène.
#[derive(Clone, Debug, Default)]
pub struct Picture {
    /// Le décor, plein cadre.
    pub image: Option<String>,
    /// Celui d'avant, dessous, le temps que le nouveau paraisse.
    pub before: Option<String>,
    /// Sans décor, l'affiche tient la droite de la scène et sort du noir.
    pub poster: Option<String>,
}

/// La scène d'une fiche, `content` posé à son pied. La page a dit `page::claim_dark_scene` : avec une image, la
/// scène est sombre dans les deux schémas et s'arrête net sur la page (`content` se construit DEDANS) ; sans
/// image, elle est la page elle-même.
pub fn scene(id: &str, image: Option<String>, content: impl FnOnce() -> Div, window: &Window, cx: &mut App) -> Div {
    let picture = Picture {
        image,
        ..Picture::default()
    };
    let tall = height(window);
    light(pictured(&picture), cx);
    page::scene_height(px(tall), cx);
    staged(id, picture, tall, content, window)
}

pub fn pictured(picture: &Picture) -> bool {
    picture.image.is_some() || picture.poster.is_some()
}

/// Une image couvre les lumières du fond ; sans elle, ce sont elles qui éclairent la page.
fn light(pictured: bool, cx: &mut App) {
    if page::speaks() {
        ambient::set_backdrop(if pictured { Backdrop::Plain } else { Backdrop::Ours }, cx);
    }
}

/// Ce que la coquille doit savoir d'une scène haute de `tall`, ou qu'il n'y en a pas : la page est alors claire en
/// clair jusqu'en haut, colonne comprise.
pub fn tell(tall: Option<f32>, cx: &mut App) {
    light(tall.is_some(), cx);
    page::scene_height(px(tall.unwrap_or(1.0)), cx);
}

/// La scène, sans rien dire à la coquille.
pub fn staged(id: &str, picture: Picture, tall: f32, content: impl FnOnce() -> Div, window: &Window) -> Div {
    if pictured(&picture) {
        div()
            .relative()
            .w_full()
            .child(scoped(Scope::Dark, || stage(id, picture, tall, content(), window)))
            .children(shore::below(window))
    } else {
        stage(id, picture, tall, content(), window)
    }
}

/// La scène elle-même, aux couleurs du lieu où on la construit.
fn stage(id: &str, picture: Picture, tall: f32, content: Div, window: &Window) -> Div {
    let wide = page::width(window) + page::bleed() + page::bleed_right();
    let text = scene_veil::TextHeight::default();
    // Une boîte par adresse : une image qui en remplace une autre paraît en fondu par-dessus elle.
    let layer = |url: String, room: f32, zoom: f32| {
        let id = image_id(format!("offline-scene-{id}-{url}"));
        div().absolute().top_0().right_0().h_full().w(px(room)).child(
            ImageBox::new(id, Some(url))
                .display_size(size(px(room), px(tall)))
                .placeholder(Placeholder::None)
                .zoom(zoom)
                .eager(),
        )
    };
    let whole = f32::from(wide);
    let poster = picture.poster.clone().filter(|_| picture.image.is_none()).map(|url| {
        let room = (whole * POSTER_SHARE).round();
        layer(url, room, POSTER_ZOOM).child(scene_veil::poster(text.clone()))
    });
    let covered = picture.image.is_some();
    let picture = pictured(&picture).then(|| {
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            // Sous une image absente. En sombre, c'est déjà la couleur de la page.
            .bg(theme::palette().surface_0)
            .children(picture.before.filter(|_| covered).map(|url| layer(url, whole, 1.0)))
            .children(picture.image.map(|url| layer(url, whole, 1.0)))
            .children(poster)
            .when(covered, |scene| scene.child(scene_veil::scene(text.clone())))
    });
    div()
        .relative()
        .w_full()
        .min_h(px(tall))
        .flex()
        .flex_col()
        .justify_end()
        .pt(px(120.0))
        .pb(px(34.0))
        .pl(page::bleed() + page::PAD_LEFT)
        .pr(page::bleed_right() + page::PAD_RIGHT)
        .children(picture)
        .child(content.relative().child(scene_veil::measure(&text)))
}

/// Le titre d'une scène : le logo que l'appareil a gardé avec le titre `item_id`, sinon son nom, géant.
pub fn headline(item_id: &str, name: String, lines: usize, window: &Window) -> FilmTitle {
    let logo = super::data::art(item_id, &["logo.png"]);
    let written = title(name.clone(), TitleSize::D0)
        .max_width(px(room(window)))
        .lines(lines);
    film_title("offline", name, logo.as_deref(), written).room(px(room(window)))
}

/// Un contenu aux marges d'une page à scène.
pub fn framed(body: Div) -> Div {
    div()
        .w_full()
        .pl(page::bleed() + page::PAD_LEFT)
        .pr(page::bleed_right() + page::PAD_RIGHT)
        .child(body)
}
