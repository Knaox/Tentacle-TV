//! QUAND ON LE VOIT : ce qui se joue une fois, à l'instant où un élément entre à l'écran — un nombre qui compte, une
//! barre qui pousse —, puis à chaque fois que sa valeur change. Loin de l'écran, rien ne se joue ; revu, rien ne
//! recommence.
//!
//! ```ignore
//! seen("films", 42, barre, |before, now, window, cx| mover::leave_from(…))   // before : `None` la première fois
//! ```
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Window,
};

use crate::carry;

type Play<V> = Box<dyn FnOnce(Option<&V>, &V, &mut Window, &mut App)>;

pub fn seen<V: Clone + PartialEq + 'static>(
    id: impl Into<ElementId>,
    value: V,
    child: impl IntoElement,
    play: impl FnOnce(Option<&V>, &V, &mut Window, &mut App) + 'static,
) -> Seen<V> {
    Seen {
        id: id.into(),
        value,
        child: child.into_any_element(),
        play: Some(Box::new(play)),
    }
}

pub struct Seen<V> {
    id: ElementId,
    value: V,
    child: AnyElement,
    play: Option<Play<V>>,
}

impl<V: Clone + PartialEq + 'static> IntoElement for Seen<V> {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl<V: Clone + PartialEq + 'static> Element for Seen<V> {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
        let Some(id) = id else { return };
        let window_bounds = Bounds::new(gpui::Point::default(), window.viewport_size());
        let there = bounds.intersects(&window_bounds);
        let known = window.with_element_state(id, |known: Option<Option<V>>, _| {
            let known = known.flatten();
            let kept = if there { Some(self.value.clone()) } else { known.clone() };
            (known, kept)
        });
        if !there {
            if known.is_none() {
                // Sa page se reconstruira quand il entrera à l'écran.
                carry::bound(bounds, window_bounds, window);
            }
            return;
        }
        if known.as_ref() != Some(&self.value)
            && let Some(play) = self.play.take()
        {
            play(known.as_ref(), &self.value, window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
