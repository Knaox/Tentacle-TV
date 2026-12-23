//! LA SCÈNE des pages de l'appareil : celle d'une fiche (`tentacle-gpui-detail`), nourrie de ce que le
//! disque garde. L'image du titre passe sous la colonne et se fond dans la couleur du film.
use gpui::{App, Div, Window, div, prelude::*, px, size};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};

// Les voiles sont ceux de la fiche, le même fichier : une zone ne dépend pas d'une autre. À monter au kit
// (demande déposée à `socle-suite`, vague 2 de « Mue »).
#[path = "../../../tentacle-gpui-detail/src/paint/veil.rs"]
#[allow(dead_code)]
mod veil;

/// La hauteur de la scène : neuf dixièmes de la fenêtre.
pub fn height(window: &Window) -> f32 {
    (f32::from(page::height(window)) * 0.9).max(600.0)
}

/// Ce que son texte peut prendre.
pub fn room(window: &Window) -> f32 {
    f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(1000.0)
}

/// La scène, `content` posé à son pied. La page a dit `page::claim_bleed`.
pub fn scene(id: &str, image: Option<String>, content: Div, window: &Window, cx: &mut App) -> Div {
    if page::speaks() {
        // L'image couvre les lumières du fond ; sans elle, ce sont elles qui éclairent la page.
        let backdrop = if image.is_some() {
            Backdrop::Plain
        } else {
            Backdrop::Ours
        };
        ambient::set_backdrop(backdrop, cx);
    }
    let tall = height(window);
    let wide = page::width(window) + page::bleed() + page::bleed_right();
    let text = veil::TextHeight::default();
    let picture = image.map(|url| {
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .child(
                ImageBox::new(image_id(format!("offline-scene-{id}")), Some(url))
                    .display_size(size(wide, px(tall)))
                    .placeholder(Placeholder::None)
                    .eager(),
            )
            .child(veil::scene(text.clone()))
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
        .child(content.relative().child(veil::measure(&text)))
}

/// Un contenu aux marges d'une page à scène.
pub fn framed(body: Div) -> Div {
    div()
        .w_full()
        .pl(page::bleed() + page::PAD_LEFT)
        .pr(page::bleed_right() + page::PAD_RIGHT)
        .child(body)
}
