//! LE CADRE EN MOUVEMENT, et sa façon de se poser. PUR, testé.
use tentacle_gpui_kit::motion::spring::{Spring, Sprung};

use super::geometry::Frame;

/// La fin d'un ressort s'étire : ses derniers centièmes durent autant que le reste, et un cadre qui les attend laisse un
/// bord nu contre la fenêtre. Le trajet est donc parcouru un peu plus vite que son ressort, et se POSE net là où il en
/// resterait cette part.
const TAIL: f32 = 0.025;

/// Ce qui reste d'un trajet (1 au départ), sans sa queue. Retourné en plein vol, il peut d'abord dépasser 1.
fn snug(left: f32) -> f32 {
    if left > 1.0 {
        return left;
    }
    ((left - TAIL) / (1.0 - TAIL)).max(0.0)
}

/// La part parcourue d'un trajet, de 0 à 1, posée net elle aussi.
pub(super) fn along(value: f32) -> f32 {
    1.0 - snug(1.0 - value.clamp(0.0, 1.0))
}

/// Une grandeur du cadre, et d'où elle part.
#[derive(Clone, Copy, Debug)]
struct Side {
    from: f32,
    spring: Sprung,
}

impl Side {
    const fn toward(from: f32, to: f32) -> Self {
        Self {
            from,
            spring: Sprung::toward(from, to),
        }
    }

    fn now(&self) -> f32 {
        let to = self.spring.target;
        let whole = self.from - to;
        if whole.abs() < 0.5 {
            return self.spring.value;
        }
        to + whole * snug((self.spring.value - to) / whole)
    }

    fn turn(&mut self) {
        self.from = self.now();
        self.spring.value = self.from;
    }

    fn rests(&self) -> bool {
        (self.now() - self.spring.target).abs() < 0.5
    }
}

/// Le milieu et les deux côtés du cadre ont chacun leur ressort : détourné en route, chacun garde sa vitesse.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moving {
    x: Side,
    y: Side,
    w: Side,
    h: Side,
}

impl Moving {
    pub fn toward(from: Frame, to: Frame) -> Self {
        let ((x, y), (tx, ty)) = (from.center(), to.center());
        Self {
            x: Side::toward(x, tx),
            y: Side::toward(y, ty),
            w: Side::toward(from.w, to.w),
            h: Side::toward(from.h, to.h),
        }
    }

    pub fn aim(&mut self, to: Frame) {
        (self.x.spring.target, self.y.spring.target) = to.center();
        self.w.spring.target = to.w;
        self.h.spring.target = to.h;
    }

    /// Un autre but, en plein vol : il repart d'où on le VOIT, avec sa vitesse.
    pub fn turn(&mut self, to: Frame) {
        for side in [&mut self.x, &mut self.y, &mut self.w, &mut self.h] {
            side.turn();
        }
        self.aim(to);
    }

    /// `width` : le ressort de la largeur. Une page qui se replie dans une affiche en prend la forme avant la taille.
    pub fn step(&mut self, spring: Spring, width: Spring, dt: f32) {
        for side in [&mut self.x, &mut self.y, &mut self.h] {
            side.spring.step(spring, dt);
        }
        self.w.spring.step(width, dt);
    }

    pub fn now(&self) -> Frame {
        let (w, h) = (self.w.now().max(1.0), self.h.now().max(1.0));
        Frame::new(self.x.now() - w / 2.0, self.y.now() - h / 2.0, w, h)
    }

    /// Posé, à moins d'un demi-point.
    pub fn rests(&self) -> bool {
        [self.x, self.y, self.w, self.h].iter().all(Side::rests)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tentacle_gpui_kit::motion::spring::VOYAGE;

    const SCENE: Frame = Frame::new(0.0, 0.0, 1440.0, 810.0);
    const POSTER: Frame = Frame::new(420.0, 560.0, 176.0, 264.0);

    fn run(moving: &mut Moving, frames: usize) {
        for _ in 0..frames {
            moving.step(VOYAGE, VOYAGE, 1.0 / 120.0);
        }
    }

    #[test]
    fn a_frame_turned_around_leaves_from_where_it_is() {
        let mut moving = Moving::toward(POSTER, SCENE);
        run(&mut moving, 12);
        let before = moving.now();
        moving.turn(POSTER);
        assert!((moving.now().w - before.w).abs() < 0.01, "au même endroit");
        run(&mut moving, 1);
        assert!((moving.now().w - before.w).abs() < 90.0, "sans saut");
        run(&mut moving, 120);
        assert!(moving.rests());
    }

    #[test]
    fn it_lands_clean_without_a_bare_edge() {
        let mut moving = Moving::toward(POSTER, SCENE);
        let mut before = moving.now().w;
        let mut landed = None;
        for frame in 1..=120 {
            run(&mut moving, 1);
            let now = moving.now();
            assert!(
                now.w >= before - 0.01 && now.w <= SCENE.w + 0.01,
                "ni recul ni dépassement"
            );
            if landed.is_none() && now.w == SCENE.w {
                landed = Some((frame, now.w - before));
            }
            before = now.w;
        }
        let (frame, last) = landed.unwrap_or_default();
        assert!((20..=42).contains(&frame), "posée en {frame} images");
        assert!(last < 12.0, "elle se pose, elle ne claque pas : {last} points");
        assert_eq!(moving.now(), SCENE);
        assert_eq!(along(0.98), 1.0);
        assert_eq!(along(0.0), 0.0);
    }
}
