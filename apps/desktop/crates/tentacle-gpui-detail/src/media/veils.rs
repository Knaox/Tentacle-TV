//! LES VOILES de la boîte image (`DETAIL_STAGE_LAYERS`) : la diagonale, le haut, le bas, le foyer —
//! valeurs de `theme/surfaces.css` et `theme/scrims.css`, rastérisés en UNE image (`paint::scrim`).
use std::sync::Arc;

use gpui::{App, RenderImage, Window};
use tentacle_gpui_kit::theme::{self, ThemeMode};

use super::geometry::Geometry;
use crate::paint::gradient::{At, Layer, Rgba, Shape, stop};
use crate::paint::scrim::{ScrimCache, ScrimKey};

/// `rgba(var(--scrim-media-rgb), a)` : noir dans les deux schémas.
fn veil(alpha: f32) -> Rgba {
    [0.0, 0.0, 0.0, alpha]
}

/// Les voiles de la boîte image (`DETAIL_STAGE_LAYERS`), dans l'ordre de peinture — valeurs de
/// `theme/surfaces.css` et `theme/scrims.css`, sombre puis clair.
fn stage_layers(width: f32, height: f32, light: bool, fallback: bool) -> Vec<Layer> {
    let full = |shape: Shape, stops| Layer {
        shape,
        stops,
        x: 0.0,
        y: 0.0,
        width,
        height,
    };
    // `--detail-scrim-diagonal` : 72°, 0 % · 30 % · 52 % · 74 %.
    let diagonal = if light { [0.6, 0.34, 0.12] } else { [0.86, 0.5, 0.18] };
    // `--detail-scrim-top` : du haut vers rien, sur 160 px (`h-40`).
    let top = if light { 0.38 } else { 0.55 };
    // `--detail-scrim-bottom` : les 70 % du bas de la boîte.
    let page = theme::palette_of(ThemeMode::Dark).surface_0;
    let bottom = if light {
        vec![
            stop(veil(0.0), At::Part(0.0)),
            stop(veil(0.12), At::Part(0.26)),
            stop(veil(0.32), At::Part(0.5)),
            stop(veil(0.54), At::Part(0.76)),
            stop(veil(0.7), At::Part(1.0)),
        ]
    } else {
        vec![
            stop(veil(0.0), At::Part(0.0)),
            stop(veil(0.14), At::Part(0.2)),
            stop(veil(0.36), At::Part(0.44)),
            stop(veil(0.64), At::Part(0.68)),
            stop(veil(0.88), At::Part(0.88)),
            // `#0B0B0C` : la page sombre, où le décor finit de se fondre.
            stop([page.r, page.g, page.b, 1.0], At::Part(1.0)),
        ]
    };
    // `--detail-stage-focus` : radial 70 % × 62 % à (16 %, 90 %), 0 % · 45 % · 78 %.
    let focus = if light { [0.62, 0.34] } else { [0.58, 0.3] };
    // Sans décor (titre sans images, image en échec) : le repli de marque, jamais un aplat vide —
    // `DETAIL_STAGE_FALLBACK_BACKGROUND` : `#131315`, un radial `#242428` (70 % × 80 % à 78 % 20 %).
    let mut layers = Vec::new();
    if fallback {
        let lit = theme::hex(0x242428);
        layers.push(full(
            Shape::Radial {
                rx: 0.7,
                ry: 0.8,
                cx: 0.78,
                cy: 0.2,
            },
            vec![
                stop([lit.r, lit.g, lit.b, 1.0], At::Part(0.0)),
                stop([lit.r, lit.g, lit.b, 0.0], At::Part(0.72)),
            ],
        ));
    }
    layers.extend([
        full(
            Shape::Linear { angle_deg: 72.0 },
            vec![
                stop(veil(diagonal[0]), At::Part(0.0)),
                stop(veil(diagonal[1]), At::Part(0.3)),
                stop(veil(diagonal[2]), At::Part(0.52)),
                stop(veil(0.0), At::Part(0.74)),
            ],
        ),
        Layer {
            shape: Shape::Linear { angle_deg: 180.0 },
            stops: vec![stop(veil(top), At::Part(0.0)), stop(veil(0.0), At::Part(1.0))],
            x: 0.0,
            y: 0.0,
            width,
            height: 160.0,
        },
        Layer {
            shape: Shape::Linear { angle_deg: 180.0 },
            stops: bottom,
            x: 0.0,
            y: height * 0.3,
            width,
            height: height * 0.7,
        },
        full(
            Shape::Radial {
                rx: 0.7,
                ry: 0.62,
                cx: 0.16,
                cy: 0.9,
            },
            vec![
                stop(veil(focus[0]), At::Part(0.0)),
                stop(veil(focus[1]), At::Part(0.45)),
                stop(veil(0.0), At::Part(0.78)),
            ],
        ),
    ]);
    layers
}

/// L'image des voiles de la boîte, refaite seulement quand la fenêtre ou le thème changent.
pub fn scrim_image(
    cache: &mut ScrimCache,
    geometry: &Geometry,
    fallback: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    let key = ScrimKey {
        width: geometry.picture_width().round() as u32,
        height: geometry.box_height.round() as u32,
        tag: u32::from(geometry.light) | (u32::from(fallback) << 1),
    };
    let (width, height, light) = (geometry.picture_width(), geometry.box_height, geometry.light);
    cache.get(key, || stage_layers(width, height, light, fallback), window, cx)
}
