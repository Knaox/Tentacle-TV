//! Combien d'onglets tiennent dans la barre — `usePriorityOverflow` de la référence, le motif
//! « priorité + » : les premiers restent visibles, les suivants passent dans « Plus » (qui prend
//! alors le nom et l'icône de l'onglet actif qu'il abrite), et rien ne défile jamais de côté. Les
//! deux premiers onglets (Accueil, Pour vous) restent quoi qu'il arrive.
//!
//! GPUI ne rend pas de rangée fantôme : la largeur de chaque onglet est celle de sa dernière
//! peinture (gardée tant qu'il est caché), estimée d'après son libellé tant qu'il n'a jamais été
//! peint ; la place est celle de la case qui s'étire autour de la capsule.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{App, Bounds, IntoElement, Pixels, SharedString, Styled, WeakEntity, canvas};

/// Les deux premiers onglets restent toujours (`ALWAYS_SHOWN`).
const ALWAYS_SHOWN: usize = 2;
/// L'écart entre deux onglets (`gap(px(2.0))` de la rangée).
pub const GAP: f32 = 2.0;
/// Estimation d'un onglet jamais peint : l'icône, les marges, et ~7,5 points par lettre.
fn estimate(label: &str) -> f32 {
    40.0 + 7.5 * label.chars().count() as f32
}

/// Combien des onglets de largeurs `widths` tiennent dans `available`, « Plus » (`more`) compris.
pub fn fit_count(widths: &[f32], available: f32, more: f32) -> usize {
    let mut used = more + GAP;
    let mut fit = 0;
    for (index, width) in widths.iter().enumerate() {
        let width = width + if index > 0 { GAP } else { 0.0 };
        if used + width > available {
            break;
        }
        used += width;
        fit += 1;
    }
    fit.max(ALWAYS_SHOWN.min(widths.len()))
}

/// Les mesures de la barre, d'une image à l'autre.
#[derive(Clone, Default)]
pub struct Overflow {
    /// La largeur de chaque onglet à sa dernière peinture.
    widths: Rc<RefCell<HashMap<SharedString, f32>>>,
    /// La place des onglets : de leur bord gauche au bout de la case qui s'étire.
    room: Rc<Cell<f32>>,
    /// La largeur de « Plus ».
    more: Rc<Cell<f32>>,
    /// Le bord droit de la case qui s'étire (coordonnées de la fenêtre).
    slot_right: Rc<Cell<f32>>,
}

impl Overflow {
    /// Combien d'onglets montrer parmi ces libellés (clé, libellé).
    pub fn visible(&self, tabs: &[(SharedString, SharedString)]) -> usize {
        let room = self.room.get();
        if room <= 0.0 {
            return tabs.len();
        }
        let widths = self.widths.borrow();
        let measured: Vec<f32> = tabs
            .iter()
            .map(|(key, label)| widths.get(key).copied().unwrap_or_else(|| estimate(label)))
            .collect();
        fit_count(&measured, room, self.more.get().max(80.0))
    }

    /// La sonde d'un onglet peint : sa largeur.
    pub fn tab_probe(&self, key: SharedString) -> impl IntoElement + use<> {
        let widths = self.widths.clone();
        canvas(
            move |bounds, _, _| {
                widths.borrow_mut().insert(key, f32::from(bounds.size.width));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    /// La sonde de « Plus » : sa largeur.
    pub fn more_probe(&self) -> impl IntoElement + use<> {
        let more = self.more.clone();
        canvas(
            move |bounds, _, _| more.set(f32::from(bounds.size.width)),
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    /// La sonde de la case qui s'étire : son bord droit ; un changement redessine la barre.
    pub fn slot_probe<T: 'static>(&self, owner: WeakEntity<T>) -> impl IntoElement + use<T> {
        let (slot_right, room) = (self.slot_right.clone(), self.room.clone());
        canvas(
            move |bounds: Bounds<Pixels>, _, cx: &mut App| {
                let right = f32::from(bounds.right());
                if (slot_right.get() - right).abs() > 0.5 {
                    slot_right.set(right);
                    room.set(0.0);
                    redraw(owner, cx);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    /// La sonde de la rangée des onglets : son bord gauche, d'où la place jusqu'au bout de la case
    /// (moins la marge droite de la capsule). Une place nouvelle redessine la barre.
    pub fn row_probe<T: 'static>(&self, owner: WeakEntity<T>, right_margin: f32) -> impl IntoElement + use<T> {
        let (slot_right, room) = (self.slot_right.clone(), self.room.clone());
        canvas(
            move |bounds: Bounds<Pixels>, _, cx: &mut App| {
                let now = (slot_right.get() - f32::from(bounds.left()) - right_margin).max(0.0);
                if (room.get() - now).abs() > 0.5 {
                    room.set(now);
                    redraw(owner, cx);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }
}

/// La barre est en cache : une mesure nouvelle la redessine, après l'image en cours.
fn redraw<T: 'static>(owner: WeakEntity<T>, cx: &mut App) {
    cx.defer(move |cx| {
        owner.update(cx, |_, cx| cx.notify()).ok();
    });
}

#[cfg(test)]
mod tests {
    use super::fit_count;

    #[test]
    fn tabs_that_do_not_fit_go_into_more() {
        // Six onglets de 80 et « Plus » de 90 : 90 + 2 + 80 + 3 × 82 = 418 tient, pas un de plus.
        let widths = [80.0; 6];
        assert_eq!(fit_count(&widths, 418.0, 90.0), 4);
        assert_eq!(fit_count(&widths, 417.0, 90.0), 3);
        assert_eq!(fit_count(&widths, 2000.0, 90.0), 6);
    }

    #[test]
    fn the_first_two_stay_whatever_happens() {
        assert_eq!(fit_count(&[80.0; 6], 10.0, 90.0), 2);
        assert_eq!(fit_count(&[80.0], 10.0, 90.0), 1);
    }
}
