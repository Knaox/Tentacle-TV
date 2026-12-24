//! LE FIL SUIT la conversation : tant qu'on est en bas, ce qui arrive le fait glisser d'un même mouvement, la bulle
//! montant avec lui ; remonté pour relire, il ne bouge plus et une pastille compte ce qui attend en bas. Mon propre
//! message ramène toujours au bas.
use std::time::Instant;

use gpui::{Context, Pixels, ScrollHandle, Window, point, px};
use tentacle_gpui_kit::device;

use super::Chat;

/// À moins de tant du bas, on y est.
const NEAR: f32 = 28.0;
/// Le glissement rattrape l'essentiel de son chemin en ce temps (constante de temps, ms) : 220 ms en tout.
const GLIDE_MS: f32 = 55.0;
/// Il ne part jamais de plus loin que ça : une longue absence arrive d'un coup, puis se pose.
const FARTHEST: f32 = 260.0;

#[derive(Default)]
pub struct Follow {
    /// Le fil est ouvert, et combien d'entrées il montrait.
    open: bool,
    seen: usize,
    /// On est remonté dans le fil.
    away: bool,
    /// Ce qui est arrivé pendant qu'on relisait.
    pub behind: usize,
    /// Le glissement en cours : sa dernière image, et combien il en a faites.
    glide: Option<(Instant, u32)>,
    /// La molette vient de passer : où l'on est se relit au prochain dessin.
    wheeled: bool,
}

/// Ce qui reste à descendre.
fn left(scroll: &ScrollHandle) -> f32 {
    f32::from(scroll.max_offset().y + scroll.offset().y).max(0.0)
}

/// Le chemin qui reste après une image de `ms`. PUR.
fn eased(left: f32, ms: f32) -> f32 {
    let left = left.min(FARTHEST) * (-ms / GLIDE_MS).exp();
    if left < 0.5 { 0.0 } else { left }
}

fn put(scroll: &ScrollHandle, left: f32) {
    let x: Pixels = scroll.offset().x;
    scroll.set_offset(point(x, px(left) - scroll.max_offset().y));
}

impl Chat {
    /// Le fil s'ouvre, ou change de place : au prochain dessin, il est en bas, sans mouvement.
    pub(super) fn thread_opens(&mut self) {
        self.follow = Follow::default();
        self.known.clear();
        self.edge.borrow_mut().clear();
    }

    pub(super) fn thread_wheeled(&mut self, cx: &mut Context<Self>) {
        self.follow.wheeled = true;
        self.follow.glide = None;
        cx.notify();
    }

    pub(super) fn go_down(&mut self, cx: &mut Context<Self>) {
        (self.follow.away, self.follow.behind) = (false, 0);
        self.follow.glide = Some((Instant::now(), 0));
        cx.notify();
    }

    /// À chaque dessin du fil : `count` entrées, dont la dernière est la mienne (`mine`). Vrai : il s'ouvre.
    pub(super) fn thread_follows(&mut self, count: usize, mine: bool, window: &Window) -> bool {
        let follow = &mut self.follow;
        if !follow.open {
            *follow = Follow {
                open: true,
                seen: count,
                ..Follow::default()
            };
            self.scroll.scroll_to_bottom();
            return true;
        }
        if std::mem::take(&mut follow.wheeled) {
            follow.away = left(&self.scroll) > NEAR;
        }
        if !follow.away {
            follow.behind = 0;
        }
        if count > follow.seen {
            if follow.away && !mine {
                follow.behind += count - follow.seen;
            } else {
                (follow.away, follow.behind) = (false, 0);
                follow.glide = Some((Instant::now(), 0));
            }
        }
        follow.seen = count;
        let Some((last, frames)) = follow.glide else {
            return false;
        };
        let now = Instant::now();
        let remains = if device::reduced_motion() {
            0.0
        } else {
            eased(left(&self.scroll), now.duration_since(last).as_secs_f32() * 1000.0)
        };
        // La ligne arrivée n'a sa hauteur qu'à la deuxième image.
        if frames > 0 {
            put(&self.scroll, remains);
        }
        follow.glide = (frames < 3 || remains > 0.0).then_some((now, frames + 1));
        window.request_animation_frame();
        false
    }
}

#[cfg(test)]
mod tests {
    use super::eased;

    #[test]
    fn the_thread_reaches_the_bottom_quickly_and_stops() {
        let mut left = 90.0;
        let mut frames = 0;
        while left > 0.0 {
            left = eased(left, 16.7);
            frames += 1;
        }
        assert!((10..=20).contains(&frames), "{frames} images");
        // Une longue absence : pas de traversée du fil entier.
        assert!(eased(9_000.0, 16.7) < 260.0);
    }
}
