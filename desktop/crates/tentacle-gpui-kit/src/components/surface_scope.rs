//! LA PORTÉE D'UNE SURFACE : tout ce qui est sous elle est « dans une feuille, un menu, un
//! dialogue » (`[data-lg-scale="surface"], .lg-surface, .lg-menu, .lg-sheet, [role="dialog"]`
//! de `lgPageGlass.css`). Verre allumé, les contrôles de la PAGE prennent l'habit du verre
//! (`lg-glass-btn`…) ; ceux d'une surface le refusent — la surface est déjà un verre, et jamais
//! un verre sur un verre. Un composant le lit au rendu par `on_surface()`.
//!
//! Le drapeau est tenu pendant les TROIS temps de l'enfant : une liste paresseuse (`list`,
//! `uniform_list`) rend ses éléments dans son prepaint, pas dans sa mise en page.
use std::cell::Cell;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Window,
};

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Le rendu en cours est-il sous une surface (feuille, menu, dialogue) ?
pub fn on_surface() -> bool {
    DEPTH.with(|depth| depth.get() > 0)
}

fn within<R>(run: impl FnOnce() -> R) -> R {
    DEPTH.with(|depth| depth.set(depth.get() + 1));
    let out = run();
    DEPTH.with(|depth| depth.set(depth.get().saturating_sub(1)));
    out
}

/// `surface_scope(contenu)` : le contenu d'une feuille, d'un menu ou d'un dialogue.
pub fn surface_scope(child: impl IntoElement) -> SurfaceScope {
    SurfaceScope {
        child: child.into_any_element(),
    }
}

pub struct SurfaceScope {
    child: AnyElement,
}

impl IntoElement for SurfaceScope {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for SurfaceScope {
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
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (within(|| self.child.request_layout(window, cx)), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        within(|| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        within(|| self.child.paint(window, cx));
    }
}
