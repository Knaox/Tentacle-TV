//! La BARRE DE LECTURE (`.tl`) : un trait fin et blanc (`track.rs`), qui s'épaissit sous le pointeur et montre la scène
//! visée (`peek.rs`). Il est mince, mais la zone qui prend le clic, elle, est haute : on vise sans viser juste.
//!
//! La même barre dit l'attente : ce qui est prêt se remplit, une lueur respire devant — elle ne promet rien.

use gpui::{Div, ParentElement, Pixels, Styled, canvas, div, linear_color_stop, linear_gradient, px};
use tentacle_gpui_kit::theme::hex_alpha;

use super::peek::{Peek, TrickFrame, peek};
use super::tokens::TIMELINE_HEIGHT;
use super::track::{self, HEIGHT, Track};

#[derive(Default)]
pub struct Timeline {
    /// La largeur de la barre, en points.
    pub width: Pixels,
    /// Ce que le trait montre.
    pub track: Track,
    /// L'instant visé, et la scène qui s'y trouve.
    pub hover: Option<Peek>,
    pub frame: Option<TrickFrame>,
    /// La lecture attend des données : une lueur respire devant la position (présence, souffle ; 0 à 1).
    pub waits: (f32, f32),
}

/// La zone de la barre ; les gestes se posent sur ce qu'elle rend.
pub fn timeline(view: Timeline) -> Div {
    let track = view.track;
    let glow = waits(view.width, track.progress, view.waits);
    let line = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| track::paint(&track, bounds, window, cx),
    );
    div()
        .relative()
        .w_full()
        .h(TIMELINE_HEIGHT)
        .cursor_pointer()
        .children(glow)
        .child(line.absolute().size_full())
        .children(view.hover.map(|hover| peek(view.width, hover, view.frame)))
}

/// La lueur qui dit qu'on attend, devant la position : elle respire, elle n'avance pas — rien n'est promis.
fn waits(width: Pixels, progress: f32, (there, breath): (f32, f32)) -> Option<Div> {
    let progress = progress.clamp(0.0, 1.0);
    let height = px(HEIGHT.0);
    (there > 0.01).then(|| {
        div()
            .absolute()
            .top((TIMELINE_HEIGHT - height) / 2.0)
            .h(height)
            .left(width * progress)
            .w(px(72.0 + 120.0 * breath))
            .max_w(width * (1.0 - progress))
            .rounded_r(height / 2.0)
            .opacity(there * (0.4 + 0.6 * breath))
            .bg(linear_gradient(
                90.0,
                linear_color_stop(hex_alpha(0xFFFFFF, 0.9), 0.0),
                linear_color_stop(hex_alpha(0xFFFFFF, 0.0), 1.0),
            ))
    })
}

/// Ce que la barre dit d'une attente.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Painting {
    /// La part déjà remplie (0 à 1) : ce qui est VRAIMENT prêt, jamais une estimation.
    pub painted: f32,
    /// La lueur au bout de ce qui est prêt : elle respire tant qu'on attend (0 à 1).
    pub breath: f32,
}

/// La place de l'attente : la même barre, qui se remplit de gauche à droite à mesure que la lecture se prépare.
pub fn waiting(width: Pixels, painting: Painting) -> Div {
    timeline(Timeline {
        width,
        track: Track {
            progress: painting.painted,
            ..Track::default()
        },
        waits: (1.0, painting.breath),
        ..Timeline::default()
    })
    .cursor_default()
}
