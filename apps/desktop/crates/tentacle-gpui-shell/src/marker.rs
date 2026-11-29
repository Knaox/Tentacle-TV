//! La pastille de l'onglet courant qui GLISSE d'un onglet à l'autre
//! (`SlidingMarker.tsx`, `markerSlide.ts`) : 220 ms,
//! `cubic-bezier(0.77, 0, 0.175, 1)`, de la boîte de l'ancien onglet à celle du
//! nouveau. Au repos, la pastille est le fond de l'onglet lui-même ; pendant
//! le glissé, une boîte posée dans le groupe, aux bornes interpolées.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{Bounds, Div, Pixels, SharedString, Window, canvas, div, point, prelude::*, size};

use tentacle_gpui_kit::glass;
use tentacle_gpui_kit::theme;

const SLIDE: Duration = Duration::from_millis(220);
/// Au-delà, l'ancien repère n'est plus « celui d'où l'on vient » (`MARKER_HANDOFF_MS`).
const HANDOFF: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Marker {
    /// Bornes de chaque onglet à la dernière image (coordonnées de la fenêtre).
    bounds: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    /// Origine du contenu du groupe (repère de la boîte qui glisse).
    origin: Rc<RefCell<Option<Bounds<Pixels>>>>,
    active: Option<SharedString>,
    slide: Option<(Bounds<Pixels>, Instant)>,
    left_at: Option<Instant>,
}

impl Marker {
    /// À chaque rendu : l'onglet courant. Un changement lance le glissé
    /// depuis l'ancienne boîte.
    pub fn set_active(&mut self, key: Option<SharedString>) {
        if key == self.active {
            return;
        }
        let from = self
            .active
            .as_ref()
            .and_then(|old| self.bounds.borrow().get(old).copied());
        let recent = self.left_at.is_none_or(|at| at.elapsed() < HANDOFF);
        self.slide = match (from, &key) {
            (Some(from), Some(_)) if recent => Some((from, Instant::now())),
            _ => None,
        };
        self.left_at = self.active.is_some().then(Instant::now);
        self.active = key;
    }

    /// Le glissé est-il en cours ? (Le fond de l'onglet attend alors.)
    pub fn sliding(&self) -> bool {
        self.slide.is_some_and(|(_, at)| at.elapsed() < SLIDE)
    }

    /// Une sonde à poser DANS un onglet : relève ses bornes à chaque image.
    pub fn probe(&self, key: SharedString) -> impl IntoElement {
        let bounds = self.bounds.clone();
        canvas(
            move |b, _, _| {
                bounds.borrow_mut().insert(key.clone(), b);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    /// La sonde de l'origine du contenu du groupe.
    pub fn origin_probe(&self) -> impl IntoElement {
        let origin = self.origin.clone();
        canvas(
            move |b, _, _| {
                *origin.borrow_mut() = Some(b);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    /// La boîte qui glisse (à poser en premier enfant du contenu du groupe).
    pub fn sliding_box(&self, window: &mut Window) -> Option<Div> {
        let (from, at) = self.slide?;
        let t = at.elapsed().as_secs_f32() / SLIDE.as_secs_f32();
        if t >= 1.0 {
            return None;
        }
        let to = *self.bounds.borrow().get(self.active.as_ref()?)?;
        let origin = (*self.origin.borrow())?.origin;
        window.request_animation_frame();
        let e = (theme::ease_in_out())(t);
        let lerp = |a: f32, b: f32| a + (b - a) * e;
        let at_x = lerp(f32::from(from.origin.x), f32::from(to.origin.x));
        let at_y = lerp(f32::from(from.origin.y), f32::from(to.origin.y));
        let w = lerp(f32::from(from.size.width), f32::from(to.size.width));
        let h = lerp(f32::from(from.size.height), f32::from(to.size.height));
        let rect = Bounds::new(point(gpui::px(at_x), gpui::px(at_y)), size(gpui::px(w), gpui::px(h)));
        Some(
            div()
                .absolute()
                .left(rect.origin.x - origin.x)
                .top(rect.origin.y - origin.y)
                .w(rect.size.width)
                .h(rect.size.height)
                .rounded(theme::RADIUS_PILL)
                // Verre allumé : la sélection de la référence (`--lg-chrome-lens-bg` = `--lg-pane-selected`).
                .when(!glass::enabled(), |pill| pill.bg(theme::palette().fill_medium))
                .when(glass::enabled(), |pill| {
                    pill.bg(glass::ink::selected_fill())
                        .shadow(vec![glass::ink::selected_shadow()])
                }),
        )
    }
}
