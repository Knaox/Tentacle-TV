//! L'ÉCRAN de la salle : un décor, une affiche, une idée de titre, ou sa seule lueur.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, BoxShadow, Div, ObjectFit, ParentElement, Rgba, Styled, div,
    linear_color_stop, linear_gradient, point, px, size,
};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme;

use super::{Inks, SCREEN_RATIO};

/// Une idée prend la place d'une autre en ce temps.
const TURN: Duration = Duration::from_millis(700);

/// Ce que l'écran montre.
pub enum Screen {
    /// Un décor : il le remplit.
    Backdrop(String),
    /// Seulement une affiche : entière au milieu, son flou sur le reste.
    Poster(String),
    /// Éteint, avec ce qu'il y a à dire.
    Off(String),
    /// La salle attend du monde : l'écran luit aux couleurs du thème, sans rien montrer.
    Waiting,
    /// Une idée de titre, qui prend la place d'une autre en fondu ; ce qu'on en dit s'écrit au bas de l'image.
    Idea(Idea),
}

/// Une idée à l'écran.
pub struct Idea {
    pub image: String,
    /// L'image qu'elle remplace.
    pub before: Option<String>,
    /// Le rang du changement : le fondu rejoue.
    pub serial: usize,
    pub said: AnyElement,
}

pub(super) fn screen(what: Screen, width: f32, inks: &Inks) -> Div {
    let height = (width / SCREEN_RATIO).round();
    let full = size(px(width), px(height));
    let boxed = div()
        .relative()
        .w(px(width))
        .h(px(height))
        .flex_none()
        .rounded(px(6.0))
        .overflow_hidden();
    let lit = |boxed: Div| {
        boxed.shadow(vec![BoxShadow {
            color: inks.light.into(),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(130.0),
            spread_radius: px(24.0),
            inset: false,
        }])
    };
    match what {
        Screen::Backdrop(url) => lit(boxed.bg(inks.dark_screen)).child(
            ImageBox::new("wt-screen", Some(url))
                .display_size(full)
                .rounded(px(6.0))
                .placeholder(Placeholder::None),
        ),
        Screen::Poster(url) => lit(boxed.bg(inks.dark_screen))
            .child(
                div().absolute().inset_0().opacity(0.5).child(
                    ImageBox::new("wt-screen-blur", Some(url.clone()))
                        .display_size(full)
                        .rounded(px(6.0))
                        .blur(px(34.0))
                        // Un flou pâlit sur ses bords : ils restent hors de l'écran.
                        .zoom(1.7)
                        .placeholder(Placeholder::None),
                ),
            )
            .child(
                div().absolute().inset_0().child(
                    ImageBox::new("wt-screen", Some(url))
                        .display_size(full)
                        .object_fit(ObjectFit::Contain)
                        .placeholder(Placeholder::None),
                ),
            ),
        Screen::Idea(idea) => {
            let picture = |id: &'static str, url: String| {
                ImageBox::new(id, Some(url))
                    .display_size(full)
                    .rounded(px(6.0))
                    .placeholder(Placeholder::None)
            };
            let shade = |alpha: f32, at: f32| linear_color_stop(theme::hex_alpha(0x000000, alpha), at);
            lit(boxed.bg(inks.dark_screen))
                .children(
                    idea.before
                        .map(|url| div().absolute().inset_0().child(picture("wt-screen-before", url))),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .child(picture("wt-screen", idea.image))
                        .with_animation(
                            ("wt-screen-turn", idea.serial),
                            Animation::new(TURN).with_easing(theme::ease_out()),
                            |image, t| image.opacity(t),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px((height * 0.6).round()))
                        .rounded_b(px(6.0))
                        .bg(linear_gradient(0.0, shade(0.78, 0.0), shade(0.0, 1.0))),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(26.0))
                        .right(px(26.0))
                        // Les têtes des fauteuils mordent un peu sur l'écran.
                        .bottom(px(26.0))
                        .child(idea.said),
                )
        }
        Screen::Waiting => {
            let (from, to) = theme::action().straight();
            let glow = |color: Rgba, alpha: f32| linear_color_stop(Rgba { a: alpha, ..color }, 0.0);
            let far = |color: Rgba, alpha: f32| linear_color_stop(Rgba { a: alpha, ..color }, 1.0);
            let boxed = boxed.bg(inks.dark_screen).shadow(vec![BoxShadow {
                color: Rgba { a: 0.3, ..from }.into(),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(130.0),
                spread_radius: px(10.0),
                inset: false,
            }]);
            boxed.child(
                div()
                    .size_full()
                    .rounded(px(6.0))
                    .bg(linear_gradient(112.0, glow(from, 0.5), far(to, 0.32))),
            )
        }
        Screen::Off(said) => boxed
            .bg(inks.dark_screen)
            .flex()
            .items_center()
            .justify_center()
            .px(px(40.0))
            .child(
                div()
                    .max_w(px(420.0))
                    .text_center()
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .text_color(inks.ink2)
                    .child(said),
            ),
    }
}
