//! L'ANNEAU D'ATTENTE pendant la lecture (`PlaybackSpinner.tsx`) : 48 px au centre, un anneau
//! blanc à 30 % dont le quart du haut est plein, qui tourne en une seconde (`animate-spin`) —
//! un saut qui charge, un réseau qui cale. Rien d'autre ne bouge.

use std::time::Duration;

use gpui::{Animation, AnimationExt, Div, ParentElement, Styled, Transformation, div, percentage, px};
use tentacle_gpui_kit::{Icon, icon};

use super::tokens::fg;

/// `animate-spin` : `spin 1s linear infinite`.
const TURN: Duration = Duration::from_secs(1);

pub fn spinner() -> Div {
    div().absolute().inset_0().flex().items_center().justify_center().child(
        icon(Icon::SpinnerRingGlyph, px(48.0), fg()).with_animation(
            "player-spinner",
            Animation::new(TURN).repeat(),
            |ring, turn| ring.with_transformation(Transformation::rotate(percentage(turn))),
        ),
    )
}
