//! Les COMMANDES du carrousel d'une vue : les flèches (montées au survol seulement) et les points.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon};

use super::carousel::HEIGHT;
use crate::look;
use crate::pane::Pane;

impl Pane {
    /// Une flèche : la diapositive voisine (elle boucle) — `h-11 w-11`, voile `.45`.
    pub(super) fn slide_arrow(
        &self,
        key: &str,
        side: &'static str,
        glyph: Icon,
        to: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let owner = key.to_owned();
        div()
            .id(look::id(key, side))
            .absolute()
            .top(px(HEIGHT / 2.0 - 22.0))
            .size(px(44.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(theme::scrim_media(0.45))
            .cursor_pointer()
            .hover(|style| style.bg(theme::scrim_media(0.7)))
            .child(icon(glyph, px(20.0), theme::palette().on_media_primary))
            .on_click(cx.listener(move |pane, _, _, cx| {
                cx.stop_propagation();
                pane.ui.slide.insert(owner.clone(), to);
                cx.notify();
            }))
    }

    /// Les points, en bas à droite (`bottom-6 right-7`) : des traits fins, des cibles de 24.
    pub(super) fn slide_dots(&self, key: &str, index: usize, count: usize, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut dots = div().absolute().bottom(px(24.0)).right(px(28.0)).flex();
        for dot in 0..count {
            let owner = key.to_owned();
            let on = dot == index;
            dots = dots.child(
                div()
                    .id(look::id(key, &format!("dot-{dot}")))
                    .h(px(24.0))
                    .px(px(3.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .child(
                        div()
                            .h(px(6.0))
                            .w(px(if on { 24.0 } else { 6.0 }))
                            .rounded(theme::RADIUS_PILL)
                            .bg(if on { p.on_media_primary } else { p.on_media_muted }),
                    )
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        cx.stop_propagation();
                        pane.ui.slide.insert(owner.clone(), dot);
                        cx.notify();
                    })),
            );
        }
        dots
    }
}
