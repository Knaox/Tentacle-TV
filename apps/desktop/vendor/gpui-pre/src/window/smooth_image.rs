//! TENTACLE (retouche n° 3) : une image AGRANDIE dans sa boîte, continûment, en UNE passe.
//!
//! `paint_image` découpe la case de l'image en texels ENTIERS : un zoom lent avance par à-coups. On le peignait
//! donc quatre fois, en découpes voisines fondues (`kit/images/glide.rs`) — quatre plein cadre par image pour le
//! travelling d'une scène. Ici la case entière se pose à la place exacte qu'elle aurait sans boîte, sans arrondi, et
//! la boîte la rogne : l'échantillonnage bilinéaire de la carte graphique fait le reste. Coins droits seulement :
//! ceux d'une image arrondie suivent les bords de ce qui est peint, qui sont ici hors de la boîte.
use std::borrow::Cow;
use std::sync::Arc;

use anyhow::Result;

use super::Window;
use crate::{Bounds, ContentMask, Corners, Pixels, PolychromeSprite, RenderImage, assets::RenderImageParams};

impl Window {
    /// Peint `data` entière en `image_bounds`, vue à travers `bounds`.
    pub fn paint_image_through(
        &mut self,
        bounds: Bounds<Pixels>,
        image_bounds: Bounds<Pixels>,
        data: Arc<RenderImage>,
        frame_index: usize,
    ) -> Result<()> {
        self.invalidator.debug_assert_paint();
        let seen = bounds.intersect(&image_bounds);
        if seen.size.width <= Pixels::ZERO || seen.size.height <= Pixels::ZERO {
            return Ok(());
        }
        self.keep_image(data.id);
        let params = RenderImageParams {
            image_id: data.id,
            frame_index,
        };
        let tile = self.sprite_atlas.get_or_insert_with(params.into(), &mut || {
            let pixels = data.as_bytes(frame_index).map(Cow::Borrowed);
            Ok(pixels.map(|pixels| (data.size(frame_index), pixels)))
        })?;
        let Some(tile) = tile else { return Ok(()) };
        let mask = self.snapped_content_mask().bounds;
        let opacity = self.element_opacity();
        let sprite = PolychromeSprite {
            order: 0,
            pad: 0,
            grayscale: false.into(),
            bounds: image_bounds.scale(self.scale_factor()),
            content_mask: ContentMask {
                bounds: mask.intersect(&self.snap_bounds(seen)),
            },
            corner_radii: Corners::default(),
            tile,
            opacity,
        };
        self.next_frame.scene.insert_primitive(sprite);
        Ok(())
    }
}
