//! LES VOILES de la scène (`.art::after`) : le bord gauche se souvient de la colonne, la gauche et le pied
//! s'enfoncent dans la page. Trois dégradés, chacun en bandes jointives (GPUI n'a que deux arrêts), calées
//! sur les pixels : une couture d'un demi-pixel se verrait. Les mêmes parts que `paint::frost`, qui en
//! déduit la couleur de la colonne.
use gpui::{Bounds, Canvas, Pixels, Rgba, Window, canvas, fill, linear_color_stop, linear_gradient, point, px, size};
use tentacle_gpui_kit::theme::{self, FilmMode, ThemeMode, live, oklch::oklch};

/// `(position, opacité)` du bord gauche au droit, ou du pied vers le haut (parts de la boîte).
const EDGE: [(f32, f32); 3] = [(0.0, 0.72), (0.16, 0.5), (0.34, 0.0)];
const FOOT: [(f32, f32); 5] = [(0.0, 1.0), (0.02, 1.0), (0.2, 0.8), (0.42, 0.28), (0.64, 0.0)];

/// Le voile de lecture : il suit les MOTS, pas seulement la fenêtre — dans une petite, ils vont presque au
/// bord. `words` : où ils commencent. En clair il est plus dense : une image sombre y noierait un texte sombre. PUR.
fn left(width: f32, words: f32, light: bool) -> [(f32, f32); 4] {
    let (full, held, reach) = if light {
        (0.74, 0.68, 780.0)
    } else {
        (0.58, 0.46, 660.0)
    };
    let at = |share: f32, points: f32| share.max((words + points) / width).min(1.0);
    [
        (0.0, 0.3),
        (0.17, full),
        (at(0.34, 230.0), held),
        (at(0.64, reach), 0.0),
    ]
}

/// Le bord d'une scène : la teinte de la colonne, sauf si le film prend tout.
fn edge(page: Rgba) -> Rgba {
    match (live::film(), live::film_mode()) {
        (Some(_), FilmMode::Keep | FilmMode::Blend) => {
            let theme = live::theme();
            oklch(0.2, (theme.chroma * 1.25).min(0.1), theme.hue, 1.0)
        }
        _ => page,
    }
}

fn snap(value: Pixels, scale: f32) -> Pixels {
    px((f32::from(value) * scale).round() / scale)
}

/// Une rampe entière ; `rises` : du pied vers le haut, sinon de gauche à droite.
fn ramp(bounds: Bounds<Pixels>, color: Rgba, stops: &[(f32, f32)], rises: bool, window: &mut Window) {
    let scale = window.scale_factor();
    let veil = |a: f32, at: f32| linear_color_stop(Rgba { a, ..color }, at);
    for pair in stops.windows(2) {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        let band = if rises {
            let at = |share: f32| snap(bounds.bottom() - bounds.size.height * share, scale);
            Bounds::from_corners(point(bounds.left(), at(to)), point(bounds.right(), at(from)))
        } else {
            let at = |share: f32| snap(bounds.left() + bounds.size.width * share, scale);
            Bounds::from_corners(point(at(from), bounds.top()), point(at(to), bounds.bottom()))
        };
        let angle = if rises { 0.0 } else { 90.0 };
        window.paint_quad(fill(band, linear_gradient(angle, veil(a, 0.0), veil(b, 1.0))));
    }
}

/// Les trois voiles, à la taille de leur boîte, aux couleurs de la page à cette image.
pub fn veils(words: Pixels) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let page = theme::palette().surface_0;
            // Le pied descend d'un pixel sous l'image : aucune ligne claire au raccord.
            let bounds = Bounds::new(bounds.origin, size(bounds.size.width, bounds.size.height + px(1.0)));
            let light = theme::mode() == ThemeMode::Light;
            let reading = left(f32::from(bounds.size.width), f32::from(words), light);
            ramp(bounds, page, &reading, false, window);
            ramp(bounds, edge(page), &EDGE, false, window);
            // En dernier : le bord de la colonne aussi se fond dans la page, aucune marche au raccord.
            ramp(bounds, page, &FOOT, true, window);
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reading_veil_is_the_reference_one_in_the_reference_window_and_follows_the_words_below() {
        let wide = left(1440.0, 260.0, false);
        assert_eq!(wide[3], (0.64, 0.0));
        assert!((wide[2].0 - 0.34).abs() < 0.002);
        // 960 : les mots vont de 260 à 808 ; le voile les accompagne.
        let small = left(960.0, 260.0, false);
        assert!(small[2].0 > 0.5 && small[3].0 > 0.94 && small[3].0 <= 1.0);
        assert!(small.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }
}
