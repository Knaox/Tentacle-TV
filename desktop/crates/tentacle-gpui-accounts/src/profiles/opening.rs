//! Ce que l'écran dit PENDANT qu'un profil s'ouvre : rien si c'est instantané ; passé 150 ms,
//! un petit anneau de chargement sur le profil choisi (F-9 — « on a l'impression que c'est
//! figé ») ; passé 500 ms, « Ouverture de Léa… » (`OPENING_HINT_DELAY_MS`).
use std::time::Duration;

use gpui::{Animation, AnimationExt, Context, Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use tentacle_gpui_kit::{Icon, icon, theme};

use super::screen::WhoIsWatching;

/// L'anneau ne paraît jamais pour une ouverture instantanée.
const RING_DELAY: Duration = Duration::from_millis(150);
/// « Ouverture de Léa… » : seulement si le serveur tarde.
const HINT_DELAY: Duration = Duration::from_millis(500);
/// Un tour de l'anneau.
const TURN: Duration = Duration::from_millis(900);

impl WhoIsWatching {
    /// Arme les deux délais de l'ouverture de `id` ; ils ne font rien si elle a déjà abouti.
    pub(super) fn arm_opening_hints(&mut self, id: String, cx: &mut Context<Self>) {
        self.slow_opening = false;
        self.spinning = false;
        cx.spawn(async move |view, cx| {
            let still = |view: &WhoIsWatching| view.entering.as_deref() == Some(id.as_str());
            cx.background_executor().timer(RING_DELAY).await;
            let _ = view.update(cx, |view, cx| {
                if still(view) {
                    view.spinning = true;
                    cx.notify();
                }
            });
            cx.background_executor().timer(HINT_DELAY - RING_DELAY).await;
            let _ = view.update(cx, |view, cx| {
                if still(view) {
                    view.slow_opening = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

/// L'anneau de chargement, dans une pastille posée sur le rond du profil (la place du cadenas) :
/// un arc qui tourne — une transformation seule, rien qui se repeigne (`CLAUDE.md`, « Coût GPU »).
pub(super) fn ring_badge(id: SharedString) -> Div {
    let p = theme::palette();
    let arc = icon(Icon::CircleNotchBold, px(16.0), p.text_primary).with_animation(
        id,
        Animation::new(TURN).repeat(),
        |arc, turn| {
            arc.with_transformation(gpui::Transformation::rotate(gpui::radians(
                turn * std::f32::consts::TAU,
            )))
        },
    );
    div()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_3)
        .shadow(crate::paint::css_shadow(theme::shadows().shadow_edge))
        .child(arc.into_any_element())
}
