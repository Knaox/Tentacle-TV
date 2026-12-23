//! LES VOILES D'UNE SCÈNE (`.art::after`, `.art.pos::after` de la maquette) : des dégradés droits à la
//! couleur VIVANTE de la page, qui fondent l'image dedans. Repeints à chaque image en quelques
//! rectangles : ils suivent le passage d'une peau à l'autre, sans texture à recalculer.
use gpui::{Bounds, Pixels, Rgba, Window, canvas, fill, linear_color_stop, linear_gradient, point, prelude::*, px};
use tentacle_gpui_kit::theme::{self, FilmMode, live, oklch::oklch};

/// Un arrêt : sa place (0 → 1), son opacité.
type Stop = (f32, f32);

/// Le bord gauche se souvient du thème ; la gauche et le bas s'enfoncent dans la page.
const EDGE: [Stop; 3] = [(0.0, 0.72), (0.16, 0.5), (0.34, 0.0)];
const LEFT: [Stop; 4] = [(0.0, 0.3), (0.17, 0.58), (0.34, 0.46), (0.64, 0.0)];
const BOTTOM: [Stop; 4] = [(0.02, 1.0), (0.2, 0.8), (0.42, 0.28), (0.64, 0.0)];
/// L'affiche qui fait la scène : elle sort du noir par la gauche.
const POSTER_LEFT: [Stop; 3] = [(0.0, 1.0), (0.24, 0.72), (0.66, 0.0)];
const POSTER_BOTTOM: [Stop; 3] = [(0.03, 1.0), (0.22, 0.7), (0.52, 0.0)];

#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// De la gauche vers la droite.
    Across,
    /// Du bas vers le haut.
    Up,
}

/// Le bord de la page du côté de la colonne (`--edge`) : le violet du thème, sauf si le film prend tout.
fn edge(page: Rgba) -> Rgba {
    match (live::film(), live::film_mode()) {
        (Some(_), FilmMode::Keep | FilmMode::Blend) => {
            let theme = live::theme();
            oklch(0.2, (theme.chroma * 1.25).min(0.1), theme.hue, 1.0)
        }
        _ => page,
    }
}

/// Peint un dégradé d'une seule couleur, d'opacité variable, tronçon par tronçon.
fn paint(bounds: Bounds<Pixels>, color: Rgba, stops: &[Stop], way: Way, window: &mut Window) {
    let scale = window.scale_factor();
    let snap = |v: Pixels| px((f32::from(v) * scale).round() / scale);
    // La place d'un arrêt, sur un pixel entier : deux tronçons se touchent sans couture.
    let at = |share: f32| match way {
        Way::Across => snap(bounds.left() + bounds.size.width * share),
        Way::Up => snap(bounds.bottom() - bounds.size.height * share),
    };
    let slice = |from: f32, to: f32| match way {
        Way::Across => Bounds::from_corners(point(at(from), bounds.top()), point(at(to), bounds.bottom())),
        Way::Up => Bounds::from_corners(point(bounds.left(), at(to)), point(bounds.right(), at(from))),
    };
    let veil = |a: f32| Rgba { a, ..color };
    if let Some(&(first, a)) = stops.first().filter(|(first, _)| *first > 0.0) {
        window.paint_quad(fill(slice(0.0, first), veil(a)));
    }
    for pair in stops.windows(2) {
        let [(from, a), (to, b)] = [pair[0], pair[1]];
        let gradient = linear_gradient(
            if way == Way::Across { 90.0 } else { 0.0 },
            linear_color_stop(veil(a), 0.0),
            linear_color_stop(veil(b), 1.0),
        );
        window.paint_quad(fill(slice(from, to), gradient));
    }
}

/// Les voiles d'un décor plein cadre.
pub fn scene() -> impl IntoElement {
    let page = theme::palette().surface_0;
    let edge = edge(page);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            paint(bounds, page, &LEFT, Way::Across, window);
            paint(bounds, edge, &EDGE, Way::Across, window);
            // Le bas en DERNIER : la scène finit dans la page, sans marche violette à gauche.
            paint(bounds, page, &BOTTOM, Way::Up, window);
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// Ceux de l'affiche quand elle fait la scène.
pub fn poster() -> impl IntoElement {
    let page = theme::palette().surface_0;
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            paint(bounds, page, &POSTER_LEFT, Way::Across, window);
            paint(bounds, page, &POSTER_BOTTOM, Way::Up, window);
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
