//! L'AFFICHE QUI REPREND SES COULEURS : ce qui n'est pas encore là est en gris et en retrait ; la couleur monte du
//! pied à mesure que l'élément arrive, un trait vif à la frontière. Générique : une part de 0 à 1, une image.
use gpui::{Context, Div, div, prelude::*, px, size};
use tentacle_client::ViewImage;
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::theme;

use crate::pane::Pane;
use crate::{look, media};

/// Le retrait de la part qui n'est pas arrivée.
const DIM: f32 = 0.5;
/// Le trait de la frontière.
const LINE: f32 = 3.0;
/// Un gris, à un centième près : 0 veut dire « aucune saturation demandée » dans le cache des images.
const GRAY: f32 = 0.01;

/// La hauteur en couleurs d'un cadre haut de `height`, au demi-point : rien ne tremble d'une seconde à l'autre. PUR,
/// testé.
fn lit_height(height: f32, share: f32) -> f32 {
    (height * share.clamp(0.0, 1.0) * 2.0).round() / 2.0
}

impl Pane {
    /// `share` : ce que l'élément a déjà de ses couleurs. Le cadre fait `frame` ; les couleurs du lieu (le trait) sont
    /// celles de la portée où l'on dessine.
    pub(super) fn revealed_image(
        &mut self,
        scope: &str,
        image: &ViewImage,
        (width, height): (f32, f32),
        clip: CardClip,
        share: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let full = size(px(width), px(height));
        let lit = lit_height(height, share);
        let picture = |suffix: &str, cx: &mut Context<Self>| {
            clip.image(media::image_box(look::id(scope, suffix), image, full, cx))
        };
        let mut frame = div().absolute().inset_0().rounded(clip.radius()).bg(p.surface_2);
        if lit < height {
            frame = frame
                .child(picture("gray", cx).saturate(GRAY))
                .child(clip.fill().bg(theme::scrim_media(DIM)));
        }
        if lit > 0.0 {
            let colors = div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(height))
                .child(picture("lit", cx));
            frame = frame.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(lit))
                    .overflow_hidden()
                    .child(colors),
            );
        }
        frame.when(lit > LINE && lit < height - LINE, |frame| {
            frame.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(lit - LINE / 2.0))
                    .h(px(LINE))
                    .bg(p.accent),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::lit_height;

    #[test]
    fn the_colors_rise_with_what_has_arrived() {
        assert_eq!(lit_height(300.0, 0.0), 0.0);
        assert_eq!(lit_height(300.0, 0.5), 150.0);
        assert_eq!(lit_height(300.0, 1.4), 300.0);
        // Une seconde de plus sur une longue arrivée ne bouge pas l'image d'un demi-point.
        assert_eq!(lit_height(300.0, 0.7200), lit_height(300.0, 0.7203));
    }
}
