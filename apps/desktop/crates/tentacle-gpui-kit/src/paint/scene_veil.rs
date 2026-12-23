//! LES VOILES D'UNE SCÈNE (`.art::after`, `.art.pos::after` de la maquette) : des dégradés droits à la
//! couleur VIVANTE de la page, qui fondent l'image dedans. Repeints à chaque image en quelques
//! rectangles : ils suivent le passage d'une peau à l'autre, sans texture à recalculer.
//!
//! ```ignore
//! let text = scene_veil::TextHeight::default();                       // gardée par la page
//! scène.child(image).child(scene_veil::scene(text.clone()))           // `poster` : l'affiche fait la scène
//!      .child(contenu.relative().child(scene_veil::measure(&text)))   // le voile du bas monte avec le texte
//! ```
//! Les couleurs sont celles du lieu : dans `theme::Scope::Dark`, la scène reste sombre en clair (la page le dit
//! alors par `page::claim_dark_scene`). Une plaque posée sur la scène (`frost`) lit les mêmes arrêts : les changer ici, c'est les changer là-bas.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, Pixels, Rgba, Window, canvas, fill, linear_color_stop, linear_gradient, point, prelude::*, px};

use crate::theme::{self, live};

/// Un arrêt : sa place (0 → 1), son opacité.
pub(super) type Stop = (f32, f32);

/// Le bord gauche se souvient du thème ; la gauche et le bas s'enfoncent dans la page.
pub(super) const EDGE: [Stop; 3] = [(0.0, 0.72), (0.16, 0.5), (0.34, 0.0)];
pub(super) const LEFT: [Stop; 4] = [(0.0, 0.3), (0.17, 0.58), (0.34, 0.46), (0.64, 0.0)];
pub(super) const BOTTOM: [Stop; 4] = [(0.02, 1.0), (0.2, 0.8), (0.42, 0.28), (0.64, 0.0)];
/// L'affiche qui fait la scène : elle sort du noir par la gauche.
const POSTER_LEFT: [Stop; 3] = [(0.0, 1.0), (0.24, 0.72), (0.66, 0.0)];
const POSTER_BOTTOM: [Stop; 3] = [(0.03, 1.0), (0.22, 0.7), (0.52, 0.0)];

/// La hauteur du texte qui suit le titre, relevée à la mise en place : le voile du bas monte avec lui.
pub type TextHeight = Rc<Cell<f32>>;

/// Le voile du bas, étiré pour qu'il soit encore dense (0,72) en haut d'un texte qui occupe `share` de la
/// scène : dans une petite fenêtre, le texte remonte sur l'image. PUR.
fn lifted(stops: &[Stop], share: f32) -> Vec<Stop> {
    let dense = stops[1].0;
    let shift = (share + 0.02 - dense).clamp(0.0, 0.6);
    // Au-dessus du texte il se retire plus vite : le haut de l'image reste vif.
    let follow = [0.0, 1.0, 0.75, 0.45];
    stops
        .iter()
        .enumerate()
        .map(|(rank, (at, a))| match rank {
            0 => (*at, *a),
            _ => ((at + shift * follow[rank.min(3)]).min(1.0), *a),
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// De la gauche vers la droite.
    Across,
    /// Du bas vers le haut.
    Up,
}

fn share(text: &TextHeight, scene: Bounds<Pixels>) -> f32 {
    text.get() / f32::from(scene.size.height).max(1.0)
}

/// Relève la hauteur d'un bloc : à poser dedans, `relative()`.
pub fn measure(text: &TextHeight) -> impl IntoElement + use<> {
    let text = text.clone();
    canvas(
        move |bounds, _, _| text.set(f32::from(bounds.size.height)),
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full()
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
pub fn scene(text: TextHeight) -> impl IntoElement {
    let page = theme::palette().surface_0;
    // Le bord de la page du côté de la colonne (`--edge`) : le violet du thème, sauf si le film prend tout.
    let edge = live::film().map_or(page, |_| live::edge());
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            paint(bounds, page, &LEFT, Way::Across, window);
            paint(bounds, edge, &EDGE, Way::Across, window);
            // Le bas en DERNIER : la scène finit dans la page, sans marche violette à gauche.
            paint(bounds, page, &lifted(&BOTTOM, share(&text, bounds)), Way::Up, window);
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// Ceux de l'affiche quand elle fait la scène.
pub fn poster(text: TextHeight) -> impl IntoElement {
    let page = theme::palette().surface_0;
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            paint(bounds, page, &POSTER_LEFT, Way::Across, window);
            paint(
                bounds,
                page,
                &lifted(&POSTER_BOTTOM, share(&text, bounds)),
                Way::Up,
                window,
            );
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::{BOTTOM, lifted};

    #[test]
    fn the_veil_climbs_with_the_text_and_never_leaves_the_scene() {
        // La grande fenêtre : le texte tient dans le voile, rien ne bouge.
        assert_eq!(lifted(&BOTTOM, 0.15), BOTTOM.to_vec());
        // Une petite : il est dense jusqu'en haut du texte.
        let high = lifted(&BOTTOM, 0.5);
        assert!((high[1].0 - 0.52).abs() < 1e-6 && high[0] == BOTTOM[0]);
        assert!(lifted(&BOTTOM, 2.0).iter().all(|(at, _)| *at <= 1.0));
        assert!(high.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    }
}
