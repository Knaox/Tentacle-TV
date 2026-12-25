//! LES FLÈCHES de la bande de la scène : une à chaque bout où elle continue, le temps du survol.
//!
//! Elles débordent de la bande, et elles couvrent ses vignettes : la souris posée dessus n'est plus « dans » la bande
//! pour GPUI, et la flèche s'en irait sous elle (25/12). Le survol se tient donc par leur PLACE (`rail::arrow::hot_in`),
//! et ce qu'elles couvrent ne reçoit ni survol ni clic : une flèche choisissait aussi le titre dessous.
use std::time::Instant;

use gpui::{AnyElement, Bounds, ClickEvent, Context, Window, div, point, prelude::*, px, size};
use tentacle_gpui_kit::components::{ButtonVariant, IconButton};
use tentacle_gpui_kit::rail::arrow::{Hot, hot_in};
use tentacle_gpui_kit::rail::scroll::{Glide, ScrollSide, scroll_edges};
use tentacle_gpui_kit::{Icon, device, motion, theme};

use super::Scene;
use super::layout::RING;

/// Le côté du bouton, et ce qui en déborde de la bande.
const SIDE: f32 = 44.0;
const OUTSIDE: f32 = 14.0;

impl Scene {
    /// La flèche sous la souris, d'après sa place.
    fn hot_arrow(&self, window: &Window) -> Hot {
        let band = self.strip.bounds();
        let room = RING - OUTSIDE;
        let around = Bounds::new(
            point(band.origin.x + px(room), band.origin.y),
            size(band.size.width - px(2.0 * room), band.size.height),
        );
        hot_in(window.mouse_position(), around, SIDE)
    }

    /// La souris est-elle à la bande : dessus, ou sur l'une de ses flèches montrées.
    pub(super) fn aim_strip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let held = self.strip_hovered && self.hot_arrow(window).is_some();
        self.strip_hover(self.strip_under || held, cx);
    }

    /// Le pas d'une flèche, en route.
    pub(super) fn glide_strip(&mut self, window: &mut Window) {
        let Some(glide) = self.strip_glide else { return };
        let (at, done) = glide.at();
        self.strip.set_offset(point(px(-at), px(0.0)));
        if done {
            self.strip_glide = None;
        } else {
            window.request_animation_frame();
        }
    }

    fn step_strip(&mut self, side: ScrollSide, stride: f32, cx: &mut Context<Self>) {
        let (at, range) = (-f32::from(self.strip.offset().x), f32::from(self.strip.max_offset().x));
        // Un clic pendant qu'elle glisse encore part de là où elle va.
        let from = self.strip_glide.map_or(at, |glide| glide.to);
        let to = match side {
            ScrollSide::Left => from - stride,
            ScrollSide::Right => from + stride,
        };
        let to = to.clamp(0.0, range);
        if device::reduced_motion() {
            self.strip.set_offset(point(px(-to), px(0.0)));
        } else {
            self.strip_glide = Some(Glide {
                from: at,
                to,
                started: Instant::now(),
            });
        }
        cx.notify();
    }

    pub(super) fn arrows(
        &self,
        more: bool,
        stride: f32,
        height: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let level = motion::transition(
            "scene.strip.arrows",
            more && self.strip_hovered,
            theme::DURATION_HOVER,
            theme::ease_css(),
            window,
            cx,
        );
        if !more || level <= 0.001 {
            return Vec::new();
        }
        let (offset, range) = (-f32::from(self.strip.offset().x), f32::from(self.strip.max_offset().x));
        let (left, right) = scroll_edges(offset, range);
        let hot = self.hot_arrow(window);
        let mut arrows = Vec::new();
        for (side, there) in [(ScrollSide::Left, left), (ScrollSide::Right, right)] {
            // Au bout, la flèche part ; sa place couvre encore la vignette arrivée dessous tant que la souris y est.
            if !there && hot != Some(side) {
                continue;
            }
            let (name, glyph) = match side {
                ScrollSide::Left => ("scene.strip.prev", Icon::CaretLeft),
                ScrollSide::Right => ("scene.strip.next", Icon::CaretRight),
            };
            let button = there.then(|| {
                IconButton::new(name, glyph)
                    .variant(ButtonVariant::OnMedia)
                    .on_click(cx.listener(move |scene, _: &ClickEvent, _, cx| scene.step_strip(side, stride, cx)))
            });
            let place = div()
                .id(format!("{name}.place"))
                .absolute()
                .top(px((height - SIDE) / 2.0))
                .size(px(SIDE))
                .block_mouse_except_scroll()
                .on_hover(cx.listener(|scene, _: &bool, window, cx| scene.aim_strip(window, cx)))
                .opacity(level)
                .children(button);
            let place = match side {
                ScrollSide::Left => place.left(px(-OUTSIDE)),
                ScrollSide::Right => place.right(px(-OUTSIDE)),
            };
            arrows.push(place.into_any_element());
        }
        arrows
    }
}
