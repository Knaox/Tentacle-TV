//! DES CALQUES dont l'ordre à la SOURIS n'est pas celui qu'on VOIT. Une page qui se replie se voit PAR-DESSUS celle où
//! l'on revient, mais c'est la page retrouvée qui se clique, dès la première image : le mouvement ne retient aucun
//! geste. GPUI donne la souris au dernier PLACÉ et montre le dernier PEINT : ici les deux ordres se disent à part.
//!
//! ```ignore
//! stack(vec![retrouvée, image, repliée], &[2, 1, 0])   // peints dans l'ordre du vecteur ; la souris au dernier nommé
//! ```
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Position, Style, Window, relative,
};

/// `layers`, du dessous au dessus de ce qu'on voit ; `reach`, leurs rangs, du moins au plus proche de la souris. Chacun
/// se place lui-même (`absolute`) dans la boîte, qui remplit son parent.
pub fn stack(layers: Vec<AnyElement>, reach: &[usize]) -> Stack {
    let mut reach: Vec<usize> = reach.iter().copied().filter(|rank| *rank < layers.len()).collect();
    // Un calque oublié reste sous les autres : jamais un calque peint sans avoir été placé.
    let missing: Vec<usize> = (0..layers.len()).filter(|rank| !reach.contains(rank)).collect();
    reach.splice(0..0, missing);
    Stack { layers, reach }
}

pub struct Stack {
    layers: Vec<AnyElement>,
    reach: Vec<usize>,
}

impl IntoElement for Stack {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Stack {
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
        let children: Vec<LayoutId> = self
            .layers
            .iter_mut()
            .map(|layer| layer.request_layout(window, cx))
            .collect();
        let mut style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        (window.request_layout(style, children, cx), ())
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
        for rank in &self.reach {
            self.layers[*rank].prepaint(window, cx);
        }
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
        for layer in &mut self.layers {
            layer.paint(window, cx);
        }
    }
}
