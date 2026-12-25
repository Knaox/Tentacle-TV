//! LE TITRE QUI JOUE, dans une liste : quatre petites barres qui battent. En pause, elles se figent ; mouvement réduit,
//! elles ne battent pas.
//!
//! Rien ne se reconstruit : leurs bords avancent (`mover`, `Pose::edges`), quinze fois par seconde comme la mer de
//! l'écoute, et seulement tant qu'une liste les montre pendant que la musique joue.
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use gpui::{App, Div, Global, Pixels, Rgba, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::device;
use tentacle_gpui_kit::motion::mover::{self, Pose, mover};

use crate::player::runtime;

const FRAME: Duration = Duration::from_millis(66);
const BARS: usize = 4;
/// Pour chaque barre : ses deux battements (par seconde), et sa hauteur au repos.
const BEATS: [(f32, f32, f32); BARS] = [(1.7, 0.6, 0.5), (2.3, 0.9, 0.85), (1.3, 1.9, 0.6), (2.0, 0.7, 0.4)];

/// La part de sa hauteur qu'une barre montre à `t` secondes. PUR.
fn height(bar: usize, t: f32) -> f32 {
    let (fast, slow, _) = BEATS[bar];
    let turn = |beats: f32, lead: f32| (std::f32::consts::TAU * (t * beats + lead)).sin();
    let lead = bar as f32 * 0.23;
    (0.58 + 0.26 * turn(fast, lead) + 0.16 * turn(slow, lead * 2.0)).clamp(0.18, 1.0)
}

fn key(bar: usize) -> u64 {
    mover::key(("octave-playing-bar", bar))
}

/// Ce qui bat, et tant que qui le regarde.
#[derive(Default)]
struct Beat {
    /// Chaque liste qui les montre en tient une part ; plus personne : le battement s'arrête.
    watched: Weak<()>,
    beating: bool,
    since: Option<Instant>,
}

impl Global for Beat {}

/// Les barres, dans un carré de `side` points. `id` : unique dans la fenêtre.
pub fn playing_bars(id: impl Into<SharedString>, side: Pixels, ink: Rgba, window: &mut Window, cx: &mut App) -> Div {
    let id: SharedString = id.into();
    let _held = window.use_keyed_state(id, cx, |_, cx| {
        let beat = cx.default_global::<Beat>();
        beat.watched.upgrade().unwrap_or_else(|| {
            let watched = Rc::new(());
            beat.watched = Rc::downgrade(&watched);
            watched
        })
    });
    keep_beating(window, cx);
    let wide = f32::from(side);
    let bar = wide * 0.15;
    div()
        .flex_none()
        .size(side)
        .flex()
        .items_center()
        .justify_between()
        .px(px(wide * 0.06))
        .children((0..BARS).map(|rank| {
            let bar = div().w(px(bar)).h(px(wide * 0.86)).rounded(px(bar / 2.0)).bg(ink);
            mover(key(rank), bar)
        }))
}

/// Un battement à la fois pour toute l'app ; il s'arrête de lui-même.
fn keep_beating(window: &mut Window, cx: &mut App) {
    let goes = plays(cx);
    let beat = cx.default_global::<Beat>();
    if beat.beating {
        return;
    }
    beat.beating = goes;
    let since = *beat.since.get_or_insert_with(Instant::now);
    if !goes {
        // Figées où elles en sont ; jamais encore bougées, à leur hauteur de repos.
        for (bar, (_, _, rest)) in BEATS.iter().enumerate() {
            if window.scene_move(key(bar)).is_none() {
                show(bar, *rest, window, cx);
            }
        }
        return;
    }
    window
        .spawn(cx, async move |cx| {
            loop {
                let going = cx.update(|window, cx| {
                    let goes = plays(cx) && cx.default_global::<Beat>().watched.strong_count() > 0;
                    cx.default_global::<Beat>().beating = goes;
                    if goes {
                        let t = since.elapsed().as_secs_f32();
                        (0..BARS).for_each(|bar| show(bar, height(bar, t), window, cx));
                    }
                    goes
                });
                if !going.unwrap_or(false) {
                    break;
                }
                cx.background_executor().timer(FRAME).await;
            }
        })
        .detach();
}

fn plays(cx: &App) -> bool {
    !device::reduced_motion() && runtime::existing(cx).is_some_and(|player| player.read(cx).running())
}

/// La barre se montre à cette part de sa hauteur, autour de son milieu.
fn show(bar: usize, part: f32, window: &mut Window, cx: &mut App) {
    let away = (1.0 - part) / 2.0;
    let at = Pose {
        edges: [away, 0.0, away, 0.0],
        ..Pose::REST
    };
    mover::place(key(bar), at, window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bars_beat_apart_and_never_vanish() {
        for bar in 0..BARS {
            let seen: Vec<f32> = (0..300).map(|step| height(bar, step as f32 * 0.066)).collect();
            assert!(seen.iter().all(|part| (0.18..=1.0).contains(part)), "{bar}");
            let (low, high) = seen.iter().fold((1.0_f32, 0.0_f32), |(low, high), part| {
                (low.min(*part), high.max(*part))
            });
            assert!(high - low > 0.4, "la barre {bar} bat : {low} à {high}");
        }
        let apart = (0..300).filter(|step| {
            let t = *step as f32 * 0.066;
            (height(0, t) - height(1, t)).abs() > 0.1
        });
        assert!(apart.count() > 150, "elles ne montent pas ensemble");
    }
}
