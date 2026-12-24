//! L'HABIT d'une surface : ce qu'elle peint d'elle-même (fond, liseré, ombre) et ses enfants
//! d'habit (`habit_child`). C'est le rendu sans verre ; verre posé, le rendu le retire.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{AnyElement, Bounds, Fill, IntoElement, Pixels, Refineable, Style, StyleRefinement, Styled, Window, canvas};

use super::sentinel::{self, Mark};

/// L'habit retiré du style de la `div` : sa propre peinture, à son opacité.
pub(super) struct OwnHabit {
    style: StyleRefinement,
    pub(super) opacity: f32,
}

/// Retire de `style` ce qui est habit ; la mise en page (épaisseur du liseré comprise) y reste.
pub(super) fn take(style: &mut StyleRefinement) -> OwnHabit {
    let opacity = style.opacity.unwrap_or(1.0);
    let mut habit = StyleRefinement {
        background: style.background.take(),
        box_shadow: style.box_shadow.take(),
        border_color: style.border_color.take(),
        border_widths: style.border_widths.clone(),
        corner_radii: style.corner_radii.clone(),
        border_style: style.border_style,
        ..StyleRefinement::default()
    };
    // Peint hors de la `div`, l'habit ne passe pas par SON opacité : on la lui applique.
    if opacity < 1.0 {
        if let Some(Fill::Color(background)) = habit.background.as_mut() {
            *background = background.opacity(opacity);
        }
        if let Some(color) = habit.border_color.as_mut() {
            color.a *= opacity;
        }
        if let Some(shadows) = habit.box_shadow.as_mut() {
            for shadow in shadows.iter_mut() {
                shadow.color.a *= opacity;
            }
        }
    }
    OwnHabit { style: habit, opacity }
}

impl OwnHabit {
    /// Le style complet de l'habit (rayon compris).
    pub(super) fn resolved(&self) -> Style {
        Style::default().refined(self.style.clone())
    }
}

/// Le rayon du verre : celui de l'habit, borné à la boîte (une pilule fait la moitié de sa hauteur).
pub(super) fn radius(style: &Style, bounds: Bounds<Pixels>, window: &Window) -> Pixels {
    style
        .corner_radii
        .to_pixels(window.rem_size())
        .clamp_radii_for_quad_size(bounds.size)
        .top_left
}

/// Ce que la sentinelle `Habit` doit savoir, posé par la surface juste avant de peindre sa `div`.
#[derive(Clone, Copy)]
pub(super) struct Marker {
    pub id: u32,
    pub bounds: Bounds<Pixels>,
    pub radius: Pixels,
    pub opacity: f32,
    pub appearing: bool,
}

pub(super) type MarkerCell = Rc<Cell<Option<Marker>>>;

/// L'enfant (sans taille) qui peint la sentinelle `Habit` APRÈS les enfants d'habit et AVANT le
/// contenu : il est rangé entre les deux dans la `div`.
pub(super) fn habit_marker(cell: MarkerCell) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            if let Some(marker) = cell.get() {
                sentinel::paint(
                    window,
                    Mark::Habit,
                    marker.id,
                    marker.bounds,
                    marker.radius,
                    marker.opacity,
                    marker.appearing,
                );
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_0()
    .into_any_element()
}
