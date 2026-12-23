//! « La page arrive » (`RouteProgress.tsx`, `routeProgress.css` de la référence) : une barre fine en
//! haut de la page, quand une navigation ATTEND plus qu'un instant (serveur lent, première visite).
//! Le pendant de la tenue de la page quittée : rien ne clignote, et le clic se sait entendu.
//!
//! Elle ne paraît que si la page quittée attend encore après 300 ms ; elle se pose en haut de la page (2 points, le dégradé de jauge), apparaît en `--duration-hover` / `--ease-out`, court
//! sans fin connue (90 % de la largeur en 4 s, `cubic-bezier(0.1, 0.7, 0.2, 1)`) et disparaît d'un
//! coup quand la page se montre. Rien n'est dessiné tant qu'elle n'a pas paru.
use std::time::{Duration, Instant};

use gpui::{Div, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme;

/// `ROUTE_PROGRESS_AFTER_MS` : en deçà, une navigation est immédiate et n'a rien à dire.
pub const AFTER: Duration = Duration::from_millis(300);
/// La course de la barre (`route-progress-run`).
const RUN: Duration = Duration::from_secs(4);
/// La part de la largeur atteinte au bout de la course (`scaleX(0.9)`).
const RUN_TO: f32 = 0.9;

/// La barre, si une navigation attend depuis `held_since` depuis plus de 300 ms. La racine
/// redessine déjà chaque image pendant la tenue : la course n'en demande pas d'autre.
pub fn bar(held_since: Option<Instant>, window: &Window) -> Option<Div> {
    let shown_for = held_since?.elapsed().checked_sub(AFTER)?;
    // Mouvement réduit (`motion-reduce.css`) : la barre est posée d'emblée, sans course.
    let still = tentacle_gpui_kit::device::reduced_motion();
    let fade = if still {
        1.0
    } else {
        (shown_for.as_secs_f32() / theme::DURATION_HOVER.as_secs_f32()).min(1.0)
    };
    let run = if still {
        1.0
    } else {
        (shown_for.as_secs_f32() / RUN.as_secs_f32()).min(1.0)
    };
    let width = window.viewport_size().width * (theme::cubic_bezier(0.1, 0.7, 0.2, 1.0)(run) * RUN_TO);
    Some(
        div()
            .absolute()
            .top(tentacle_gpui_kit::page::place().top)
            .left_0()
            .right_0()
            .h(px(2.0))
            .overflow_hidden()
            .opacity((theme::ease_out())(fade))
            .child(div().h_full().w(width).bg(theme::gauge_gradient())),
    )
}
