//! La TRANSITION d'un état, tenue PAR ÉLÉMENT — le `transition:` du CSS sur un survol, un appui,
//! une sélection : un niveau 0 → 1 qui va vers sa cible en une durée, sur une courbe, et qui
//! REPART D'OÙ IL EN EST si la cible change en route (jamais un saut). L'état vit avec l'élément
//! (`window.use_keyed_state`) tant qu'il est dessiné d'une image à l'autre ; une image n'est
//! redemandée que pendant le mouvement ; mouvement réduit (`App::reduce_motion`) : la cible tout
//! de suite.
//!
//! ```ignore
//! // Le fond d'un bouton au survol (`duration-hover` 160 ms, la courbe de Tailwind).
//! let hover = motion::transition(("pip-btn", id), hovered, theme::DURATION_HOVER, theme::ease_css(), window, cx);
//! div().bg(mix(rest, hover_bg, hover))
//! // Entrée et sortie de durées différentes (un voile : 200 ms à l'entrée, 130 à la sortie).
//! let shown = motion::transition_in_out("veil", on, (ms(200), ms(130)), theme::ease_out(), window, cx);
//! ```
use std::time::Duration;

use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, ElementId, Entity, Window};

use super::Tween;

/// Le niveau d'une transition (0 → 1) à cette image : `on` est la cible.
pub fn transition(
    id: impl Into<ElementId>,
    on: bool,
    duration: Duration,
    ease: impl Fn(f32) -> f32 + Clone,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    transition_in_out(id, on, (duration, duration), ease, window, cx)
}

/// Comme `transition`, avec une durée vers 1 (`durations.0`) et une autre vers 0 (`durations.1`).
pub fn transition_in_out(
    id: impl Into<ElementId>,
    on: bool,
    durations: (Duration, Duration),
    ease: impl Fn(f32) -> f32 + Clone,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let target = if on { 1.0 } else { 0.0 };
    if cx.reduce_motion() {
        return target;
    }
    let state = window.use_keyed_state(id, cx, |_, _| Tween::at(target));
    let duration = if on { durations.0 } else { durations.1 };
    let (value, running) = state.update(cx, |tween, _| {
        tween.go(target, duration, ease.clone());
        (tween.value(ease.clone()), tween.is_running())
    });
    if running {
        window.request_animation_frame();
    }
    value
}

/// L'écouteur de survol à poser sur l'élément (`.on_hover(…)`) que `hover` suit.
pub type HoverTrack = Box<dyn Fn(&bool, &mut Window, &mut App)>;

/// Le SURVOL d'un élément, en transition : son niveau (0 → 1) et l'écouteur à poser sur lui
/// (`div().id(…).on_hover(track)`). L'état du survol vit avec l'élément ; le changer redessine la
/// vue qui le porte, puis la transition demande ses images tant qu'elle bouge.
pub fn hover(
    id: impl Into<ElementId>,
    durations: (Duration, Duration),
    ease: impl Fn(f32) -> f32 + Clone,
    window: &mut Window,
    cx: &mut App,
) -> (f32, HoverTrack) {
    hover_held(id, false, durations, ease, window, cx)
}

/// Le survol d'un élément dont un ENFANT couvre la souris (`occlude`, `block_mouse_except_scroll`) : pour GPUI la souris
/// posée sur l'enfant n'est plus sur le parent. Un enfant que ce survol fait paraître — une flèche de bord — s'en
/// allait donc sous la souris, rendait le survol, revenait, sans fin : on ne pouvait pas le cliquer (25/12, le rayon
/// des épisodes). `held` : la souris est sur lui, d'après sa PLACE ; le survol tient.
pub fn hover_held(
    id: impl Into<ElementId>,
    held: bool,
    durations: (Duration, Duration),
    ease: impl Fn(f32) -> f32 + Clone,
    window: &mut Window,
    cx: &mut App,
) -> (f32, HoverTrack) {
    let id: ElementId = id.into();
    let hovered = window.use_keyed_state(
        ElementId::NamedChild(Arc::new(id.clone()), "hover".into()),
        cx,
        |_, _| false,
    );
    let on = held || *hovered.read(cx);
    let level = transition_in_out(id, on, durations, ease, window, cx);
    let track: HoverTrack = Box::new(move |now: &bool, _: &mut Window, cx: &mut App| {
        let now = *now;
        hovered.update(cx, |state, cx| {
            if *state != now {
                *state = now;
                cx.notify();
            }
        });
    });
    (level, track)
}

/// Les écouteurs de l'appui à poser sur l'élément que `press` suit (`on_mouse_down`, puis
/// `on_mouse_up` ET `on_mouse_up_out` : un appui relâché hors du bouton se relâche aussi).
pub struct PressTrack {
    pub down: PressDown,
    pub up: PressUp,
}

/// L'écouteur de l'enfoncement d'un bouton.
pub type PressDown = Box<dyn Fn(&gpui::MouseDownEvent, &mut Window, &mut App)>;
/// L'écouteur du relâchement (partagé : sur le bouton ET hors de lui).
pub type PressUp = Rc<dyn Fn(&gpui::MouseUpEvent, &mut Window, &mut App)>;

/// L'APPUI d'un élément, en transition (`transform: scale(var(--press-scale))` sur
/// `--duration-press`, `--ease-out`) : son niveau (0 → 1) et ses écouteurs. GPUI n'a pas
/// d'échelle d'élément : l'appelant resserre la boîte autour de son centre d'après le niveau.
pub fn press(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> (f32, PressTrack) {
    let id: ElementId = id.into();
    let pressed = window.use_keyed_state(
        ElementId::NamedChild(Arc::new(id.clone()), "press".into()),
        cx,
        |_, _| false,
    );
    let on = *pressed.read(cx);
    let duration = crate::theme::DURATION_PRESS;
    let level = transition_in_out(id, on, (duration, duration), crate::theme::ease_out(), window, cx);
    let set = |state: Entity<bool>, value: bool| {
        move |cx: &mut App| {
            state.update(cx, |pressed, cx| {
                if *pressed != value {
                    *pressed = value;
                    cx.notify();
                }
            })
        }
    };
    let (press_down, press_up) = (set(pressed.clone(), true), set(pressed, false));
    let track = PressTrack {
        down: Box::new(move |_, _, cx| press_down(cx)),
        up: Rc::new(move |_, _, cx| press_up(cx)),
    };
    (level, track)
}

/// Pose l'appui sur un bouton ROND de `side` points (taille fixée ici) : la boîte se resserre
/// autour de son centre d'après le niveau (`--press-scale`).
pub fn press_round(
    element: gpui::Stateful<gpui::Div>,
    side: f32,
    level: f32,
    track: PressTrack,
) -> gpui::Stateful<gpui::Div> {
    use gpui::{InteractiveElement, MouseButton, Styled, px};
    let shrink = side * (1.0 - crate::theme::PRESS_SCALE) * level;
    let PressTrack { down, up } = track;
    let up_out = up.clone();
    element
        .size(px(side - shrink))
        .m(px(shrink / 2.0))
        .on_mouse_down(MouseButton::Left, move |event, window, cx| down(event, window, cx))
        .on_mouse_up(MouseButton::Left, move |event, window, cx| up(event, window, cx))
        .on_mouse_up_out(MouseButton::Left, move |event, window, cx| up_out(event, window, cx))
}

/// Le mélange de deux nombres à un niveau (pour une couleur : `gpui::Hsla::blend`, ou chaque
/// composante d'un `Rgba`).
pub fn mix(from: f32, to: f32, level: f32) -> f32 {
    from + (to - from) * level.clamp(0.0, 1.0)
}

/// Le mélange de deux couleurs à un niveau, composante par composante (alpha compris).
pub fn mix_rgba(from: gpui::Rgba, to: gpui::Rgba, level: f32) -> gpui::Rgba {
    gpui::Rgba {
        r: mix(from.r, to.r, level),
        g: mix(from.g, to.g, level),
        b: mix(from.b, to.b, level),
        a: mix(from.a, to.a, level),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_goes_from_one_end_to_the_other() {
        assert_eq!(mix(0.2, 0.8, 0.0), 0.2);
        assert_eq!(mix(0.2, 0.8, 1.0), 0.8);
        assert!((mix(0.2, 0.8, 0.5) - 0.5).abs() < 1e-6);
        let white = gpui::Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.0,
        };
        let black = gpui::Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let half = mix_rgba(white, black, 0.5);
        assert!((half.r - 0.5).abs() < 1e-6 && (half.a - 0.5).abs() < 1e-6);
    }
}
