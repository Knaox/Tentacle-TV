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

/// Ce que son texte peut prendre.
pub fn room(window: &Window) -> f32 {
    f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(1000.0)
}

/// La scène, `content` posé à son pied. La page a dit `page::claim_dark_scene` : avec une image, la
/// scène est sombre dans les deux schémas et s'arrête net sur la page (`content` se construit DEDANS) ; sans
/// image, elle est la page elle-même.
pub fn scene(id: &str, image: Option<String>, content: impl FnOnce() -> Div, window: &Window, cx: &mut App) -> Div {
    if page::speaks() {
        // L'image couvre les lumières du fond ; sans elle, ce sont elles qui éclairent la page.
        let backdrop = if image.is_some() {
            Backdrop::Plain
        } else {
            Backdrop::Ours
        };
        ambient::set_backdrop(backdrop, cx);
    }
    page::scene_height(px(height(window)), cx);
    if image.is_some() {
        div()
            .relative()
            .w_full()
            .child(scoped(Scope::Dark, || stage(id, image, content(), window)))
            .children(shore::below(window))
    } else {
        stage(id, None, content(), window)
    }
}

/// La scène elle-même, aux couleurs du lieu où on la construit.
fn stage(id: &str, image: Option<String>, content: Div, window: &Window) -> Div {
    let tall = height(window);
    let wide = page::width(window) + page::bleed() + page::bleed_right();
    let text = scene_veil::TextHeight::default();
    let picture = image.map(|url| {
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            // Sous une image absente. En sombre, c'est déjà la couleur de la page.
            .bg(theme::palette().surface_0)
            .child(
                ImageBox::new(image_id(format!("offline-scene-{id}")), Some(url))
                    .display_size(size(wide, px(tall)))
                    .placeholder(Placeholder::None)
                    .eager(),
            )
            .child(scene_veil::scene(text.clone()))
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
