//! LA SALLE (`.hall`) : un écran éclairé par le film, sa lumière sur les murs, les fauteuils devant. Noire en
//! sombre comme en clair : c'est une salle de cinéma. Ses couleurs sont celles de la peau en cours (le film
//! au programme, ou le thème), aux clartés de la maquette.
pub mod seat;
pub mod seating;

use gpui::{
    AnyElement, BoxShadow, Div, ObjectFit, ParentElement, Pixels, Rgba, Styled, div, linear_color_stop,
    linear_gradient, point, prelude::FluentBuilder, px, size,
};
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, live, oklch::oklch};

use seating::GAP;

/// La marge de la salle autour de son écran.
const PAD: f32 = 34.0;
const SCREEN_MAX: f32 = 800.0;
const SCREEN_RATIO: f32 = 2.35;
/// Une rangée du fond se glisse d'autant derrière celle de devant.
const ROW_OVERLAP: f32 = 26.0;

/// Les couleurs de la salle.
pub struct Inks {
    pub wall: Rgba,
    pub ink: Rgba,
    pub ink2: Rgba,
    pub seat_low: Rgba,
    pub seat_high: Rgba,
    pub free: Rgba,
    pub free_head: Rgba,
    pub plate: Rgba,
    pub danger: Rgba,
    /// La lumière que l'écran jette ; éteint, aucune.
    light: Rgba,
    dark_screen: Rgba,
}

impl Inks {
    pub fn now() -> Self {
        let skin = live::skin();
        let tone = |light: f32, chroma: f32| oklch(light, chroma, skin.hue, 1.0);
        let veil = |alpha: f32| oklch(0.94, 0.03f32.min(skin.chroma), skin.hue, alpha);
        Self {
            wall: tone(0.13, skin.chroma * 0.7),
            ink: tone(0.97, 0.01f32.min(skin.chroma)),
            ink2: tone(0.86, 0.02f32.min(skin.chroma)),
            seat_low: tone(0.2, skin.chroma),
            seat_high: tone(0.4, (skin.chroma * 1.5).min(0.13)),
            free: veil(0.075),
            free_head: veil(0.15),
            plate: tone(0.26, skin.chroma),
            danger: theme::hex(0xC0303A),
            light: oklch(skin.key_light, skin.key_chroma * 0.6, skin.key_hue, 0.4),
            dark_screen: tone(0.17, skin.chroma * 0.6),
        }
    }
}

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
}

fn screen(what: Screen, width: f32, inks: &Inks) -> Div {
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

/// Ce qu'une salle occupe : son écran, et sa hauteur en tout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub screen: f32,
    pub height: f32,
}

/// Le plan d'une salle de `seats` places dans une page large de `room`, qui voudrait tenir dans `tall` : l'écran
/// rapetisse un peu pour laisser voir le titre et ses gestes, jamais au point de ne plus être l'écran. PUR.
pub fn plan(seats: usize, room: f32, tall: f32) -> Plan {
    let inner = room - PAD * 2.0;
    let rows = seating::rows(seats, inner);
    let last = rows.len().saturating_sub(1);
    let below: f32 = rows
        .iter()
        .enumerate()
        .map(|(rank, row)| seat::height(row.seat) - if rank < last { ROW_OVERLAP } else { 0.0 })
        .sum::<f32>()
        + PAD
        - 6.0;
    let widest = (inner * 0.76).min(SCREEN_MAX);
    // Il cède jusqu'à un quart de sa taille ; si ça ne suffit pas, la page défile de toute façon : il la garde.
    let fitted = (tall - below) * SCREEN_RATIO;
    let screen = if fitted < widest * 0.75 {
        widest
    } else {
        fitted.min(widest)
    };
    let screen = screen.max(280.0).min(inner).round();
    Plan {
        screen,
        height: (screen / SCREEN_RATIO).round() + below,
    }
}

/// La largeur où se rangent les fauteuils, dans une page large de `room`.
pub fn seats_room(room: Pixels) -> f32 {
    f32::from(room) - PAD * 2.0
}

/// La salle : l'écran, puis les rangées, du fond vers le devant. `seat(largeur)` dessine chaque place dans
/// l'ordre.
pub fn hall(
    what: Screen,
    seats: usize,
    room: Pixels,
    plan: Plan,
    inks: &Inks,
    mut seat: impl FnMut(usize, f32) -> AnyElement,
) -> Div {
    let inner = seats_room(room);
    let mut next = 0;
    let rows = seating::rows(seats, inner);
    let last = rows.len().saturating_sub(1);
    let rows: Vec<Div> = rows
        .into_iter()
        .enumerate()
        .map(|(rank, row)| {
            let line = (0..row.seats).map(|_| {
                next += 1;
                seat(next - 1, row.seat)
            });
            div()
                .relative()
                .flex()
                .justify_center()
                .gap(px(GAP))
                .children(line.collect::<Vec<_>>())
                // Une rangée du fond passe derrière celle de devant.
                .when(rank < last, |line| line.mb(px(-ROW_OVERLAP)))
        })
        .collect();
    div()
        .relative()
        .w_full()
        .overflow_hidden()
        .rounded(px(26.0))
        .bg(inks.wall)
        .pt(px(PAD))
        .children(bench::probe("wt.hall"))
        .child(div().flex().justify_center().child(screen(what, plan.screen, inks)))
        .child(div().relative().mt(px(-6.0)).px(px(PAD)).children(rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_gives_way_a_little_and_never_disappears() {
        // Large et haut : l'écran de la maquette.
        assert_eq!(plan(5, 1140.0, 900.0).screen, 800.0);
        // 1440 × 900 : il cède de quoi voir les gestes dessous.
        let fitted = plan(5, 1132.0, 540.0);
        assert!(fitted.screen < 800.0 && fitted.height <= 541.0, "{fitted:?}");
        // Une fenêtre basse : il garde sa taille, la page défile.
        assert_eq!(plan(5, 812.0, 100.0).screen, (744.0_f32 * 0.76).round());
    }
}
