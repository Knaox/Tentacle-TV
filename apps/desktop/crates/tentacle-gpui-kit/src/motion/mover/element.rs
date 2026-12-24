//! L'élément : il laisse son enfant se poser, et le montre où sa clé l'envoie.
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Window,
};

/// `child`, qui se montre où sa clé l'envoie.
pub fn mover(key: u64, child: impl IntoElement) -> Mover {
    Mover {
        key,
        child: child.into_any_element(),
    }
}

pub struct Mover {
    key: u64,
    child: AnyElement,
}

impl IntoElement for Mover {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Mover {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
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
        (self.child.request_layout(window, cx), ())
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
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let child = &mut self.child;
        window.with_scene_move(self.key, bounds, |window| child.paint(window, cx));
    }
}
