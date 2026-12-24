//! LA GÉOMÉTRIE d'un voyage : le cadre qui va de la carte à la scène, et ce que chaque page montre autour. PURE, testée.
use gpui::{Bounds, Pixels, SceneZoom, point, px, size};
use tentacle_gpui_kit::motion::spring::{Spring, Sprung};

/// Un rectangle de la fenêtre, en points nus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Frame {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn of(bounds: Bounds<Pixels>) -> Self {
        Self {
            x: bounds.origin.x.into(),
            y: bounds.origin.y.into(),
            w: bounds.size.width.into(),
            h: bounds.size.height.into(),
        }
    }

    pub fn bounds(self) -> Bounds<Pixels> {
        Bounds::new(point(px(self.x), px(self.y)), size(px(self.w), px(self.h)))
    }

    pub fn center(self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// Quelque chose de montrable.
    pub fn stands(self) -> bool {
        self.w > 1.0 && self.h > 1.0
    }

    /// La part de ce cadre qui est dans `window`.
    pub fn seen_in(self, window: Self) -> f32 {
        let w = (self.x + self.w).min(window.x + window.w) - self.x.max(window.x);
        let h = (self.y + self.h).min(window.y + window.h) - self.y.max(window.y);
        (w.max(0.0) * h.max(0.0)) / (self.w * self.h).max(1.0)
    }

    pub fn between(self, to: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            x: mix(self.x, to.x),
            y: mix(self.y, to.y),
            w: mix(self.w, to.w),
            h: mix(self.h, to.h),
        }
    }
}

/// Une homothétie : un point `p` se montre en `p × factor + (x, y)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lens {
    pub factor: f32,
    pub x: f32,
    pub y: f32,
}

impl Lens {
    pub fn show(self, frame: Frame) -> Frame {
        Frame {
            x: frame.x * self.factor + self.x,
            y: frame.y * self.factor + self.y,
            w: frame.w * self.factor,
            h: frame.h * self.factor,
        }
    }

    pub fn zoom(self, clip: Frame) -> SceneZoom<Pixels> {
        SceneZoom {
            factor: self.factor,
            offset: point(px(self.x), px(self.y)),
            clip: clip.bounds(),
            hidden: false,
        }
    }
}

/// La PAGE OUVERTE vue par le cadre : sa scène le COUVRE toujours, cadrée comme son image (`focus`). Posée sur la
/// scène, l'homothétie est l'identité.
pub(crate) fn inside(scene: Frame, frame: Frame, focus: (f32, f32)) -> Lens {
    let factor = (frame.w / scene.w).max(frame.h / scene.h);
    Lens {
        factor,
        x: frame.x + (frame.w - scene.w * factor) * focus.0 - scene.x * factor,
        y: frame.y + (frame.h - scene.h * factor) * focus.1 - scene.y * factor,
    }
}

/// LA CAMÉRA sur la page d'où l'on vient : elle s'approche de la carte autant que le cadre grandit, donc ses voisines
/// s'écartent et sortent de la fenêtre. La carte reste ENTIÈRE sous le cadre, quelles que soient leurs proportions : on
/// ne voit jamais qu'un objet. Posée sur la carte, l'homothétie est l'identité.
pub(crate) fn around(card: Frame, frame: Frame) -> Lens {
    let factor = (frame.w / card.w).min(frame.h / card.h).max(0.0);
    let ((cx, cy), (fx, fy)) = (card.center(), frame.center());
    Lens {
        factor,
        x: fx - cx * factor,
        y: fy - cy * factor,
    }
}

/// Où poser l'image entière pour qu'elle couvre `boxed`, cadrée à `focus`.
pub(crate) fn covering(boxed: Frame, image: (f32, f32), focus: (f32, f32)) -> Frame {
    let scale = (boxed.w / image.0.max(1.0)).max(boxed.h / image.1.max(1.0));
    let (w, h) = (image.0 * scale, image.1 * scale);
    Frame {
        x: boxed.x + (boxed.w - w) * focus.0,
        y: boxed.y + (boxed.h - h) * focus.1,
        w,
        h,
    }
}

/// Où poser l'image entière pour qu'elle TIENNE dans `boxed`, au milieu : un film et ses bandes noires.
pub(crate) fn standing(boxed: Frame, image: (f32, f32)) -> Frame {
    let scale = (boxed.w / image.0.max(1.0)).min(boxed.h / image.1.max(1.0));
    let (w, h) = (image.0 * scale, image.1 * scale);
    Frame {
        x: boxed.x + (boxed.w - w) / 2.0,
        y: boxed.y + (boxed.h - h) / 2.0,
        w,
        h,
    }
}

/// Le cadre en mouvement : son milieu et ses deux côtés ont chacun leur ressort — détourné en route, chacun garde sa
/// vitesse.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moving {
    x: Sprung,
    y: Sprung,
    w: Sprung,
    h: Sprung,
}

impl Moving {
    pub fn toward(from: Frame, to: Frame) -> Self {
        let ((x, y), (tx, ty)) = (from.center(), to.center());
        Self {
            x: Sprung::toward(x, tx),
            y: Sprung::toward(y, ty),
            w: Sprung::toward(from.w, to.w),
            h: Sprung::toward(from.h, to.h),
        }
    }

    pub fn aim(&mut self, to: Frame) {
        (self.x.target, self.y.target) = to.center();
        self.w.target = to.w;
        self.h.target = to.h;
    }

    /// `width` : le ressort de la largeur. Une page qui se replie dans une affiche en prend la forme avant la taille.
    pub fn step(&mut self, spring: Spring, width: Spring, dt: f32) {
        for side in [&mut self.x, &mut self.y, &mut self.h] {
            side.step(spring, dt);
        }
        self.w.step(width, dt);
    }

    pub fn now(&self) -> Frame {
        let (w, h) = (self.w.value.max(1.0), self.h.value.max(1.0));
        Frame::new(self.x.value - w / 2.0, self.y.value - h / 2.0, w, h)
    }

    /// Posé, à moins d'un demi-point.
    pub fn rests(&self) -> bool {
        [self.x, self.y, self.w, self.h].iter().all(|side| side.rests(0.4))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tentacle_gpui_kit::motion::spring::VOYAGE;

    const WINDOW: Frame = Frame::new(0.0, 0.0, 1440.0, 900.0);
    const SCENE: Frame = Frame::new(0.0, 0.0, 1440.0, 810.0);
    const POSTER: Frame = Frame::new(420.0, 560.0, 176.0, 264.0);
    const FOCUS: (f32, f32) = (0.5, 0.3);

    fn near(ours: f32, theirs: f32) {
        assert!((ours - theirs).abs() < 0.01, "{ours} au lieu de {theirs}");
    }

    #[test]
    fn both_pages_are_untouched_where_they_rest() {
        for lens in [inside(SCENE, SCENE, FOCUS), around(POSTER, POSTER)] {
            near(lens.factor, 1.0);
            near(lens.x, 0.0);
            near(lens.y, 0.0);
        }
    }

    #[test]
    fn the_scene_always_covers_the_frame_and_the_card_stays_under_it() {
        for t in [0.0, 0.1, 0.35, 0.7, 1.0] {
            let frame = POSTER.between(SCENE, t);
            let scene = inside(SCENE, frame, FOCUS).show(SCENE);
            assert!(scene.x <= frame.x + 0.01 && scene.y <= frame.y + 0.01, "{t}");
            assert!(scene.x + scene.w >= frame.x + frame.w - 0.01, "{t}");
            assert!(scene.y + scene.h >= frame.y + frame.h - 0.01, "{t}");
            let card = around(POSTER, frame).show(POSTER);
            near(card.center().0, frame.center().0);
            near(card.center().1, frame.center().1);
            assert!(
                card.w <= frame.w + 0.01 && card.h <= frame.h + 0.01,
                "elle ne dépasse pas : {t}"
            );
        }
    }

    #[test]
    fn neighbours_part_as_the_card_grows() {
        let next = |t: f32| {
            let next = Frame::new(POSTER.x + 190.0, POSTER.y, 176.0, 264.0);
            around(POSTER, POSTER.between(SCENE, t)).show(next).x
        };
        assert!(
            next(0.2) > next(0.0) + 40.0 && next(0.5) > next(0.2),
            "la voisine s'écarte"
        );
    }

    #[test]
    fn a_frame_turned_around_leaves_from_where_it_is() {
        let mut moving = Moving::toward(POSTER, SCENE);
        for _ in 0..12 {
            moving.step(VOYAGE, VOYAGE, 1.0 / 120.0);
        }
        let before = moving.now();
        moving.aim(POSTER);
        moving.step(VOYAGE, VOYAGE, 1.0 / 120.0);
        assert!((moving.now().w - before.w).abs() < 90.0, "sans saut");
        for _ in 0..120 {
            moving.step(VOYAGE, VOYAGE, 1.0 / 120.0);
        }
        assert!(moving.rests());
    }

    #[test]
    fn an_image_covers_its_box_at_its_focus() {
        let placed = covering(SCENE, (1000.0, 1000.0), FOCUS);
        assert_eq!((placed.w, placed.h), (1440.0, 1440.0));
        near(placed.y, (810.0 - 1440.0) * 0.3);
        let film = standing(WINDOW, (2390.0, 1000.0));
        assert_eq!((film.x, film.w), (0.0, 1440.0));
        near(film.y + film.h / 2.0, 450.0);
        assert!(POSTER.seen_in(WINDOW) > 0.99 && Frame::new(0.0, -700.0, 1440.0, 810.0).seen_in(WINDOW) < 0.2);
    }
}
