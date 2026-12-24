//! La FENÊTRE d'une longue liste de titres (L-6, vague 4L) : seules les rangées proches de l'écran existent,
//! deux cales gardent la hauteur de la liste entière — le patron de la grille des bibliothèques
//! (`tentacle-gpui-browse/src/library/grid.rs`). Mesuré sur une playlist de 1 534 titres : TOUTES les rangées
//! construites à chaque rendu, c'était +283 Mo d'empreinte (la mise en forme de leurs textes) et 314 ms par
//! rendu (le défilement à ~3 images par seconde).
//!
//! La position de la liste à l'écran se relève à chaque image (`probe`), avec le défilement de la page à cet
//! instant : au rendu suivant, le haut de la liste se déduit du défilement d'alors. Avant le premier relevé, les
//! premières rangées seulement (deux écrans).
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use gpui::{App, Bounds, IntoElement, Pixels, Styled, Window, canvas, px};
use tentacle_gpui_kit::page;

/// La hauteur d'une rangée (`track_row` : `h(52)`, `flex_none`).
pub const ROW_HEIGHT: f32 = 52.0;
/// En dessous, la liste se construit entière (un album, un mix : rien à gagner, et les sections de disque).
pub const WINDOW_FROM: usize = 80;
/// Les rangées gardées hors de l'écran, de chaque côté (un écran).
const OVERSCAN_SCREENS: f32 = 1.0;

/// Ce qu'une liste sait d'elle : son dernier relevé et ce que son dernier rendu a construit.
#[derive(Clone, Default)]
struct Seen {
    /// (haut de ses rangées dans la fenêtre, défilement de la page) au dernier relevé.
    measured: Option<(f32, f32)>,
    count: usize,
    built: Range<usize>,
}

thread_local! {
    static SEEN: RefCell<HashMap<String, Seen>> = RefCell::new(HashMap::new());
}

/// Les rangées à construire : celles de l'écran et un écran de marge de chaque côté. `top` : le haut des
/// rangées dans le repère de l'écran (négatif quand la liste a défilé au-dessus), `view` : la hauteur de
/// l'écran ; `None` : pas encore relevé (les deux premiers écrans). PUR, testé.
pub fn rows_in_view(count: usize, top: Option<f32>, view: f32) -> Range<usize> {
    let margin = view * OVERSCAN_SCREENS;
    let (from, to) = match top {
        Some(top) => (-top - margin, -top + view + margin),
        None => (0.0, view + margin),
    };
    let first = (from / ROW_HEIGHT).floor().max(0.0) as usize;
    let last = (to / ROW_HEIGHT).ceil().max(0.0) as usize;
    first.min(count)..last.min(count)
}

/// Les rangées de la liste `id` à construire maintenant.
pub fn visible(id: &str, count: usize, window: &Window, cx: &App) -> Range<usize> {
    let scrolled = f32::from(page::scroll_top(cx));
    SEEN.with_borrow_mut(|seen| {
        let entry = seen.entry(id.to_owned()).or_default();
        let top = entry.measured.map(|(top, at)| top - (scrolled - at));
        let built = rows_in_view(count, top, f32::from(window.viewport_size().height));
        entry.count = count;
        entry.built = built.clone();
        built
    })
}

/// Le relevé, posé en tête des rangées : leur haut dans la fenêtre et le défilement de la page.
pub fn probe(id: &str) -> impl IntoElement {
    let id = id.to_owned();
    canvas(
        move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            let (top, at) = (f32::from(bounds.origin.y), f32::from(page::scroll_top(cx)));
            let view = f32::from(window.viewport_size().height);
            let (missing, course) = SEEN.with_borrow_mut(|seen| {
                let entry = seen.entry(id).or_default();
                entry.measured = Some((top, at));
                let wanted = rows_in_view(entry.count, Some(top), view);
                let course = course(&entry.built, entry.count, top, view);
                (!covers(&entry.built, &wanted), course)
            });
            // Portée par la page qui défile, la liste se reconstruit avant d'arriver au bout de ses rangées.
            window.limit_carry(px(-FAR)..px(FAR), px(course.start)..px(course.end));
            // Le relevé montre des rangées que ce rendu n'a pas construites (une page rouverte loin dans la
            // liste, avant tout relevé) : une image de plus, construite au bon endroit.
            if missing {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .w_full()
    .h_0()
}

const FAR: f32 = 1.0e6;

/// De combien la liste peut se déplacer avant qu'il reste moins d'un demi-écran de rangées construites d'un côté.
/// PUR, testé.
fn course(built: &Range<usize>, count: usize, top: f32, view: f32) -> Range<f32> {
    let margin = view * OVERSCAN_SCREENS / 2.0;
    let (first, last) = (
        top + built.start as f32 * ROW_HEIGHT,
        top + built.end as f32 * ROW_HEIGHT,
    );
    let down = if built.start == 0 { FAR } else { -margin - first };
    let up = if built.end >= count { -FAR } else { view + margin - last };
    up.min(0.0)..down.max(0.0)
}

/// `built` contient-il tout `wanted` ? (Une fenêtre vide est toujours couverte.) PUR, testé.
fn covers(built: &Range<usize>, wanted: &Range<usize>) -> bool {
    wanted.is_empty() || (built.start <= wanted.start && wanted.end <= built.end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn before_any_measure_the_first_two_screens_only() {
        // Écran de 900 : 1 800 points, 33 rangées (sur 1 534).
        assert_eq!(rows_in_view(1534, None, 900.0), 0..33);
        assert_eq!(rows_in_view(10, None, 900.0), 0..10);
    }

    #[test]
    fn the_list_below_the_header_mounts_what_reaches_the_screen() {
        // Rangées qui commencent 400 points sous le haut de l'écran : jusqu'à 1 400 points plus bas.
        assert_eq!(rows_in_view(1534, Some(400.0), 900.0), 0..25);
    }

    #[test]
    fn scrolled_far_down_keeps_one_screen_each_side() {
        // Défilé de 50 000 points : rangées 876 à 925 (± un écran de 900).
        let rows = rows_in_view(1534, Some(-50_000.0), 900.0);
        assert_eq!(rows, 876..925);
        assert_eq!(rows_in_view(100, Some(-50_000.0), 900.0), 100..100);
    }

    #[test]
    fn the_list_travels_half_a_screen_before_it_is_built_again() {
        // En tête de liste, construite de 0 à 25 (jusqu'à 1 800 points) : elle descend sans fin, monte de 450.
        let top = 400.0;
        assert_eq!(course(&(0..25), 1534, top, 900.0), -450.0..FAR);
        // Loin dedans : un demi-écran de chaque côté, à une rangée près.
        let free = course(&(876..925), 1534, -50_000.0, 900.0);
        assert!((-520.0..=-440.0).contains(&free.start) && (440.0..=520.0).contains(&free.end));
        // Une liste entière n'est jamais retenue.
        assert_eq!(course(&(0..30), 30, 0.0, 900.0), -FAR..FAR);
    }

    #[test]
    fn a_page_reopened_deep_in_the_list_asks_for_one_more_frame() {
        let first = rows_in_view(1534, None, 900.0);
        let wanted = rows_in_view(1534, Some(-50_000.0), 900.0);
        assert!(
            !covers(&first, &wanted),
            "le premier rendu n'a pas construit l'endroit relevé"
        );
        assert!(covers(&wanted, &wanted));
        assert!(covers(&(0..33), &(0..25)));
        assert!(covers(&(0..0), &(40..40)));
    }
}
