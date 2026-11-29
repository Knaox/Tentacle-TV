//! La PLACE de la mini-carte d'aperçu — géométrie pure, portée à l'identique de
//! `apps/web/src/components/cards/preview/previewPlacement.ts` (les raisons de chaque
//! valeur y sont écrites) : une taille par fenêtre (≈ 23 % de sa largeur, entre 300 et
//! 560 px, jamais moins de 1,2 × la carte), la vidéo 16:9 en haut et le bandeau dessous,
//! centrée sur la carte et rentrée dans la fenêtre (16 px de marge, sous la barre du haut),
//! et le DÉPART de son entrée (la carte elle-même).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const PREVIEW_MARGIN: f64 = 16.0;
pub const PREVIEW_ASPECT: f64 = 16.0 / 9.0;
pub const PREVIEW_SCREEN_SHARE: f64 = 0.23;
pub const PREVIEW_MIN_GROWTH: f64 = 1.2;
pub const PREVIEW_COVER_PX: f64 = 8.0;
pub const PREVIEW_MIN_WIDTH: f64 = 300.0;
pub const PREVIEW_MAX_WIDTH: f64 = 560.0;
/// La vignette moyenne d'une rangée (`EPISODE_WIDTH.md`, `EPISODE_VW`) : une affiche grandit depuis elle.
const EPISODE_MD: (f64, f64) = (280.0, 400.0);
const EPISODE_VW: f64 = 24.0;
const PANEL_STOPS: [(f64, f64); 3] = [(288.0, 128.0), (400.0, 156.0), (560.0, 188.0)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewShape")]
pub enum PreviewShape {
    Poster,
    Landscape,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[ts(export, rename = "DiscoveryPreviewRect")]
pub struct PreviewRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewViewport")]
pub struct PreviewViewport {
    pub width: f64,
    pub height: f64,
    /// Le bas de la barre du haut (0 sans barre).
    #[serde(default)]
    pub safe_top: f64,
}

/// La transformation de départ : translation (px) puis échelle, origine au centre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[ts(export, rename = "DiscoveryPreviewFrom")]
pub struct PreviewFrom {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewPlacement")]
pub struct PreviewPlacement {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    /// La vidéo, en haut ; le reste est le bandeau.
    pub video_height: f64,
    pub from: PreviewFrom,
    /// `from` écrite pour la feuille (`--preview-from`).
    pub from_transform: String,
}

/// `previewPanelHeight` : linéaire entre les points relevés, constante au-delà.
pub fn panel_height(width: f64) -> f64 {
    let (first, last) = (PANEL_STOPS[0], PANEL_STOPS[PANEL_STOPS.len() - 1]);
    if width <= first.0 {
        return first.1;
    }
    if width >= last.0 {
        return last.1;
    }
    for pair in PANEL_STOPS.windows(2) {
        let ((w0, h0), (w1, h1)) = (pair[0], pair[1]);
        if width <= w1 {
            return (h0 + (width - w0) / (w1 - w0) * (h1 - h0)).round();
        }
    }
    last.1
}

/// `previewWidthFor`.
pub fn width_for(card_width: f64, viewport_width: f64, shape: PreviewShape) -> f64 {
    let ideal = (viewport_width * EPISODE_VW / 100.0).clamp(EPISODE_MD.0, EPISODE_MD.1);
    let base = match shape {
        PreviewShape::Poster => card_width.max(ideal),
        PreviewShape::Landscape => card_width,
    };
    let wanted = (viewport_width * PREVIEW_SCREEN_SHARE).max(base * PREVIEW_MIN_GROWTH);
    wanted.clamp(PREVIEW_MIN_WIDTH, PREVIEW_MAX_WIDTH)
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

/// `placePreview` ; `None` : rien à ancrer.
pub fn place_preview(
    anchor: PreviewRect,
    shape: PreviewShape,
    viewport: PreviewViewport,
    start: Option<PreviewRect>,
) -> Option<PreviewPlacement> {
    if !(anchor.width > 0.0 && anchor.height > 0.0) {
        return None;
    }
    let (min_left, max_right) = (PREVIEW_MARGIN, viewport.width - PREVIEW_MARGIN);
    let min_top = PREVIEW_MARGIN.max(viewport.safe_top + PREVIEW_MARGIN);
    let max_bottom = viewport.height - PREVIEW_MARGIN;
    let (room_width, room_height) = (max_right - min_left, max_bottom - min_top);
    if room_width <= 0.0 || room_height <= 0.0 {
        return None;
    }
    let wanted = width_for(anchor.width, viewport.width, shape);
    let by_height = (room_height - panel_height(wanted)) * PREVIEW_ASPECT;
    let width = wanted.min(room_width).min(by_height).max(1.0).round();
    let video_height = (width / PREVIEW_ASPECT).round();
    let content = video_height + panel_height(width);
    let tall = match shape {
        PreviewShape::Poster => content.max(anchor.height + 2.0 * PREVIEW_COVER_PX),
        PreviewShape::Landscape => content,
    };
    let height = tall.min(room_height).round();
    let center_x = anchor.left + anchor.width / 2.0;
    let center_y = anchor.top + anchor.height / 2.0;
    let left = clamp(center_x - width / 2.0, min_left, max_right - width).round();
    let top = clamp(center_y - height / 2.0, min_top, max_bottom - height).round();
    let boxed = PreviewRect {
        left,
        top,
        width,
        height,
    };
    let from = departure(start.unwrap_or(anchor), shape, boxed, video_height);
    Some(PreviewPlacement {
        left,
        top,
        width,
        height,
        video_height,
        from_transform: from_transform(from),
        from,
    })
}

fn departure(anchor: PreviewRect, shape: PreviewShape, boxed: PreviewRect, video_height: f64) -> PreviewFrom {
    let center_x = anchor.left + anchor.width / 2.0;
    let center_y = anchor.top + anchor.height / 2.0;
    let box_x = boxed.left + boxed.width / 2.0;
    let box_y = boxed.top + boxed.height / 2.0;
    match shape {
        PreviewShape::Landscape => {
            let scale = (anchor.width / boxed.width).min(1.0);
            let video_offset = (video_height - boxed.height) / 2.0;
            PreviewFrom {
                x: center_x - box_x,
                y: center_y - (box_y + scale * video_offset),
                scale,
            }
        }
        PreviewShape::Poster => PreviewFrom {
            x: center_x - box_x,
            y: center_y - box_y,
            scale: (anchor.width / boxed.width).min(anchor.height / boxed.height).min(1.0),
        },
    }
}

/// `previewFromTransform`.
pub fn from_transform(from: PreviewFrom) -> String {
    let px = |value: f64| (value * 100.0).round() / 100.0;
    let scale = (from.scale * 10_000.0).round() / 10_000.0;
    format!("translate({}px, {}px) scale({})", px(from.x), px(from.y), scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: PreviewViewport = PreviewViewport {
        width: 1440.0,
        height: 900.0,
        safe_top: 64.0,
    };

    #[test]
    fn the_panel_and_the_width_follow_the_reference_points() {
        assert_eq!(panel_height(200.0), 128.0);
        assert_eq!(panel_height(400.0), 156.0);
        assert_eq!(panel_height(480.0), 172.0);
        assert_eq!(panel_height(900.0), 188.0);
        // 1 440 px : 23 % = 331 ; une affiche grandit depuis une vignette moyenne (345,6 × 1,2 = 414,7).
        assert!((width_for(200.0, 1440.0, PreviewShape::Poster) - 414.72).abs() < 0.01);
        assert!((width_for(300.0, 1440.0, PreviewShape::Landscape) - 360.0).abs() < 0.01);
        assert_eq!(width_for(900.0, 1440.0, PreviewShape::Landscape), PREVIEW_MAX_WIDTH);
    }

    #[test]
    fn the_box_is_centred_on_the_card_and_kept_inside_the_window() {
        let card = PreviewRect {
            left: 100.0,
            top: 300.0,
            width: 200.0,
            height: 300.0,
        };
        let place = place_preview(card, PreviewShape::Poster, WINDOW, None).expect("une place");
        assert_eq!((place.width, place.video_height), (415.0, 233.0));
        // L'affiche est couverte : 300 + 2 × 8 < vidéo + bandeau.
        assert_eq!(place.height, 233.0 + panel_height(415.0));
        // Collée au bord gauche : rentrée dans la marge.
        assert_eq!(place.left, PREVIEW_MARGIN);
        assert!(place.from.scale <= 1.0 && place.from.scale > 0.0);
        assert!(place.from_transform.starts_with("translate("));
        // Une carte sous la barre du haut : la mini-carte reste sous elle.
        let high = PreviewRect { top: 0.0, ..card };
        assert_eq!(
            place_preview(high, PreviewShape::Poster, WINDOW, None).map(|p| p.top),
            Some(80.0)
        );
        assert_eq!(
            place_preview(PreviewRect::default(), PreviewShape::Poster, WINDOW, None),
            None
        );
    }
}
