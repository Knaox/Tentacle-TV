//! L'AFFICHE QUI REPREND SES COULEURS : ce qui n'est pas encore là est en gris et en retrait ; la couleur monte du
//! pied à mesure que l'élément arrive, un trait vif à la frontière. Générique : une part de 0 à 1, une image.
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, AnyElement, Context, Div, div, linear_color_stop, linear_gradient, prelude::*, px, size,
};
use tentacle_client::ViewImage;
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::{device, theme};

use crate::pane::Pane;
use crate::{look, media};

/// Le retrait de la part qui n'est pas arrivée.
const DIM: f32 = 0.5;
/// Le trait de la frontière.
const LINE: f32 = 3.0;
const SHADE: f32 = 96.0;
/// Le temps d'une montée, et le pas (en parts de l'affiche) en dessous duquel la couleur se pose sans monter.
const CLIMB: Duration = Duration::from_millis(900);
const STEP: f32 = 0.012;
/// Un gris, à un centième près : 0 veut dire « aucune saturation demandée » dans le cache des images.
const GRAY: f32 = 0.01;

/// La hauteur en couleurs d'un cadre haut de `height`, au demi-point : rien ne tremble d'une seconde à l'autre. PUR,
/// testé.
fn lit_height(height: f32, share: f32) -> f32 {
    (height * share.clamp(0.0, 1.0) * 2.0).round() / 2.0
}

/// L'ombre du haut d'une affiche, sous son pourcentage : il se lit aussi sur une affiche claire presque arrivée.
pub(super) fn figure_shade(clip: CardClip) -> Div {
    let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
    clip.top(px(SHADE))
        .bg(linear_gradient(180.0, stop(0.66, 0.0), stop(0.0, 1.0)))
}

impl Pane {
    /// `share` : ce que l'élément a déjà de ses couleurs. Le cadre fait `frame` ; les couleurs du lieu (le trait) sont
    /// celles de la portée où l'on dessine.
    pub(super) fn revealed_image(
        &mut self,
        scope: &str,
        image: &ViewImage,
        (width, height): (f32, f32),
        clip: CardClip,
        share: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let full = size(px(width), px(height));
        let lit = lit_height(height, share);
        let rise = self
            .ui
            .rises
            .entry(scope.to_owned())
            .or_insert_with(|| Rise::new(share));
        rise.reach(share);
        let rise = *rise;
        let picture = |suffix: &str, cx: &mut Context<Self>| {
            clip.image(media::image_box(look::id(scope, suffix), image, full, cx))
        };
        let mut frame = div().absolute().inset_0().rounded(clip.radius()).bg(p.surface_2);
        if lit < height {
            frame = frame
                .child(picture("gray", cx).saturate(GRAY))
                .child(clip.fill().bg(theme::scrim_media(DIM)));
        }
        if lit > 0.0 {
            let colors = div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(height))
                .child(picture("lit", cx));
            let band = div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .overflow_hidden()
                .child(colors);
            frame = frame.child(rise.apply(scope, "rise", band, height, |band, tall| band.h(px(tall))));
        }
        if lit <= LINE || lit >= height - LINE {
            return frame;
        }
        let edge = div().absolute().left_0().right_0().h(px(LINE)).bg(p.accent);
        frame.child(rise.apply(scope, "edge", edge, height, |edge, tall| {
            edge.bottom(px(tall - LINE / 2.0))
        }))
    }
}

/// La montée d'une couleur : de quelle part de l'affiche, jusqu'à laquelle, depuis quand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rise {
    from: f32,
    to: f32,
    since: Instant,
    serial: u32,
}

impl Rise {
    /// Une affiche qui paraît : ses couleurs montent du bas.
    fn new(to: f32) -> Self {
        Self {
            from: 0.0,
            to,
            since: Instant::now(),
            serial: 0,
        }
    }

    /// Ce qui est arrivé depuis : un vrai pas se voit monter, le demi-point d'une seconde se pose.
    fn reach(&mut self, share: f32) {
        if (share - self.to).abs() > STEP {
            *self = Self {
                from: self.to,
                to: share,
                since: Instant::now(),
                serial: self.serial + 1,
            };
        } else {
            self.to = share;
        }
    }

    fn apply(
        self,
        scope: &str,
        name: &str,
        part: Div,
        height: f32,
        place: impl Fn(Div, f32) -> Div + 'static,
    ) -> AnyElement {
        if device::reduced_motion() || self.since.elapsed() >= CLIMB {
            return place(part, lit_height(height, self.to)).into_any_element();
        }
        let climb = Animation::new(CLIMB).with_easing(theme::ease_out());
        let id = look::id(scope, &format!("{name}-{}", self.serial));
        part.with_animation(id, climb, move |part, t| {
            place(part, height * (self.from + (self.to - self.from) * t))
        })
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Rise, lit_height};

    #[test]
    fn the_colors_rise_with_what_has_arrived() {
        assert_eq!(lit_height(300.0, 0.0), 0.0);
        assert_eq!(lit_height(300.0, 0.5), 150.0);
        assert_eq!(lit_height(300.0, 1.4), 300.0);
        // Une seconde de plus sur une longue arrivée ne bouge pas l'image d'un demi-point.
        assert_eq!(lit_height(300.0, 0.7200), lit_height(300.0, 0.7203));
    }

    #[test]
    fn a_real_step_climbs_and_a_second_does_not() {
        let mut rise = Rise::new(0.4);
        assert_eq!((rise.from, rise.to), (0.0, 0.4));
        rise.reach(0.402);
        assert_eq!((rise.from, rise.to, rise.serial), (0.0, 0.402, 0));
        rise.reach(0.6);
        assert_eq!((rise.from, rise.to, rise.serial), (0.402, 0.6, 1));
    }
}
