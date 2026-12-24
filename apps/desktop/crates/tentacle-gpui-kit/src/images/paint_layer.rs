//! Une COUCHE d'image de la boîte (`ImageBox`) : demandée au cache à la mise en place, peinte à
//! la peinture. Une image zoomée en peint deux, à deux découpes voisines (`glide.rs`, F-4).
use gpui::{Bounds, Corners, Entity, IntoElement, Pixels, Styled, canvas, point, size};

use super::approach::shown;
use super::fit::{cover_bounds, fit_bounds, texel_zoom};
use super::image_box::NearState;

/// Ce que chaque couche d'une boîte partage.
pub(super) struct Layer {
    pub uri: String,
    /// La case d'une planche (colonnes, lignes, colonne, ligne).
    pub cell: Option<[f32; 4]>,
    pub contain: bool,
    pub left: bool,
    pub corners: Corners<Pixels>,
    pub zoom: f32,
    /// Floutée : décodée plus petite de trois rayons, le flou la rend à la boîte (`cache_uri`) — elle
    /// la remplit telle quelle.
    pub blurred: bool,
}

impl Layer {
    /// La couche, au zoom de chaque axe donné (`None` : le zoom de la boîte, arrondi au texel —
    /// D-22). `record` : la boîte où relever la taille de l'image (la couche du dessous seule).
    pub fn paint(&self, zooms: Option<(f32, f32)>, record: Option<Entity<NearState>>) -> impl IntoElement + use<> {
        let (fetch_uri, uri) = (self.uri.clone(), self.uri.clone());
        let (cell, contain, left, corners, zoom) = (self.cell, self.contain, self.left, self.corners, self.zoom);
        let blurred = self.blurred;
        canvas(
            move |bounds, window, cx| {
                // À l'écran (et pas seulement à l'approche) : elle retient l'arrivée de sa page.
                let on_screen = shown(bounds, window.content_mask().bounds);
                let pipeline = super::pipeline(cx);
                pipeline
                    .update(cx, |pipeline, cx| {
                        pipeline.fetch_in_view(fetch_uri, on_screen, window, cx)
                    })
                    .and_then(Result::ok)
            },
            move |bounds, image, window, cx| {
                let Some(image) = image else {
                    return;
                };
                let pixels = image.size(0).map(|v| v.0 as f32);
                if let Some(state) = &record {
                    let texels = (pixels.width, pixels.height);
                    if state.read(cx).texels != Some(texels) {
                        state.update(cx, |state, _| state.texels = Some(texels));
                    }
                }
                if let Some([columns, rows, col, row]) = cell {
                    // La planche derrière la boîte, sa case sous elle.
                    let sheet = Bounds::new(
                        point(
                            bounds.origin.x - bounds.size.width * col,
                            bounds.origin.y - bounds.size.height * row,
                        ),
                        size(bounds.size.width * columns, bounds.size.height * rows),
                    );
                    if window.paint_image(bounds, sheet, corners, image, 0, false).is_ok() {
                        let pipeline = super::pipeline(cx);
                        pipeline.update(cx, |pipeline, _| pipeline.mark_painted(&uri));
                    }
                    return;
                }
                let target = fit_bounds(bounds, pixels, contain, left);
                let radii = if contain { Corners::default() } else { corners };
                // Recadrée : jamais déformée, même si ses proportions ne sont pas celles de la boîte.
                let base = if contain || blurred {
                    target
                } else {
                    cover_bounds(target, pixels)
                };
                // Zoomée, l'image déborde de sa boîte autour de son centre ; la boîte la coupe.
                // Le zoom est arrondi au texel, axe par axe : sinon l'image vibre (D-22).
                let (zoom_x, zoom_y) =
                    zooms.unwrap_or_else(|| (texel_zoom(zoom, pixels.width), texel_zoom(zoom, pixels.height)));
                let grown = size(base.size.width * zoom_x, base.size.height * zoom_y);
                let placed = Bounds::new(
                    point(
                        base.origin.x - (grown.width - base.size.width) / 2.0,
                        base.origin.y - (grown.height - base.size.height) / 2.0,
                    ),
                    grown,
                );
                if window.paint_image(target, placed, radii, image, 0, false).is_ok() {
                    let pipeline = super::pipeline(cx);
                    pipeline.update(cx, |pipeline, _| pipeline.mark_painted(&uri));
                }
            },
        )
        .absolute()
        .size_full()
    }

    /// L'image agrandie à son zoom EXACT, vue à travers sa boîte (`Window::paint_image_through`) : une passe, là où
    /// `paint` n'avance que d'un texel à la fois. Coins droits, `cover`.
    pub fn paint_through(&self, record: Option<Entity<NearState>>) -> impl IntoElement + use<> {
        let (fetch_uri, uri, zoom) = (self.uri.clone(), self.uri.clone(), self.zoom);
        canvas(
            move |bounds, window, cx| {
                let on_screen = shown(bounds, window.content_mask().bounds);
                let pipeline = super::pipeline(cx);
                let image = pipeline.update(cx, |pipeline, cx| {
                    pipeline.fetch_in_view(fetch_uri, on_screen, window, cx)
                });
                image.and_then(Result::ok)
            },
            move |bounds, image, window, cx| {
                let Some(image) = image else {
                    return;
                };
                let pixels = image.size(0).map(|v| v.0 as f32);
                if let Some(state) = &record {
                    let texels = Some((pixels.width, pixels.height));
                    if state.read(cx).texels != texels {
                        state.update(cx, |state, _| state.texels = texels);
                    }
                }
                let base = cover_bounds(bounds, pixels);
                let grown = size(base.size.width * zoom, base.size.height * zoom);
                let placed = Bounds::new(
                    point(
                        base.origin.x - (grown.width - base.size.width) / 2.0,
                        base.origin.y - (grown.height - base.size.height) / 2.0,
                    ),
                    grown,
                );
                if window.paint_image_through(bounds, placed, image, 0).is_ok() {
                    let pipeline = super::pipeline(cx);
                    pipeline.update(cx, |pipeline, _| pipeline.mark_painted(&uri));
                }
            },
        )
        .absolute()
        .size_full()
    }
}
