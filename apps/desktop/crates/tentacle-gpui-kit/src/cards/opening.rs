//! LA CARTE QUI S'OUVRE vers la page d'un titre (12/12, Damien : « avec une belle transition ») : la
//! carte cliquée GRANDIT de sa place jusqu'à la fenêtre (360 ms, `ease-out`), son affiche s'effaçant
//! dans le fond de la page, ses coins qui se redressent ; elle tient l'écran tant que la page d'arrivée
//! se prépare (la transition de la coquille), puis s'efface sur elle (240 ms). Pour une page qui n'a
//! pas de place où poser l'affiche (celle d'une extension) ; la fiche, elle, a son vol (`origin.rs`).
//!
//! Un calque de racine, au-dessus des modales (celle qui s'ouvre sur une carte se masque au même
//! instant) : seulement une place, une image et une adresse déjà ouverte — rien d'une extension.
use std::time::{Duration, Instant};

use crate::images::ImageBox;
use crate::{layers, page, theme};
use gpui::{AnyElement, App, Bounds, Global, Pixels, SharedString, Window, div, prelude::*, px};

/// La carte grandit jusqu'à la fenêtre.
const GROW: Duration = Duration::from_millis(360);
/// Puis s'efface sur la page arrivée.
const FADE: Duration = Duration::from_millis(240);
/// Rien ne la tient au-delà (une page qui ne se dit jamais prête) : la garde de la coquille, et la croissance.
const HOLD_MAX: Duration = Duration::from_millis(1_900);
/// Le voile autour de la carte (`bg-black/60`, celui d'une modale), qui s'efface avec elle.
const VEIL: f32 = 0.6;
/// Ce qui reste de l'affiche, la carte grandie : un fond, pas un aplat noir, jusqu'à la page.
const POSTER_REST: f32 = 0.35;

struct Opening {
    from: Bounds<Pixels>,
    /// Le rayon des coins de la carte au départ.
    radius: f32,
    poster: Option<String>,
    /// Partie d'une modale (déjà voilée) : le voile est là d'emblée ; sinon il monte avec la carte.
    veiled: bool,
    at: Instant,
    /// Quand la page arrivée a commencé à paraître sous la carte.
    reveal: Option<Instant>,
}

#[derive(Default)]
struct Current(Option<Opening>);

impl Global for Current {}

/// Le calque, posé une fois par le kit (`init`).
pub(crate) fn install(cx: &mut App) {
    layers::register(cx, layers::MODAL + 10, layer);
}

/// La carte part de `from` (sa place dans la fenêtre, coins de `radius`) ; `veiled` : elle part d'une
/// modale (son voile est déjà là). À appeler juste avant la navigation.
pub fn start(
    (from, radius): (Bounds<Pixels>, f32),
    poster: Option<String>,
    veiled: bool,
    window: &mut Window,
    cx: &mut App,
) {
    cx.set_global(Current(Some(Opening {
        from,
        radius,
        poster,
        veiled,
        at: Instant::now(),
        reveal: None,
    })));
    window.refresh();
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Le calque : rien hors d'une ouverture.
fn layer(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let opening = cx.try_global::<Current>()?.0.as_ref()?;
    let (from, start_radius, poster, veiled) = (opening.from, opening.radius, opening.poster.clone(), opening.veiled);
    let grown = opening.at.elapsed();
    // La page arrivée paraît sous la carte une fois la carte grandie ET la page prête (ou la garde passée).
    let reveal = opening.reveal.or_else(|| {
        let ready = grown >= GROW && !page::transition_in_progress(cx);
        (ready || grown >= HOLD_MAX).then(Instant::now)
    });
    let faded = reveal.map_or(0.0, |at| (at.elapsed().as_secs_f32() / FADE.as_secs_f32()).min(1.0));
    if faded >= 1.0 {
        cx.set_global(Current(None));
        return None;
    }
    if let Some(opening) = cx.global_mut::<Current>().0.as_mut() {
        opening.reveal = reveal;
    }
    window.request_animation_frame();
    let t = (theme::ease_out())((grown.as_secs_f32() / GROW.as_secs_f32()).min(1.0));
    let view = window.viewport_size();
    let (vw, vh) = (f32::from(view.width), f32::from(view.height));
    let (x, y) = (
        lerp(f32::from(from.origin.x), 0.0, t),
        lerp(f32::from(from.origin.y), 0.0, t),
    );
    let (w, h) = (
        lerp(f32::from(from.size.width), vw, t),
        lerp(f32::from(from.size.height), vh, t),
    );
    let radius = px(start_radius * (1.0 - t));
    let p = theme::palette();
    let card = div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .rounded(radius)
        .overflow_hidden()
        .bg(p.surface_0)
        .children(poster.map(|url| {
            // L'affiche REMPLIT la carte qui grandit, décodée à la taille de la carte (celle que la carte
            // a déjà : aucun décodage par image), et se fond dans le fond de la page.
            div().absolute().inset_0().child(
                ImageBox::new(SharedString::from("card-opening"), Some(url))
                    .display_size(from.size)
                    .group_opacity(lerp(1.0, POSTER_REST, t))
                    .rounded(radius)
                    .eager(),
            )
        }));
    let veil = if veiled { VEIL } else { VEIL * t };
    Some(
        div()
            .id("card-opening")
            .absolute()
            .inset_0()
            .occlude()
            .opacity(1.0 - faded)
            .bg(theme::hex_alpha(0x000000, veil))
            .child(card)
            .into_any_element(),
    )
}
