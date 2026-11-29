//! La portée du cache des images : tout ce qui est SOUS elle charge ses
//! `img(…)` par le cache de la coquille.
//!
//! `gpui::image_cache(…)` ne pousse son cache que pendant la mise en page et
//! la peinture de ses enfants — pas pendant leur `prepaint`. Or une `list` ou
//! une `uniform_list` met ses éléments en page DANS son prepaint : leurs
//! `img(…)` retombaient sur le cache global de GPUI, qui ne libère jamais une
//! image (+400 Mo après un défilement de bibliothèque, mesuré par l'axe
//! biblio). Cette portée le pousse pendant les TROIS temps.
//!
//! Reste hors portée : un élément `deferred` (GPUI le met en place après
//! l'arbre, à la racine) — y passer par `ImageBox`, qui s'adresse au cache
//! lui-même et ne dépend d'aucune portée.

use gpui::{
    AnyElement, AnyImageCache, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};

/// `image_scope(enfant)` : l'enfant et toute sa descendance sous le cache.
pub fn image_scope(child: impl IntoElement) -> ImageScope {
    ImageScope {
        child: child.into_any_element(),
    }
}

pub struct ImageScope {
    child: AnyElement,
}

fn cache(cx: &App) -> Option<AnyImageCache> {
    Some(super::pipeline(cx).into())
}

impl IntoElement for ImageScope {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for ImageScope {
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
        let cache = cache(cx);
        let layout = window.with_image_cache(cache, |window| self.child.request_layout(window, cx));
        (layout, ())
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
        let cache = cache(cx);
        window.with_image_cache(cache, |window| self.child.prepaint(window, cx));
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
        let cache = cache(cx);
        window.with_image_cache(cache, |window| self.child.paint(window, cx));
    }
}
