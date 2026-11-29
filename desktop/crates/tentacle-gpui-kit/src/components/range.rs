//! Le CURSEUR commun (`.ctl-range` de `theme/controls.css`) : 24 de haut, une piste de 6 en pilule
//! (`--gauge-track`), remplie du DÉGRADÉ DE JAUGE jusqu'à la valeur, le pouce blanc de 18 (liseré
//! blanc de 2, ombre `0 1px 3px` à 0,45) — un peu plus grand au survol (`scale(1.15)`). Un appui
//! pose la valeur, le glisser la suit, au pas donné.
//!
//! ```ignore
//! Range::new("reco-adventure", value, 0.0..=1.0).step(0.1).on_change(|value, window, cx| …)
//! ```
//! Clavier : Tab l'atteint ; ← ↓ et → ↑ font un pas (1 % sans pas donné), Début / Fin aux bouts ;
//! au focus clavier, le pouce grandit et prend l'anneau (`--border-focus`, halo d'accent de 4 à 0,35).
use std::ops::RangeInclusive;
use std::rc::Rc;

use gpui::{
    App, Bounds, BoxShadow, ElementId, Hsla, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, RenderOnce, Window, canvas, div, point, prelude::*, px, relative,
};

use crate::theme::{self, hex, hex_alpha};

type OnChange = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Range {
    id: ElementId,
    value: f32,
    bounds: RangeInclusive<f32>,
    step: f32,
    on_change: Option<OnChange>,
}

/// Ce que le curseur garde d'une image à l'autre : sa place, et s'il est tenu.
#[derive(Default)]
struct Held {
    frame: Option<Bounds<Pixels>>,
    dragging: bool,
}

impl Range {
    pub fn new(id: impl Into<ElementId>, value: f32, bounds: RangeInclusive<f32>) -> Self {
        Self {
            id: id.into(),
            value,
            bounds,
            step: 0.0,
            on_change: None,
        }
    }

    /// Le pas (0 : continu).
    pub fn step(mut self, step: f32) -> Self {
        self.step = step.max(0.0);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }
}

/// La valeur sous le pointeur, au pas, bornée.
fn value_at(x: Pixels, frame: Bounds<Pixels>, bounds: &RangeInclusive<f32>, step: f32) -> f32 {
    let (low, high) = (*bounds.start(), *bounds.end());
    let share = ((x - frame.origin.x) / frame.size.width).clamp(0.0, 1.0);
    let raw = low + share * (high - low);
    let stepped = if step > 0.0 {
        low + ((raw - low) / step).round() * step
    } else {
        raw
    };
    stepped.clamp(low, high)
}

impl RenderOnce for Range {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let held = window.use_keyed_state(self.id.clone(), cx, |_, _| Held::default());
        let (low, high) = (*self.bounds.start(), *self.bounds.end());
        let share = if high > low {
            ((self.value - low) / (high - low)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let probe = {
            let held = held.clone();
            canvas(
                move |frame, _, cx| held.update(cx, |held, _| held.frame = Some(frame)),
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
        };
        let track = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(9.0))
            .h(px(6.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.gauge_track)
            .child(
                div()
                    .h_full()
                    .w(relative(share))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::gauge_gradient()),
            );
        let group = format!("range-{}", self.id);
        let focus = crate::focus::handle(self.id.clone(), window, cx);
        let ring = crate::focus::shows_ring(&focus, window);
        let mut shadows = vec![BoxShadow {
            color: Hsla::from(hex_alpha(0, 0.45)),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(3.0),
            spread_radius: px(0.0),
            inset: false,
        }];
        if ring {
            shadows.push(BoxShadow {
                color: Hsla::from(gpui::Rgba { a: 0.35, ..p.accent }),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(4.0),
                inset: false,
            });
        }
        let thumb = div()
            .absolute()
            .top(px(3.0))
            .left(relative(share))
            .ml(px(-9.0))
            .size(px(18.0))
            .rounded(theme::RADIUS_PILL)
            .bg(hex(0xFFFFFF))
            .border_2()
            .border_color(if ring { p.border_focus } else { hex(0xFFFFFF) })
            .shadow(shadows)
            // `scale(1.15)` autour du centre : la boîte grandit d'autant de chaque côté.
            .when(ring, |thumb| thumb.size(px(20.7)).top(px(1.65)).ml(px(-10.35)))
            .group_hover(group.clone(), |style| style.size(px(20.7)).top(px(1.65)).ml(px(-10.35)));
        let (bounds, step) = (self.bounds.clone(), self.step);
        let key_change = self.on_change.clone();
        let key_step = if step > 0.0 { step } else { (high - low) / 100.0 };
        let value = self.value;
        let (down_change, move_change) = (self.on_change.clone(), self.on_change);
        let (down_held, move_held, up_held, out_held) = (held.clone(), held.clone(), held.clone(), held);
        let (down_bounds, move_bounds) = (bounds.clone(), bounds);
        div()
            .id(self.id)
            .group(group)
            .relative()
            .w_full()
            .h(px(24.0))
            .cursor_pointer()
            .track_focus(&focus)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let next = match event.keystroke.key.as_str() {
                    "left" | "down" => value - key_step,
                    "right" | "up" => value + key_step,
                    "home" => low,
                    "end" => high,
                    _ => return,
                };
                cx.stop_propagation();
                if let Some(change) = &key_change {
                    change(next.clamp(low, high), window, cx);
                }
            })
            .child(probe)
            .child(track)
            .child(thumb)
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
                let frame = down_held.update(cx, |held, _| {
                    held.dragging = true;
                    held.frame
                });
                if let (Some(frame), Some(change)) = (frame, &down_change) {
                    change(value_at(event.position.x, frame, &down_bounds, step), window, cx);
                }
            })
            .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                let (dragging, frame) = {
                    let held = move_held.read(cx);
                    (held.dragging, held.frame)
                };
                if let (true, Some(frame), Some(change)) = (dragging && event.dragging(), frame, &move_change) {
                    change(value_at(event.position.x, frame, &move_bounds, step), window, cx);
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up_held.update(cx, |held, _| held.dragging = false)
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                out_held.update(cx, |held, _| held.dragging = false)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::value_at;
    use gpui::{Bounds, point, px, size};

    #[test]
    fn la_valeur_sous_le_pointeur_au_pas() {
        let frame = Bounds::new(point(px(100.0), px(0.0)), size(px(200.0), px(24.0)));
        assert_eq!(value_at(px(200.0), frame, &(0.0..=1.0), 0.0), 0.5);
        assert!(
            (value_at(px(161.0), frame, &(0.0..=1.0), 0.1) - 0.3).abs() < 1e-6,
            "au pas de 0,1"
        );
        assert_eq!(value_at(px(50.0), frame, &(0.0..=10.0), 1.0), 0.0, "bornée à gauche");
        assert_eq!(value_at(px(400.0), frame, &(0.0..=10.0), 1.0), 10.0, "bornée à droite");
    }
}
