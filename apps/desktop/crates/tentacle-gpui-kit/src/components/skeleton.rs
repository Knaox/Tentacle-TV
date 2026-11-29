//! Le SQUELETTE de chargement : un bloc au fond `--fill-soft` qui respire (opacité seule).
use std::time::Duration;

use gpui::{Animation, AnimationExt, ElementId, IntoElement, Pixels, Styled, div};

use crate::theme;

/// Un bloc en attente, à la taille de ce qu'il remplace.
pub fn skeleton(id: impl Into<ElementId>, width: Pixels, height: Pixels, radius: Pixels) -> impl IntoElement {
    div()
        .w(width)
        .h(height)
        .rounded(radius)
        .bg(theme::palette().fill_soft)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(1400))
                .repeat()
                .with_easing(gpui::pulsating_between(0.55, 1.0)),
            |element, t| element.opacity(t),
        )
}
