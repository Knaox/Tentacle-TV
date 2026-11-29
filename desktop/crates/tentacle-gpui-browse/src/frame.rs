//! Le CADRE d'une page qui défile : son contenu, sur la poignée de défilement de la page. La
//! barre de défilement de la référence (8 points RÉSERVÉS à droite) est posée par la coquille pour
//! toutes les pages (`shell/src/scrollbar.rs`) : le cadre ne s'en occupe plus. Le FOND aussi est à la
//! coquille (l'encre, le fond d'ambiance — `paint::ambient`) : une page ne le peint pas.
use gpui::{AnyElement, Div, ScrollHandle, SharedString, div, prelude::*};

/// Une page qui défile à la verticale. `scroll` : la poignée de la page (`page::scroll(cx)`, prise
/// une fois à la construction).
pub fn page_frame(id: &'static str, scroll: &ScrollHandle, content: AnyElement) -> Div {
    div().relative().size_full().child(
        div()
            .id(SharedString::from(id))
            .absolute()
            .inset_0()
            .overflow_y_scroll()
            // Un geste horizontal (une rangée qu'on fait défiler) ne fait pas défiler la page.
            .restrict_scroll_to_axis()
            .track_scroll(scroll)
            .child(content),
    )
}
