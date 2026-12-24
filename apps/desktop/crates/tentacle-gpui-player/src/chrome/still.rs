//! L'IMAGE FIXE du film, en pleine lumière, tant que sa vidéo n'est pas là : elle avance très lentement, puis se
//! range dans le cadre exact de la vidéo pendant qu'elle se fond sur elle — ni noir, ni saut.
//!
//! Peinte d'un seul geste (`paint_image`) à chaque image : ni mise en page, ni décodage.

use std::sync::Arc;

use gpui::{
    App, Bounds, Corners, Div, IntoElement, Pixels, Point, RenderImage, Rgba, Size, Styled, Window, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::*, px, size,
};
use tentacle_gpui_kit::motion;
use tentacle_gpui_kit::theme::{self, hex_alpha};

use super::tokens::{shade, vivid};

/// Les couleurs du film, sombres : sous son image, et seules quand il n'en a pas.
pub fn ground() -> Rgba {
    let vivid = vivid();
    // Sans couleur connue, un graphite, pas un gris clair.
    let coloured = theme::oklch::lch(vivid).chroma > 0.02;
    motion::mix_rgba(shade(1.0), vivid, if coloured { 0.34 } else { 0.13 })
}

/// Une couche : son image, son opacité.
#[derive(Clone)]
pub struct Still {
    pub image: Arc<RenderImage>,
    pub alpha: f32,
}

/// Ce que l'image devient avec le temps : de combien elle a grandi au bout de `age` secondes. Elle part de l'arrêt
/// (le voyage vient de la poser), n'arrive jamais tout à fait, et reste loin sous ce qu'un œil prendrait pour un
/// zoom : deux pour cent en cinq secondes.
pub fn drift(age: f32) -> f32 {
    let age = age.max(0.0);
    let run = age * age / (age + 1.6);
    1.0 + 0.07 * (1.0 - (-run / 11.0).exp())
}

/// Le cadre d'une vidéo de ce rapport dans la fenêtre : entière, centrée.
pub fn video_frame(area: Size<Pixels>, aspect: f32) -> Bounds<Pixels> {
    let (width, height) = (f32::from(area.width), f32::from(area.height));
    let side = if aspect <= 0.0 || !aspect.is_finite() {
        size(width, height)
    } else if width / height.max(1.0) > aspect {
        size(height * aspect, height)
    } else {
        size(width, width / aspect)
    };
    Bounds::centered_at(point(px(width / 2.0), px(height / 2.0)), side.map(px))
}

/// Entre deux cadres.
pub fn between(from: Bounds<Pixels>, to: Bounds<Pixels>, level: f32) -> Bounds<Pixels> {
    let mix = |a: Pixels, b: Pixels| a + (b - a) * level.clamp(0.0, 1.0);
    Bounds::new(
        point(mix(from.origin.x, to.origin.x), mix(from.origin.y, to.origin.y)),
        size(
            mix(from.size.width, to.size.width),
            mix(from.size.height, to.size.height),
        ),
    )
}

/// L'image couvre `cover`, agrandie de `scale` autour de son centre.
fn placed(image: &RenderImage, cover: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let pixels = image.size(0).map(|side| (side.0 as f32).max(1.0));
    let fit = (f32::from(cover.size.width) / pixels.width).max(f32::from(cover.size.height) / pixels.height) * scale;
    Bounds::centered_at(cover.center(), pixels.map(|side| px(side * fit)))
}

/// Une image en hauteur est une AFFICHE : ce film n'a pas de décor.
pub fn is_poster(image: &RenderImage) -> bool {
    let pixels = image.size(0);
    pixels.height.0 > pixels.width.0
}

/// Les couches, du fond vers le devant, dans `frame` (la fenêtre, ou le cadre de la vidéo quand elle arrive).
/// `ground` : les couleurs du film, sous l'image et tant qu'elle n'est pas là.
pub fn stills(layers: Vec<Still>, frame: Bounds<Pixels>, scale: f32, ground: Rgba) -> Div {
    let covered = layers.iter().any(|layer| layer.alpha >= 1.0);
    let light = linear_gradient(
        150.0,
        linear_color_stop(ground, 0.0),
        linear_color_stop(shade(1.0), 0.85),
    );
    let layers = layers.into_iter().map(|layer| {
        let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            let whole = placed(&layer.image, bounds, scale);
            let _ = window.paint_image(bounds, whole, Corners::default(), layer.image, 0, false);
        };
        div()
            .absolute()
            .inset_0()
            .opacity(layer.alpha)
            .child(canvas(|_, _, _| (), paint).absolute().size_full())
    });
    // Ce qui dépasse du cadre de la vidéo : le noir de ses bandes, comme elle.
    div().absolute().inset_0().bg(shade(1.0)).child(
        div()
            .absolute()
            .left(frame.origin.x)
            .top(frame.origin.y)
            .w(frame.size.width)
            .h(frame.size.height)
            .overflow_hidden()
            .when(!covered, |place| place.bg(light))
            .children(layers),
    )
}

/// L'affiche d'un film sans décor : entière, à droite, sur elle-même floutée.
pub fn standing(image: Arc<RenderImage>, area: Size<Pixels>, scale: f32) -> impl IntoElement {
    let pixels = image.size(0).map(|side| (side.0 as f32).max(1.0));
    let height = f32::from(area.height) * 0.66;
    let side = size(px(height * pixels.width / pixels.height), px(height));
    let center: Point<Pixels> = point(area.width * 0.74, area.height * 0.44);
    let place = Bounds::centered_at(center, side);
    div()
        .absolute()
        .left(place.origin.x)
        .top(place.origin.y)
        .w(side.width)
        .h(side.height)
        .rounded(px(20.0))
        .shadow(vec![gpui::BoxShadow {
            color: hex_alpha(0x000000, 0.55).into(),
            offset: point(px(0.0), px(24.0)),
            blur_radius: px(48.0),
            spread_radius: px(-8.0),
            inset: false,
        }])
        .child(
            canvas(
                |_, _, _| (),
                move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
                    let whole = placed(&image, bounds, scale);
                    let _ = window.paint_image(bounds, whole, Corners::all(px(20.0)), image, 0, false);
                },
            )
            .absolute()
            .size_full(),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_leaves_from_rest_and_never_runs_away() {
        assert_eq!(drift(0.0), 1.0);
        // Rien ne se voit bouger à la première image : pas de saut quand le voyage la pose.
        assert!(drift(1.0 / 60.0) - 1.0 < 0.00001);
        assert!(drift(5.0) > 1.015 && drift(5.0) < 1.03, "{}", drift(5.0));
        assert!(drift(600.0) <= 1.0701);
        assert!(drift(20.0) > drift(10.0));
    }

    #[test]
    fn the_frame_is_the_one_of_the_video() {
        let area = size(px(1440.0), px(900.0));
        let wide = video_frame(area, 16.0 / 9.0);
        assert_eq!(
            (f32::from(wide.size.width), f32::from(wide.size.height)),
            (1440.0, 810.0)
        );
        assert_eq!(f32::from(wide.origin.y), 45.0);
        let square = video_frame(area, 1.0);
        assert_eq!(
            (f32::from(square.size.width), f32::from(square.origin.x)),
            (900.0, 270.0)
        );
        // Un rapport inconnu : toute la fenêtre.
        assert_eq!(video_frame(area, 0.0).size, area);
        let window = Bounds::new(point(px(0.0), px(0.0)), area);
        assert_eq!(between(window, wide, 0.0), window);
        assert_eq!(between(window, wide, 1.0), wide);
    }
}
