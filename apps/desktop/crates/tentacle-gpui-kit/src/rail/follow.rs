//! LA PISTE SUIT LA CARTE QUI S'OUVRE : au bord droit, elle glisse pour la montrer entière, dans le temps et
//! sur la courbe de son ouverture — un seul mouvement — et sans l'ôter de sous le pointeur
//! (`geometry::reveal`).
use std::time::Instant;

use gpui::{Pixels, ScrollHandle, Window, point, px};

use super::{GUTTER_LEFT, GUTTER_RIGHT};
use crate::cards::open::OPENING;
use crate::cards::open::geometry::{Track, reveal};
use crate::theme;

#[derive(Clone, Copy)]
struct Glide {
    from: f32,
    to: f32,
    started: Instant,
}

#[derive(Default)]
pub struct Follower {
    opened: Option<usize>,
    glide: Option<Glide>,
}

impl Follower {
    /// La même, dans une piste dont les marges ne sont pas celles d'une rangée de l'accueil.
    pub fn step_between(
        &mut self,
        (lead, trail): (Pixels, Pixels),
        (scroll, opened): (&ScrollHandle, Option<(usize, f32)>),
        stride: f32,
        window: &mut Window,
    ) -> bool {
        self.advance((f32::from(lead), f32::from(trail)), scroll, opened, stride, window)
    }

    /// À chaque rendu de la rangée. `opened` : le rang de la carte ouverte et sa largeur ouverte ; `stride` :
    /// d'une carte à la suivante. Rend vrai quand la piste se met à suivre (tout autre glissement s'arrête).
    pub fn step(
        &mut self,
        scroll: &ScrollHandle,
        opened: Option<(usize, f32)>,
        stride: f32,
        window: &mut Window,
    ) -> bool {
        self.step_between((GUTTER_LEFT, GUTTER_RIGHT), (scroll, opened), stride, window)
    }

    fn advance(
        &mut self,
        (lead, trail): (f32, f32),
        scroll: &ScrollHandle,
        opened: Option<(usize, f32)>,
        stride: f32,
        window: &mut Window,
    ) -> bool {
        let mut starts = false;
        let rank = opened.map(|(index, _)| index);
        if rank != self.opened {
            self.opened = rank;
            if let Some((index, open)) = opened {
                let bounds = scroll.bounds();
                let pointer = f32::from(window.mouse_position().x - bounds.origin.x);
                let from = -f32::from(scroll.offset().x);
                let track = Track {
                    width: f32::from(bounds.size.width),
                    offset: from,
                    lead,
                    trail,
                    stride,
                };
                let to = reveal(track, index, open, (pointer > 0.0).then_some(pointer));
                starts = (to - from).abs() > 0.5;
                self.glide = starts.then(|| Glide {
                    from,
                    to,
                    started: Instant::now(),
                });
            }
        }
        if let Some(glide) = self.glide {
            let length = if crate::device::reduced_motion() {
                0.001
            } else {
                OPENING.as_secs_f32()
            };
            let t = (glide.started.elapsed().as_secs_f32() / length).min(1.0);
            let at = glide.from + (glide.to - glide.from) * theme::ease_out()(t);
            scroll.set_offset(point(px(-at), px(0.0)));
            if t < 1.0 {
                window.request_animation_frame();
            } else {
                self.glide = None;
            }
        }
        starts
    }

    /// La molette ou une flèche prend la piste : elle ne suit plus.
    pub fn stop(&mut self) {
        self.glide = None;
    }
}
