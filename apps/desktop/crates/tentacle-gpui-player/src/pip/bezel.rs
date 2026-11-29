//! Le CADRE du PiP (`PipChrome.tsx`) : une ombre, un liseré presque noir, deux filets d'un point —
//! un sombre dehors (fond clair), un clair dedans (fond sombre) qui s'éclaire au survol, en fondu
//! d'OPACITÉ seulement. Rien qui reçoive la souris.
//!
//! La vidéo est une couche SOUS la fenêtre, à `shadow + bezel` de son bord, à coins carrés : le
//! liseré est un ANNEAU (une bordure arrondie, sans fond) qui les recouvre et dessine l'arrondi ;
//! au centre GPUI ne peint rien, la vidéo s'y voit. GPUI peint une ombre comme un rectangle flou
//! PLEIN (elle assombrirait la vidéo) : l'ombre de la référence (`0 1px 3px rgba(0,0,0,.5)`) est
//! rendue par trois anneaux dégressifs dans la marge, décalés d'un point vers le bas.

use gpui::{Div, IntoElement, ParentElement, Rgba, Styled, div, px};
use tentacle_gpui_kit::theme::{hex, hex_alpha};

use super::geometry::PipFrame;

/// `BEZEL` : presque noir, jamais du noir pur — le bord de l'image se lit encore.
fn bezel_color() -> Rgba {
    hex(0x0C0C0E)
}

/// Un anneau de `width` points à `inset` du bord de la fenêtre, au rayon extérieur `radius`.
fn ring(inset: f64, width: f64, radius: f64, color: Rgba) -> Div {
    shifted_ring(inset, 0.0, width, radius, color)
}

/// Le même, descendu de `dy` points (l'ombre).
fn shifted_ring(inset: f64, dy: f64, width: f64, radius: f64, color: Rgba) -> Div {
    div()
        .absolute()
        .top(px((inset + dy) as f32))
        .left(px(inset as f32))
        .right(px(inset as f32))
        .bottom(px((inset - dy) as f32))
        .rounded(px(radius.max(0.0) as f32))
        .border(px(width as f32))
        .border_color(color)
}

/// Le cadre entier ; `lit` (0 → 1) : le filet clair survolé (200 ms).
pub fn bezel(frame: PipFrame, lit: f32) -> impl IntoElement {
    let root = div().absolute().inset_0();
    if frame.bezel <= 0.0 {
        return root;
    }
    let (outer, _) = frame.radii();
    let edge = frame.shadow;
    // L'ombre : trois anneaux d'un point hors du liseré, décalés d'un point vers le bas (la
    // marge de 4 points la contient entière, rien de coupé net au bord de la fenêtre).
    let shadow = [(1.0, 0.30), (2.0, 0.13), (3.0, 0.04)]
        .into_iter()
        .filter(|(distance, _)| *distance <= edge)
        .map(|(distance, alpha)| {
            shifted_ring(edge - distance, 1.0, 1.0, outer + distance, hex_alpha(0x000000, alpha)).into_any_element()
        });
    root.children(shadow)
        // Le filet sombre DEHORS (`0 0 0 1px rgba(0,0,0,.28)`).
        .when(edge >= 1.0, |root| {
            root.child(ring(edge - 1.0, 1.0, outer + 1.0, hex_alpha(0x000000, 0.28)))
        })
        // Le liseré opaque, puis le filet clair DEDANS (`inset 0 0 0 1px rgba(255,255,255,.09)`).
        .child(ring(edge, frame.bezel, outer, bezel_color()))
        .child(ring(edge, 1.0, outer, hex_alpha(0xFFFFFF, 0.09)))
        // Survolé, le filet clair monte à 0,24 (calque à part, en fondu d'opacité).
        .child(ring(edge, 1.0, outer, hex_alpha(0xFFFFFF, 0.24)).opacity(lit.clamp(0.0, 1.0)))
}

use gpui::prelude::FluentBuilder as _;
