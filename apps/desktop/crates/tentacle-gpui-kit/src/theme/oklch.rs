//! OKLCH, l'espace où la peau se pense : une clarté, une intensité, une teinte que l'œil juge égales d'un
//! bout à l'autre du cercle. Le calcul est au moteur ; ici, il parle les couleurs de GPUI.
use gpui::Rgba;
use tentacle_client::appearance::oklch as rule;
pub use tentacle_client::appearance::oklch::{Lch, READABLE, turn};

use super::repaint::{paint, plain};

/// OKLCH → sRGB. Hors du gamut, l'intensité baisse jusqu'à y rentrer (la teinte et la clarté tiennent).
pub fn oklch(light: f32, chroma: f32, hue: f32, a: f32) -> Rgba {
    paint(rule::oklch(light, chroma, hue, a))
}

/// sRGB → OKLCH.
pub fn lch(color: Rgba) -> Lch {
    rule::lch(plain(color))
}

/// La luminance relative (WCAG) d'une couleur opaque.
pub fn luminance(color: Rgba) -> f32 {
    rule::luminance(plain(color))
}

/// Le contraste WCAG de deux couleurs opaques.
pub fn contrast(a: Rgba, b: Rgba) -> f32 {
    rule::contrast(plain(a), plain(b))
}

/// `top` (avec son opacité) posé sur `below` (opaque).
pub fn over(top: Rgba, below: Rgba) -> Rgba {
    paint(rule::over(plain(top), plain(below)))
}
