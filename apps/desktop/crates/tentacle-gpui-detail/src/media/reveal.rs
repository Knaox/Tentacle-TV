//! L'APPARITION des sections de la fiche — `Reveal` de `DetailSections.tsx` : une section paraît en
//! fondu d'opacité (220 ms, `duration.card`, `easeOut`) quand elle entre dans l'écran, une fois
//! (une seule). Une fiche dont une section s'est déjà révélée
//! pendant la séance ne rejoue rien (retour du lecteur, d'une personne) — 200 fiches retenues.
//!
//! GPUI ne dit pas quand un élément entre dans l'écran : chaque section relève sa place à la
//! peinture (un `canvas` invisible), et le rendu suivant compare à la fenêtre.
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::time::Instant;

use gpui::{AnyElement, Bounds, IntoElement, Pixels, Window, canvas, div, point, prelude::*, px};
use tentacle_gpui_kit::theme;

/// Une section paraît dès qu'elle entre : le titre de la première se lit au pied de la scène.
const MARGIN: f32 = 4.0;
/// `REVEALED_MAX`.
const REVEALED_MAX: usize = 200;

thread_local! {
    /// Les fiches dont une section s'est déjà révélée pendant la séance.
    static REVEALED: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) };
}

fn already_revealed(item_id: &str) -> bool {
    REVEALED.with(|seen| seen.borrow().iter().any(|id| id == item_id))
}

fn mark_revealed(item_id: &str) {
    REVEALED.with(|seen| {
        let mut seen = seen.borrow_mut();
        if seen.iter().any(|id| id == item_id) {
            return;
        }
        if seen.len() >= REVEALED_MAX {
            seen.pop_front();
        }
        seen.push_back(item_id.to_owned());
    });
}

/// La place d'une section, relevée à sa peinture.
type Place = Rc<Cell<Option<Bounds<Pixels>>>>;

/// L'état des apparitions d'une fiche : la place relevée de chaque section, l'instant où elle est entrée.
pub struct Reveals {
    /// La fiche était déjà parcourue : tout est là d'emblée.
    instant: bool,
    item_id: String,
    places: RefCell<HashMap<&'static str, Place>>,
    entered: RefCell<HashMap<&'static str, Instant>>,
    /// La hauteur de la fenêtre à ce rendu.
    viewport: Cell<f32>,
    /// Une section a besoin d'une image de plus (relevé à faire, fondu en cours).
    wants_frame: Cell<bool>,
}

impl Reveals {
    pub fn new(item_id: &str) -> Self {
        Self {
            instant: already_revealed(item_id),
            item_id: item_id.to_owned(),
            places: RefCell::default(),
            entered: RefCell::default(),
            viewport: Cell::new(0.0),
            wants_frame: Cell::new(false),
        }
    }

    /// En tête du rendu de la page.
    pub fn begin(&self, window: &Window) {
        self.viewport.set(f32::from(window.viewport_size().height));
        self.wants_frame.set(false);
    }

    /// En fin de rendu : une image de plus s'il le faut (au repos, rien).
    pub fn end(&self, window: &mut Window) {
        if self.wants_frame.get() {
            window.request_animation_frame();
        }
    }

    /// Habille une section : elle relève sa place, et paraît en fondu à son entrée dans l'écran.
    pub fn wrap(&self, key: &'static str, section: impl IntoElement) -> AnyElement {
        if self.instant {
            return section.into_any_element();
        }
        let place = self.places.borrow_mut().entry(key).or_default().clone();
        let mut entered = self.entered.borrow_mut();
        if !entered.contains_key(key)
            && let Some(bounds) = place.get()
        {
            let (top, bottom) = (f32::from(bounds.top()), f32::from(bounds.bottom()));
            if top < self.viewport.get() - MARGIN && bottom > MARGIN {
                entered.insert(key, Instant::now());
                mark_revealed(&self.item_id);
            }
        }
        let opacity = match entered.get(key) {
            None => 0.0,
            Some(at) => {
                let t = (at.elapsed().as_secs_f32() / theme::DURATION_BASE.as_secs_f32()).clamp(0.0, 1.0);
                if t < 1.0 {
                    self.wants_frame.set(true);
                }
                (theme::ease_out())(t)
            }
        };
        // Pas encore relevée : une image de plus pour la comparer à la fenêtre. Ensuite, c'est le
        // défilement qui redessine la page — au repos, rien ne tourne.
        if place.get().is_none() {
            self.wants_frame.set(true);
        }
        // La place se relève à la peinture ; une section encore cachée qui vient d'entrer dans l'écran
        // (le défilement l'y a amenée) redemande une image, qui la révélera.
        let waiting = opacity == 0.0;
        let viewport = self.viewport.get();
        let probe = canvas(
            move |bounds, window, _| {
                place.set(Some(bounds));
                if waiting {
                    // Elle paraît en entrant : dans une page portée, on y revient à ce moment.
                    let seen =
                        Bounds::from_corners(point(px(-1.0e6), px(MARGIN)), point(px(1.0e6), px(viewport - MARGIN)));
                    tentacle_gpui_kit::carry::bound(bounds, seen, window);
                }
                let (top, bottom) = (f32::from(bounds.top()), f32::from(bounds.bottom()));
                if waiting && top < viewport - MARGIN && bottom > MARGIN {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        div()
            .relative()
            .w_full()
            .opacity(opacity)
            .child(section)
            .child(probe)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_fiche_revelee_ne_rejoue_rien_et_la_memoire_est_bornee() {
        assert!(!already_revealed("a"));
        mark_revealed("a");
        assert!(already_revealed("a"));
        for n in 0..REVEALED_MAX {
            mark_revealed(&format!("x{n}"));
        }
        assert!(!already_revealed("a"));
    }
}
