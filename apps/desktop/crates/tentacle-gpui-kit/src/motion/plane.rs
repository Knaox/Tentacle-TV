//! UN PLAN : une page (ou tout un sous-arbre) montrée ailleurs qu'elle n'est — plus petite, déplacée, rognée, fondue —
//! SANS être remise en page ni redessinée. Sa vue reste en cache ; seules ses primitives sont multipliées à leur entrée
//! dans la scène (`vendor/gpui-pre`, retouches n° 1 à 3). C'est ce qui rend un grand mouvement gratuit.
//!
//! ```ignore
//! plane(Shown { zoom: Some(zoom), opacity: 0.6, frozen: true, glass: 0.0 }, PageHost::element(&host, true))
//! ```
//! - La souris n'en sait rien : l'enfant prend les clics là où il est POSÉ. Une page qui arrive se clique donc déjà à sa
//!   place finale pendant qu'elle grandit.
//! - Un verre natif suit mal un plan : loin de sa place, ses surfaces y portent leur habit, qui se fond dans le verre à
//!   mesure que la page se pose (`glass`, et `glass_near`).
//! - ⚠️ Un `deferred(…)` (un menu) se peint après l'arbre, donc hors du plan. Deux plans ne s'emboîtent pas.
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    SceneFade, SceneMarks, SceneZoom, Window, point,
};

use crate::glass;

/// Où et comment l'enfant se montre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shown {
    /// L'échelle, la place, la découpe ; `None` : tel quel.
    pub zoom: Option<SceneZoom<Pixels>>,
    /// De 0 à 1.
    pub opacity: f32,
    /// Ses vues en cache se rejouent quoi qu'il arrive : une page qui s'en va ne change plus.
    pub frozen: bool,
    /// Ce qu'on voit de ses verres natifs, de 0 (leur habit) à 1.
    pub glass: f32,
}

impl Shown {
    /// Tel quel : rien n'est touché.
    pub const PLAIN: Self = Self {
        zoom: None,
        opacity: 1.0,
        frozen: false,
        glass: 1.0,
    };
}

/// La part du trajet, à chacun de ses bouts, où un verre se fond avec son habit : la page n'y bouge presque plus.
const GLASS_NEAR: f32 = 0.18;

/// Ce qu'on voit des verres d'une page à cette part de SA place (0 : elle y est).
pub fn glass_near(far: f32) -> f32 {
    let near = (1.0 - far.abs() / GLASS_NEAR).clamp(0.0, 1.0);
    near * near * (3.0 - 2.0 * near)
}

/// L'homothétie qui montre le rectangle `from` à la place du rectangle `to` : le même milieu, au facteur `factor`.
pub fn onto(from: Bounds<Pixels>, to: Bounds<Pixels>, factor: f32, clip: Bounds<Pixels>) -> SceneZoom<Pixels> {
    let (from, to) = (from.center(), to.center());
    SceneZoom {
        factor,
        offset: point(to.x - from.x * factor, to.y - from.y * factor),
        clip,
        hidden: false,
    }
}

pub fn plane(shown: Shown, child: impl IntoElement) -> Plane {
    Plane {
        shown,
        child: child.into_any_element(),
    }
}

pub struct Plane {
    shown: Shown,
    child: AnyElement,
}

impl IntoElement for Plane {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Plane {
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
        (self.child.request_layout(window, cx), ())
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
        let child = &mut self.child;
        window.with_frozen_views(self.shown.frozen, |window| {
            child.prepaint(window, cx);
        });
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
        if self.shown == Shown::PLAIN {
            self.child.paint(window, cx);
            return;
        }
        window.set_scene_zoom(self.shown.zoom);
        window.set_scene_fade(Some(SceneFade {
            opacity: self.shown.opacity,
            marks: Some(SceneMarks {
                hue: glass::SENTINEL_HUE,
                presence: self.shown.glass,
            }),
        }));
        self.child.paint(window, cx);
        window.set_scene_zoom(None);
        window.set_scene_fade(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, size};

    #[test]
    fn a_card_is_shown_on_the_place_it_grows_into() {
        let boxed = |x: f32, y: f32, w: f32, h: f32| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let (card, scene) = (boxed(300.0, 500.0, 160.0, 90.0), boxed(0.0, 0.0, 1440.0, 810.0));
        let zoom = onto(card, scene, 9.0, scene);
        let shown = |x: f32, y: f32| (x * 9.0 + f32::from(zoom.offset.x), y * 9.0 + f32::from(zoom.offset.y));
        assert_eq!(shown(300.0, 500.0), (0.0, 0.0));
        assert_eq!(shown(460.0, 590.0), (1440.0, 810.0));
    }
}
