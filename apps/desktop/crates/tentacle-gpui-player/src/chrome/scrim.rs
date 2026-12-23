//! Les VOILES de l'habillage (`.play .shade`) : un dégradé de graphite en bas (0,88 au bord) et en
//! haut (0,66), rien au milieu — le film reste ce qu'on regarde. Les ronds se posent dessus.
//!
//! La maquette compte leurs hauteurs en parts de la scène (36 %, 26 %) ; une petite fenêtre leur
//! garde un PLANCHER, sinon les textes sortiraient du voile. Et le titre, en haut, porte sa propre
//! ombre douce (`halo`) : sur un film blanc le voile seul ne suffirait pas à son sous-titre, et
//! l'assombrir pour tout le monde ferait une dalle en travers de l'image (`contrast` le prouve).

use gpui::{Background, BoxShadow, Div, Pixels, Rgba, Styled, div, linear_color_stop, linear_gradient, point, px};

use super::tokens::shade;

/// L'opacité au bord, la part de la hauteur de scène, le plancher (points).
const BOTTOM: (f32, f32, f32) = (0.88, 0.36, 306.0);
const TOP: (f32, f32, f32) = (0.66, 0.26, 236.0);
/// L'ombre douce derrière le titre : son opacité, son flou (écart-type), ce dont elle déborde — assez
/// pour qu'elle soit encore pleine au bord du texte.
const HALO: (f32, f32, f32) = (0.42, 34.0, 44.0);

/// Un dégradé vertical : `top` en haut, `bottom` en bas.
pub fn vertical(top: Rgba, bottom: Rgba) -> Background {
    linear_gradient(180.0, linear_color_stop(top, 0.0), linear_color_stop(bottom, 1.0))
}

fn height((_, share, floor): (f32, f32, f32), area: Pixels) -> Pixels {
    (area * share).max(px(floor)).min(area)
}

/// Le voile du bas, dans une scène haute de `area`.
pub fn bottom(area: Pixels, opacity: f32) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(height(BOTTOM, area))
        .opacity(opacity)
        .bg(vertical(shade(0.0), shade(BOTTOM.0)))
}

/// Le voile du haut.
pub fn top(area: Pixels, opacity: f32) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .h(height(TOP, area))
        .opacity(opacity)
        .bg(vertical(shade(TOP.0), shade(0.0)))
}

/// L'ombre douce d'un texte posé sur l'image (GPUI n'a pas d'ombre de texte) : à mettre sur sa boîte.
pub fn halo() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: shade(HALO.0).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(HALO.1),
        spread_radius: px(HALO.2),
        inset: false,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chrome::tokens::{EDGE, HEAD_TOP, ROUND, fg, fg_2, fg_3};
    use tentacle_gpui_kit::theme::oklch::{contrast, over};

    const WHITE: Rgba = Rgba {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    /// L'image `film` sous le voile d'un bord, à `at` points de ce bord, dans une scène haute de `area`.
    fn under(edge: (f32, f32, f32), film: Rgba, at: f32, area: f32) -> Rgba {
        let tall = f32::from(height(edge, px(area)));
        over(shade(edge.0 * (1.0 - at / tall).max(0.0)), film)
    }

    fn reads(text: Rgba, ground: Rgba) -> f32 {
        contrast(over(text, ground), ground)
    }

    #[test]
    fn the_time_and_the_chapter_read_on_a_white_film() {
        // Le milieu des ronds : la ligne du temps.
        let line = f32::from(EDGE + ROUND / 2.0);
        for area in [562.0, 600.0, 900.0, 1080.0, 1440.0] {
            let ground = under(BOTTOM, WHITE, line + 10.0, area);
            assert!(reads(fg(), ground) >= 4.5, "{area}");
            assert!(reads(fg_3(), ground) >= 4.5, "{area} : {}", reads(fg_3(), ground));
        }
    }

    #[test]
    fn the_title_and_its_line_read_on_a_white_film() {
        // La ligne sous le titre finit à la hauteur du rond, plus bas encore sous les feux de macOS.
        for top in [HEAD_TOP, px(38.0)] {
            let line = f32::from(top + ROUND);
            for area in [600.0, 900.0, 1440.0] {
                // Au bord du texte, l'ombre a encore neuf dixièmes de sa force.
                let ground = over(shade(HALO.0 * 0.9), under(TOP, WHITE, line, area));
                assert!(reads(fg_2(), ground) >= 4.5, "{area} : {}", reads(fg_2(), ground));
            }
        }
    }

    #[test]
    fn a_small_window_keeps_its_veils() {
        assert_eq!(height(BOTTOM, px(600.0)), px(306.0));
        assert_eq!(height(BOTTOM, px(1000.0)), px(360.0));
        assert_eq!(height(TOP, px(100.0)), px(100.0));
    }
}
