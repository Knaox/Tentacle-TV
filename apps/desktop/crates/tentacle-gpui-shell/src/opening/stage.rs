//! LA SCÈNE, en trois couches comme sur le mobile : sous l'écran (la nuit, la lueur, les bras arrière, la tête), l'écran
//! — L'APP ELLE-MÊME, réduite par `Window::set_scene_zoom` —, puis dessus (la vitre qui s'ouvre d'un cercle, le cadre,
//! le visage, le bouton, le chapeau, les bras avant).
//!
//! La vitre se peint SUR l'app, avec un trou : le cercle qui s'ouvre depuis le bouton, coupé à la fenêtre allumée aux
//! coins ronds. GPUI ne rogne qu'à des rectangles ; un trou, lui, prend la forme qu'on veut.
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, Bounds, Hsla, IntoElement, ObjectFit, Pixels, RenderImage, SceneZoom, Window, canvas, div, fill, img,
    point, prelude::*, px, size,
};

use super::camera::View;
use super::figure::{Ink, paint};
use super::lights::Lights;
use super::logo::Logo;
use super::outline::{Mesh, band, reach, rounded};
use super::score::{self, LIT_AT};
use super::track::{Affine, Rect, Track, at};

/// Un instant de l'ouverture, prêt à peindre.
#[derive(Clone, Copy)]
pub(super) struct Moment {
    pub view: View,
    pub scene: f32,
    pub idle: f32,
    pub idle_weight: f32,
}

impl Moment {
    fn lit(&self) -> bool {
        self.scene >= LIT_AT
    }

    fn pose(&self, track: &Track) -> (Affine, f32) {
        let (pose, opacity) = track.pose(self.scene);
        (self.view.affine().then(pose), opacity)
    }

    /// Une boîte du logo, en points.
    fn seen(&self, rect: Rect) -> Bounds<Pixels> {
        let (x, y) = self.view.affine().apply((rect.x, rect.y));
        let zoom = self.view.zoom;
        Bounds::new(point(px(x), px(y)), size(px(rect.width * zoom), px(rect.height * zoom)))
    }
}

/// Une lumière ronde autour d'un point du logo.
fn light(
    image: &Option<Arc<RenderImage>>,
    moment: &Moment,
    center: (f32, f32),
    radius: f32,
    opacity: f32,
) -> Option<AnyElement> {
    let image = image.clone().filter(|_| opacity > 0.002)?;
    let disc = moment.seen(Rect {
        x: center.0 - radius,
        y: center.1 - radius,
        width: radius * 2.0,
        height: radius * 2.0,
        radius: 0.0,
    });
    // Le filtre lit un point au-delà du bord : dans l'atlas, c'est l'image voisine. Ce bord, déjà éteint, est rogné.
    let edge = disc.size.width * 0.015;
    Some(
        div()
            .absolute()
            .left(disc.origin.x + edge)
            .top(disc.origin.y + edge)
            .w(disc.size.width - edge * 2.0)
            .h(disc.size.height - edge * 2.0)
            .overflow_hidden()
            .child(
                img(image)
                    .object_fit(ObjectFit::Fill)
                    .absolute()
                    .left(-edge)
                    .top(-edge)
                    .w(disc.size.width)
                    .h(disc.size.height)
                    .opacity(opacity),
            )
            .into_any_element(),
    )
}

/// La nuit et ce qui est DERRIÈRE l'écran ; tout ce qui se peint après est l'app, dans l'écran.
pub(super) fn below(moment: Moment, logo: &Rc<Logo>, lights: &Lights, ground: Hsla) -> AnyElement {
    let (glow, opacity) = score::GLOW.pose(moment.scene);
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(super::ink())
        .children(light(&lights.glow, &moment, score::GLOW.pivot, 250.0 * glow.a, opacity))
        .child(painted(logo, move |logo, window| {
            for (arm, track) in logo.back_arms.iter().zip([&score::BACK_ARM_0, &score::BACK_ARM_1]) {
                let (place, opacity) = moment.pose(track);
                arm.paint(place, opacity, window);
            }
            let (place, opacity) = moment.pose(&score::BODY);
            for piece in &logo.head {
                piece.paint(place, opacity, window);
            }
            // La vitre passe aussi DESSOUS : aucun filet des bras au bord de l'app.
            logo.glass.paint(place, opacity, window);
            show_app(&moment, ground, window);
        }))
        .into_any_element()
}

/// L'app, dans la fenêtre allumée. Éteinte, elle se peint quand même (ses images montent), sans être montrée.
fn show_app(moment: &Moment, ground: Hsla, window: &mut Window) {
    let lit = moment.seen(moment.view.lit);
    if moment.lit() {
        // L'aplat de la page : la racine l'a peint avant la nuit, donc dessous.
        window.paint_quad(fill(lit, ground));
    }
    let (x, y) = moment.view.app_offset();
    window.set_scene_zoom(Some(SceneZoom {
        factor: moment.view.app,
        offset: point(px(x), px(y)),
        clip: lit,
        hidden: !moment.lit(),
    }));
}

/// La vitre autour de ce que le cercle a découvert : une bande, du trou au bord du cadre, vue du bouton. Des rayons
/// réguliers pour le cercle, et un par point des coins ronds : espacés seulement, ils les coupaient en biseau.
fn open_glass(lit: Rect, opened: f32) -> Mesh {
    const RAYS: usize = 120;
    let corners = rounded(lit).into_iter().chain(rounded(score::INNER));
    let mut angles: Vec<f32> = (0..RAYS)
        .map(|index| std::f32::consts::TAU * index as f32 / RAYS as f32 - std::f32::consts::PI)
        .chain(corners.map(|at| (at.1 - score::PLAY.1).atan2(at.0 - score::PLAY.0)))
        .collect();
    angles.sort_by(f32::total_cmp);
    let (hole, edge): (Vec<_>, Vec<_>) = angles
        .into_iter()
        .map(|angle| {
            let (sin, cos) = angle.sin_cos();
            let edge = reach(score::INNER, score::PLAY, (cos, sin));
            let hole = reach(lit, score::PLAY, (cos, sin)).min(score::REACH * opened).min(edge);
            let on = |distance: f32| (score::PLAY.0 + cos * distance, score::PLAY.1 + sin * distance);
            (on(hole), on(edge))
        })
        .unzip();
    band(&hole, &edge)
}

/// Une couche de formes, sur toute la fenêtre.
fn painted(logo: &Rc<Logo>, paint: impl Fn(&Logo, &mut Window) + 'static) -> AnyElement {
    let logo = logo.clone();
    canvas(|_, _, _| (), move |_, (), window, _| paint(&logo, window))
        .absolute()
        .inset_0()
        .into_any_element()
}

/// Ce qui est DEVANT l'écran, peint en dernier.
pub(super) fn above(moment: Moment, logo: &Rc<Logo>, lights: &Lights) -> Vec<AnyElement> {
    let mut layers = vec![painted(logo, move |_, window| {
        // L'app s'arrête ici.
        window.set_scene_zoom(None);
        let (place, opacity) = moment.pose(&score::BODY);
        if moment.lit() {
            let mesh = open_glass(moment.view.lit, at(score::REVEAL, moment.scene));
            paint(&mesh, &Ink::blend(&score::GLASS_FILL), place, opacity, window);
        }
    })];
    let (flash, opacity) = score::FLASH.pose(moment.scene);
    if let Some(flash) = light(&lights.flash, &moment, score::PLAY, score::REACH * flash.a, opacity) {
        // L'éclair reste dans la vitre ; le cadre, peint après lui, en couvre les coins.
        let glass = moment.seen(score::INNER);
        layers.push(
            div()
                .absolute()
                .left(glass.origin.x)
                .top(glass.origin.y)
                .w(glass.size.width)
                .h(glass.size.height)
                .overflow_hidden()
                .child(div().absolute().left(-glass.origin.x).top(-glass.origin.y).child(flash))
                .into_any_element(),
        );
    }
    layers.push(painted(logo, move |logo, window| body(&moment, logo, window)));
    for (sparkle, radius, _) in &score::SPARKLES {
        let (pose, opacity) = sparkle.pose(moment.idle, moment.idle_weight);
        let size = pose.a.hypot(pose.b) * radius * 1.9;
        layers.extend(light(&lights.spark, &moment, sparkle.pivot, size, opacity));
    }
    layers.push(painted(logo, move |logo, window| front(&moment, logo, window)));
    layers
}

/// Le corps : le cadre, les yeux, le visage, l'onde, le bouton.
fn body(moment: &Moment, logo: &Logo, window: &mut Window) {
    let (whole, shown) = moment.pose(&score::BODY);
    logo.frame.paint(whole, shown, window);
    let eyes = [(&score::EYE_0, &score::HOLD_EYE_0), (&score::EYE_1, &score::HOLD_EYE_1)];
    for (eye, (track, wait)) in logo.eyes.iter().zip(eyes) {
        let (blink, _) = track.pose(moment.scene);
        let (idle, _) = wait.pose(moment.idle, moment.idle_weight);
        for piece in eye {
            piece.paint(whole.then(blink).then(idle), shown, window);
        }
    }
    for piece in &logo.face {
        piece.paint(whole, shown, window);
    }
    let (wave, opacity) = score::RING.pose(moment.scene);
    logo.ring.paint(whole.then(wave), shown * opacity, window);
    // L'onde de l'attente : la sienne.
    let (wave, opacity) = score::HOLD_RING.pose(moment.idle, moment.idle_weight);
    logo.ring.paint(whole.then(wave), shown * opacity, window);
    let (press, opacity) = score::PLAY_BUTTON.pose(moment.scene);
    let (beat, _) = score::HOLD_PLAY.pose(moment.idle, moment.idle_weight);
    logo.play.paint(whole.then(press).then(beat), shown * opacity, window);
}

/// Les étincelles, le chapeau, puis les bras avant, qui filent plus vite que le reste.
fn front(moment: &Moment, logo: &Logo, window: &mut Window) {
    let camera = moment.view.affine();
    for (sparkle, radius, pink) in &score::SPARKLES {
        let (pose, opacity) = sparkle.pose(moment.idle, moment.idle_weight);
        let place = camera
            .then(pose)
            .then(Affine::shift(sparkle.pivot.0, sparkle.pivot.1))
            .then(Affine::scale(*radius, *radius));
        let star = if *pink { &logo.star_pink } else { &logo.star };
        star.paint(place, opacity, window);
    }
    let (place, opacity) = moment.pose(&score::HAT);
    for piece in &logo.hat {
        piece.paint(place, opacity, window);
    }
    let away = at(score::ARMS_AWAY_SCALE, moment.scene);
    let left = at(score::ARMS_AWAY_OPACITY, moment.scene);
    for (arm, track) in logo.front_arms.iter().zip([&score::FRONT_ARM_0, &score::FRONT_ARM_1]) {
        let (pose, opacity) = track.pose(moment.scene);
        let place = camera.then(Affine::scale(away, away).around(score::TARGET)).then(pose);
        for piece in arm {
            piece.paint(place, opacity * left, window);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(mesh: &[(f32, f32)]) -> f32 {
        mesh.chunks(3)
            .map(|t| ((t[1].0 - t[0].0) * (t[2].1 - t[0].1) - (t[2].0 - t[0].0) * (t[1].1 - t[0].1)).abs() / 2.0)
            .sum()
    }

    fn surface(rect: Rect) -> f32 {
        rect.width * rect.height - (4.0 - std::f32::consts::PI) * rect.radius * rect.radius
    }

    #[test]
    fn the_glass_is_whole_then_exactly_around_the_app_round_corners_included() {
        let glass = surface(score::INNER);
        assert!((area(&open_glass(score::INNER, 0.0)) - glass).abs() < glass * 1e-3);
        for radius in [7.0, 1.5, 0.0] {
            let lit = Rect {
                x: 63.5,
                y: 114.7,
                width: 113.0,
                height: 70.6,
                radius,
            };
            let left = area(&open_glass(lit, 1.0));
            let wanted = glass - surface(lit);
            assert!(
                (left - wanted).abs() < 1.0,
                "rayon {radius} : {left} au lieu de {wanted}"
            );
        }
    }
}
