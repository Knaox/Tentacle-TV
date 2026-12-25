//! LE CHAMP QUI DÉFILE EN SILENCE. L'`Input` de `gpui-base` prévient chaque fois qu'il se peint ailleurs ; dans une page
//! qui défile, il la réveillait à chaque image, elle se refaisait en entier et le repeignait plus loin (« Pour vous » :
//! 8 ms de processeur par image). Quand il n'a que BOUGÉ — même taille, pas la main —, ce qu'il dirait n'apprend rien à
//! personne : il se tait. Il garde sa place à jour, sa taille et sa saisie se disent comme avant.
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Entity, Focusable, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Size, Window,
};
use gpui_base::input::{Input, InputState};

/// L'`Input` nu de cet état.
pub(super) fn still_input(state: &Entity<InputState>) -> StillInput {
    StillInput {
        state: state.clone(),
        input: Input::new(state).into_any_element(),
    }
}

pub(super) struct StillInput {
    state: Entity<InputState>,
    input: AnyElement,
}

/// N'a-t-il que bougé depuis sa dernière peinture ? PUR.
fn only_moved(before: Option<Size<Pixels>>, now: Size<Pixels>, focused: bool) -> bool {
    !focused && before == Some(now)
}

impl IntoElement for StillInput {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for StillInput {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::NamedInteger(
            "still-input".into(),
            self.state.entity_id().as_u64(),
        ))
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.input.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.input.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let before =
            id.and_then(|id| window.with_element_state(id, |before: Option<Size<Pixels>>, _| (before, bounds.size)));
        let input = &mut self.input;
        if only_moved(before, bounds.size, focused) {
            cx.without_waking(self.state.entity_id(), |cx| input.paint(window, cx));
        } else {
            input.paint(window, cx);
        }
    }
}

#[cfg(test)]
#[path = "still_input_tests.rs"]
mod tests;
