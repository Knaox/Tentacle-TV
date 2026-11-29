//! Les BOUTONS de la fenêtre PiP, leurs gestes branchés : survol (160 ms), pression (97 %,
//! `--duration-press`, 120 ms), clic — le geste part au lecteur par son canal. Survol et pression
//! sont les transitions du kit (`motion::hover`, `motion::press`), tenues par bouton.

use std::sync::Arc;

use gpui::{
    ClickEvent, Context, ElementId, InteractiveElement, IntoElement, MouseButton, SharedString,
    StatefulInteractiveElement, Window,
};
use tentacle_gpui_kit::{components, motion};

use super::PipAction;
use super::overlay::{self, ButtonLook, Variant};
use super::view::{HOVER, PipView, tailwind};

impl PipView {
    /// Un bouton rond, ses gestes branchés : survol, pression, clic.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn button(
        &self,
        id: &'static str,
        variant: Variant,
        tip: SharedString,
        glyph: impl IntoElement,
        action: PipAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let key = |scope: &'static str| ElementId::NamedChild(Arc::new(id.into()), scope.into());
        let (hover, hover_track) = motion::hover(key("pip-hover"), (HOVER, HOVER), tailwind(), window, cx);
        let (press, press_track) = motion::press(key("pip-press"), window, cx);
        let look = ButtonLook {
            hover,
            press,
            plain: self.plain,
        };
        let motion::PressTrack { down, up } = press_track;
        let up_out = up.clone();
        overlay::button(id, variant, look, glyph)
            .tooltip(components::tip(tip))
            .on_hover(hover_track)
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                // L'appui reste au bouton : la surface dessous ne fait pas glisser la fenêtre.
                cx.stop_propagation();
                down(event, window, cx);
            })
            .on_mouse_up(MouseButton::Left, move |event, window, cx| up(event, window, cx))
            .on_mouse_up_out(MouseButton::Left, move |event, window, cx| up_out(event, window, cx))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.send(action);
                cx.notify();
            }))
    }
}
