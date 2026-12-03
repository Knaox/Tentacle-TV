//! L'ANNEAU D'ATTENTE (`animate-spin`) : un tour par seconde, linéaire — ce qui dit « ça travaille »
//! quand on ne sait pas mesurer (une recherche, une installation). Une jauge dit le reste.
use std::time::Duration;

use gpui::{Animation, AnimationExt, ElementId, IntoElement, Pixels, Rgba, Styled, Transformation, percentage};

use crate::icons::{Icon, icon};

/// L'anneau, à la taille et à l'encre de ce qu'il accompagne.
pub fn spinner(id: impl Into<ElementId>, size: Pixels, color: Rgba) -> impl IntoElement {
    icon(Icon::SpinnerRing, size, color).opacity(0.8).with_animation(
        id,
        Animation::new(Duration::from_secs(1)).repeat(),
        |ring, turn| ring.with_transformation(Transformation::rotate(percentage(turn))),
    )
}
