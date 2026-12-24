//! 1.60 › « Rangez vos films par couleur » : la grille d'une bibliothèque. Un clic sur « Couleur », le spectre se
//! déroule et les affiches volent à leur place, du rouge au rose.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div};
use tentacle_gpui_kit::{Icon, t, theme};

use super::art::{FILMS, Framing, picture};
use super::faux::{cursor, pill};
use super::stage::{Motion, Stage};

/// En désordre ; le pointeur va à « Couleur » ; tout s'envole ; l'arc-en-ciel.
pub static STEPS: &[u32] = &[1200, 750, 1500, 2600];
const SORTS: usize = 2;

/// La place de chaque film avant le tri.
const BEFORE: [usize; 12] = [5, 9, 8, 7, 0, 10, 4, 1, 2, 3, 11, 6];
const SIDE: f32 = 24.0;
const CARD: (f32, f32) = (88.0, 130.0);
const STEP_X: f32 = 100.8;
const STEP_Y: f32 = 142.0;
/// Le haut de la grille, sans et avec le spectre au-dessus.
const GRID: (f32, f32) = (66.0, 116.0);
/// D'une affiche à la suivante, au départ.
const STAGGER: f32 = 26.0;

fn cell(rank: usize) -> (f32, f32) {
    (SIDE + (rank % 6) as f32 * STEP_X, (rank / 6) as f32 * STEP_Y)
}

pub fn color_shelf(stage: &Stage) -> Vec<AnyElement> {
    let p = stage.palette;
    let ground = stage
        .place(0.0, 0.0, 640.0, 360.0)
        .rounded(stage.s(stage.corner()))
        .bg(p.surface_0);
    let mut out: Vec<AnyElement> = vec![ground.into_any_element()];
    let on = stage.step() >= SORTS;
    // Les pastilles, dans l'ordre de l'app : la choisie est pleine.
    let sorts = [
        (t!("mue:library.sortColor"), Some(Icon::PaletteFill), on),
        (t!("mue:library.sortAdded"), None, !on),
        (t!("mue:library.sortTitle"), None, false),
        (t!("mue:library.sortRating"), None, false),
        (t!("mue:library.sortYear"), None, false),
    ];
    let pills = sorts.into_iter().map(|(label, glyph, picked)| {
        let (fill, ink) = if picked {
            (p.cta_primary_bg, p.cta_primary_fg)
        } else {
            (p.fill_soft, p.text_secondary)
        };
        pill(stage, (0.0, 0.0, 28.0), glyph, label, fill.into(), ink).relative()
    });
    out.push(
        stage
            .place(SIDE, 22.0, 592.0, 28.0)
            .flex()
            .gap(stage.s(8.0))
            .children(pills)
            .into_any_element(),
    );
    out.push(spectrum(stage).into_any_element());
    let top = stage.value(Motion::Travel, |k| if k >= SORTS { GRID.1 } else { GRID.0 });
    // Celles qui volent le plus loin passent par-dessus les autres.
    let mut order: Vec<usize> = (0..FILMS.len()).collect();
    order.sort_by_key(|&film| (BEFORE[film] as i32 - film as i32).abs());
    for film in order {
        let (from, to) = (cell(BEFORE[film]), cell(film));
        let t = stage.arrive(SORTS, film as f32 * STAGGER, Motion::Travel);
        let x = from.0 + (to.0 - from.0) * t;
        let y = top + from.1 + (to.1 - from.1) * t;
        let flying = (t.clamp(0.0, 1.0) * std::f32::consts::PI).sin().max(0.0);
        let shadow = theme::box_shadow(theme::shadows().elev_2);
        out.push(
            picture(stage, film, (x, y - 8.0 * flying, CARD.0, CARD.1), 8.0, Framing::REST)
                .shadow(if flying > 0.02 { shadow } else { Vec::new() })
                .into_any_element(),
        );
    }
    out.push(cursor(
        stage,
        |k| if k == 0 { (420.0, 214.0) } else { (SIDE + 46.0, 40.0) },
        |k| k == SORTS,
        |k| k < 3,
    ));
    out
}

/// Le spectre : les couleurs de toutes les affiches, dans l'ordre ; il se déroule de gauche à droite.
fn spectrum(stage: &Stage) -> Div {
    let width = 592.0;
    let shown = stage.arrive(SORTS, 80.0, Motion::Travel);
    let bands = FILMS
        .iter()
        .flat_map(|film| [0, 1, 3, 1, 2, 4].map(|tint| film.tints[tint]));
    stage
        .place(SIDE, 64.0, width * shown, 38.0)
        .rounded(stage.s(9.0))
        .overflow_hidden()
        .opacity(shown)
        .child(
            div()
                .flex()
                .w(stage.s(width))
                .h_full()
                .children(bands.map(|tint| div().flex_1().h_full().bg(theme::hex(tint)))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_film_has_its_own_place_before_the_sort_and_none_is_already_sorted() {
        let mut places = BEFORE.to_vec();
        places.sort_unstable();
        assert_eq!(places, (0..FILMS.len()).collect::<Vec<_>>());
        assert!(BEFORE.iter().enumerate().all(|(film, place)| film != *place));
    }
}
