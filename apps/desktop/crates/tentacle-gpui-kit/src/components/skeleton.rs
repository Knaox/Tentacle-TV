//! Le SQUELETTE de chargement : un bloc au fond `--fill-soft` qui respire (opacité seule). Il ne paraît qu'après
//! un instant : une page qui se remplit vite passe de rien à son contenu, sans bloc qui clignote entre les deux.
use std::time::Duration;

use gpui::{Animation, AnimationExt, ElementId, IntoElement, Pixels, Styled, div};

use crate::theme;

/// Ce qu'une réponse rapide met à venir : en deçà, rien ne paraît.
const DELAY: Duration = Duration::from_millis(120);
const APPEAR: Duration = Duration::from_millis(180);
const DIM: f32 = 0.55;
/// Où la respiration commence : au milieu de sa course.
const REST: f32 = (DIM + 1.0) / 2.0;

/// Un bloc en attente, à la taille de ce qu'il remplace.
pub fn skeleton(id: impl Into<ElementId>, width: Pixels, height: Pixels, radius: Pixels) -> impl IntoElement {
    let steps = vec![
        Animation::new(DELAY),
        Animation::new(APPEAR).with_easing(theme::ease_out_css()),
        Animation::new(Duration::from_millis(1400))
            .repeat()
            .with_easing(gpui::pulsating_between(DIM, 1.0)),
    ];
    div()
        .w(width)
        .h(height)
        .rounded(radius)
        .bg(theme::palette().fill_soft)
        .with_animations(id, steps, |element, step, t| {
            element.opacity(match step {
                0 => 0.0,
                1 => REST * t,
                _ => t,
            })
        })
}
