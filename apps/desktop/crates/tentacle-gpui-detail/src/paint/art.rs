//! Les IMAGES de la scène (décor, affiche, logo), par le cache du kit (`images::pipeline`) mais
//! PEINTES ici : la scène a besoin du cadrage du CSS (`object-position: center 30%`, un logo
//! `object-contain object-left`) et de savoir QUAND elles sont décodées — la fiche ne se montre
//! qu'avec elles (`detailArrival.ts`). Besoin déposé au socle (`ImageBox` : `object_position`, état).
use std::sync::Arc;

use gpui::{App, Bounds, Corners, IntoElement, Pixels, RenderImage, Size, Styled, Window, canvas, point, px, size};
use tentacle_gpui_kit::{arrival, images, theme};

/// Où en est une image de la scène.
#[derive(Clone)]
pub enum Art {
    /// Le titre n'en a pas.
    Missing,
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

impl Art {
    /// Demande l'image (au rendu : elle reste « en service » tant qu'on la redemande).
    pub fn fetch(url: Option<&str>, window: &mut Window, cx: &mut App) -> Self {
        let Some(url) = url else {
            return Art::Missing;
        };
        let pipeline = images::pipeline(cx);
        match pipeline.update(cx, |pipeline, cx| pipeline.fetch(url.to_owned(), window, cx)) {
            None => Art::Loading,
            Some(Ok(image)) => Art::Ready(image),
            Some(Err(_)) => Art::Failed,
        }
    }

    /// Plus rien à attendre d'elle (`ArtState` ≠ `pending`) : prête, absente ou en échec.
    pub fn settled(&self) -> bool {
        !matches!(self, Art::Loading)
    }

    pub fn image(&self) -> Option<&Arc<RenderImage>> {
        match self {
            Art::Ready(image) => Some(image),
            _ => None,
        }
    }

    /// Largeur sur hauteur de l'image décodée.
    pub fn aspect(&self) -> Option<f32> {
        let pixels = self.image()?.size(0);
        (pixels.height.0 > 0).then(|| pixels.width.0 as f32 / pixels.height.0 as f32)
    }
}

/// Où poser l'image entière pour qu'elle COUVRE la boîte (`object-fit: cover`), cadrée à
/// (`focus_x`, `focus_y`) — les parts de `object-position` (0,5 : centre).
pub fn cover_bounds(boxed: Bounds<Pixels>, image: Size<f32>, focus_x: f32, focus_y: f32) -> Bounds<Pixels> {
    let (bw, bh) = (f32::from(boxed.size.width), f32::from(boxed.size.height));
    if image.width <= 0.0 || image.height <= 0.0 || bw <= 0.0 || bh <= 0.0 {
        return boxed;
    }
    let scale = (bw / image.width).max(bh / image.height);
    let (w, h) = (image.width * scale, image.height * scale);
    Bounds::new(
        point(
            boxed.origin.x + px((bw - w) * focus_x),
            boxed.origin.y + px((bh - h) * focus_y),
        ),
        size(px(w), px(h)),
    )
}

/// Où poser l'image entière pour qu'elle TIENNE dans la boîte (`object-fit: contain`), calée à
/// gauche et en bas (`object-left`, la boîte épousant sa hauteur).
pub fn contain_left_bounds(boxed: Bounds<Pixels>, image: Size<f32>) -> Bounds<Pixels> {
    let (bw, bh) = (f32::from(boxed.size.width), f32::from(boxed.size.height));
    if image.width <= 0.0 || image.height <= 0.0 || bw <= 0.0 || bh <= 0.0 {
        return boxed;
    }
    let scale = (bw / image.width).min(bh / image.height);
    let (w, h) = (image.width * scale, image.height * scale);
    Bounds::new(
        point(boxed.origin.x, boxed.origin.y + px((bh - h) / 2.0)),
        size(px(w), px(h)),
    )
}

/// Comment cadrer l'image dans sa boîte.
#[derive(Clone, Copy)]
pub enum Fit {
    Cover { focus_x: f32, focus_y: f32 },
    ContainLeft,
}

/// L'élément qui peint l'image sur toute sa boîte (`absolute`), coins arrondis compris.
pub fn painted(image: Arc<RenderImage>, url: String, fit: Fit, radii: Corners<Pixels>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, cx: &mut App| {
            let pixels = image.size(0).map(|v| v.0 as f32);
            let target = match fit {
                Fit::Cover { focus_x, focus_y } => cover_bounds(bounds, pixels, focus_x, focus_y),
                Fit::ContainLeft => contain_left_bounds(bounds, pixels),
            };
            if window.paint_image(bounds, target, radii, image, 0, false).is_ok() {
                // Dans l'atlas : le cache peut rendre sa copie processeur.
                let pipeline = images::pipeline(cx);
                pipeline.update(cx, |pipeline, _| pipeline.mark_painted(&url));
            }
        },
    )
    .absolute()
    .size_full()
}

/// Dit à la coquille où cette image est peinte : la carte cliquée grandit jusqu'à elle, et la page s'y replie
/// (`kit::arrival::Picture`). À poser dans la boîte où elle se VOIT ; `zoom` : ce dont elle en déborde.
pub fn told(image: Arc<RenderImage>, (focus_x, focus_y): (f32, f32), zoom: f32) -> impl IntoElement {
    let ground = theme::palette().surface_0;
    canvas(
        move |bounds, window, _| {
            let over = Bounds::centered_at(bounds.center(), bounds.size.map(|side| side * zoom));
            let pixels = image.size(0).map(|side| side.0 as f32);
            let across = size(window.viewport_size().width, bounds.size.height);
            arrival::show_picture(arrival::Picture {
                whole: cover_bounds(over, pixels, focus_x, focus_y),
                scene: Bounds::new(point(px(0.0), bounds.origin.y), across),
                bounds,
                image,
                ground,
                film: false,
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(10.0), px(20.0)), size(px(w), px(h)))
    }

    #[test]
    fn couvrir_cadre_au_tiers_haut() {
        // Un 16:9 dans la boîte de la scène (1432 × 1160) : la hauteur commande, le surplus de
        // largeur se partage à parts égales (centre).
        let target = cover_bounds(boxed(1432.0, 1160.0), size(1920.0, 1080.0), 0.5, 0.3);
        assert_eq!(f32::from(target.size.height), 1160.0);
        let width = f32::from(target.size.width);
        assert!((width - 2062.2).abs() < 0.1);
        assert!((f32::from(target.origin.x) - (10.0 + (1432.0 - width) / 2.0)).abs() < 0.01);
        // Une boîte plus large que l'image : c'est la hauteur qui dépasse, cadrée à 30 %.
        let target = cover_bounds(boxed(2000.0, 500.0), size(1000.0, 1000.0), 0.5, 0.3);
        assert_eq!(f32::from(target.size.height), 2000.0);
        assert!((f32::from(target.origin.y) - (20.0 - 1500.0 * 0.3)).abs() < 0.01);
    }

    #[test]
    fn tenir_cale_a_gauche() {
        let target = contain_left_bounds(boxed(576.0, 176.0), size(800.0, 400.0));
        assert_eq!(f32::from(target.origin.x), 10.0);
        assert_eq!(f32::from(target.size.height), 176.0);
        assert_eq!(f32::from(target.size.width), 352.0);
    }
}
