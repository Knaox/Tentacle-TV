//! Un VOILE rastérisé (`gradient`), gardé tant que sa boîte et son thème ne changent pas, et
//! étiré par la carte graphique. La grille déborde d'un texel de chaque côté : le filtrage
//! bilinéaire d'un bord de tuile irait sinon lire ses voisines dans l'atlas.
use std::sync::Arc;

use gpui::{App, Bounds, Corners, IntoElement, Pixels, RenderImage, Styled, Window, canvas, point, px, size};
use tentacle_gpui_kit::images::render_image_from_bgra;

use super::gradient::{Grid, Layer, rasterize};

/// Un texel pour autant de points : un dégradé est lisse, l'étirement ne se voit pas.
pub const CELL: f32 = 4.0;

/// Ce qui fait qu'un voile est le même : sa boîte (en points entiers) et une marque libre (le thème).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrimKey {
    pub width: u32,
    pub height: u32,
    pub tag: u32,
}

/// Le voile en cours d'une vue : recalculé seulement quand sa clé change.
#[derive(Default)]
pub struct ScrimCache {
    current: Option<(ScrimKey, Arc<RenderImage>)>,
}

impl ScrimCache {
    /// L'image du voile pour cette clé ; `layers` n'est appelé que s'il faut la refaire.
    pub fn get(
        &mut self,
        key: ScrimKey,
        layers: impl FnOnce() -> Vec<Layer>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        if let Some((known, image)) = &self.current
            && *known == key
        {
            return Some(image.clone());
        }
        let columns = (key.width as f32 / CELL).ceil() as u32 + 2;
        let rows = (key.height as f32 / CELL).ceil() as u32 + 2;
        let grid = Grid {
            columns,
            rows,
            cell: CELL,
            origin_x: -CELL,
            origin_y: -CELL,
        };
        let pixels = rasterize(&layers(), grid, (key.width as f32, key.height as f32));
        let image = render_image_from_bgra(columns, rows, pixels)?;
        // L'ancienne tuile quitte l'atlas : une fenêtre qu'on redimensionne n'en empile pas.
        if let Some((_, old)) = self.current.replace((key, image.clone())) {
            cx.drop_image(old, Some(window));
        }
        Some(image)
    }

    /// La vue s'en va : sa tuile aussi.
    pub fn release(&mut self, cx: &mut App) {
        if let Some((_, old)) = self.current.take() {
            cx.drop_image(old, None);
        }
    }
}

/// L'élément qui peint une texture de `cell` points par texel sur toute sa boîte (à poser en
/// `absolute`, à la taille de la clé) — la grille déborde d'un texel de chaque côté.
pub fn scrim(image: Arc<RenderImage>, cell: f32, radii: Corners<Pixels>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            let texels = image.size(0);
            let spread = Bounds::new(
                point(bounds.origin.x - px(cell), bounds.origin.y - px(cell)),
                size(px(texels.width.0 as f32 * cell), px(texels.height.0 as f32 * cell)),
            );
            let _ = window.paint_image(bounds, spread, radii, image, 0, false);
        },
    )
    .absolute()
    .size_full()
}
