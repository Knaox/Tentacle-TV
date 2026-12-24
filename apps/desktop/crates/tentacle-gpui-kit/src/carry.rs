//! LA VUE PORTÉE, côté kit : `carry(vue, taille)` à la place de `.child(vue)`, pour une vue qui défile avec sa page
//! et dont on connaît la taille. Tant qu'elle ne fait que bouger, GPUI la rejoue décalée (`vendor/gpui-pre`,
//! `window/carry.rs`) au lieu de la reconstruire : même image, au pixel près.
//!
//! Rejouée, elle ne redemande pas ses images : ici on les tient en service pour elle, sinon le cache les libérerait
//! sous ses yeux. Un élément dont l'état dépend de sa place dans la fenêtre borne la course de sa vue par `bound`.
//!
//! Le contenu entier d'une page se porte aussi, sans dire sa hauteur : `carry_whole`, et `pane.rs` pour une page.
mod cell;
pub mod pane;

pub use cell::cell;

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, Bounds, Element, ElementId, EntityId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Size, StyleRefinement, Styled, Window, point, px,
};

use crate::images;

/// `view`, de cette taille, portée par ce qui défile. Son contenu ne dépend que d'elle : ce que son parent lui dit
/// passe par `cx.notify()`.
pub fn carry(view: AnyView, size: Size<Pixels>) -> Carry {
    carry_in(
        view,
        StyleRefinement::default().w(size.width).h(size.height).flex_none(),
    )
}

/// `view` dans une boîte de ce style, dont la taille ne vient pas de son contenu (`size_full()`).
pub fn carry_in(view: AnyView, style: StyleRefinement) -> Carry {
    Carry::around(view.entity_id(), view.carried(style).into_any_element())
}

/// `view`, à la largeur de son parent et à sa hauteur naturelle, portée par ce qui défile.
pub fn carry_whole(view: AnyView) -> Carry {
    Carry::around(view.entity_id(), view.carried_whole().into_any_element())
}

pub struct Carry {
    view: EntityId,
    child: AnyElement,
    /// Les images demandées dès la mise en page.
    demanded: Vec<u64>,
}

impl Carry {
    fn around(view: EntityId, child: AnyElement) -> Self {
        Self {
            view,
            child,
            demanded: Vec::new(),
        }
    }
}

impl IntoElement for Carry {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Carry {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::NamedInteger("carry".into(), self.view.as_u64()))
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
        images::begin_demands(cx);
        let layout = self.child.request_layout(window, cx);
        self.demanded = images::end_demands(cx);
        (layout, ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        images::begin_demands(cx);
        self.child.prepaint(window, cx);
        let mut demanded = std::mem::take(&mut self.demanded);
        demanded.extend(images::end_demands(cx));
        let Some(id) = id else { return };
        let reused = window.view_reused(self.view);
        window.with_element_state(id, |kept: Option<Rc<[u64]>>, _| {
            let kept = match kept {
                Some(kept) if reused => {
                    images::hold_all(&kept, cx);
                    kept
                }
                _ => demanded.into(),
            };
            ((), kept)
        });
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

/// Un élément en `bounds` suit s'il est dans `region` (à l'approche de l'écran) : sa vue se reconstruira avant qu'il
/// n'y entre, ou n'en sorte. Sans effet hors d'une vue portée.
pub fn bound(bounds: Bounds<Pixels>, region: Bounds<Pixels>, window: &mut Window) {
    let (x, y) = course(bounds, region);
    window.limit_carry(px(x.0)..px(x.1), px(y.0)..px(y.1));
}

/// À poser dans une vue portée qui guette une place, ou un défilement : tant qu'elle est là, la vue se reconstruit
/// à chaque mouvement.
pub fn pin() -> impl IntoElement {
    gpui::canvas(|_, window, _| window.never_carry(), |_, _, _, _| {})
        .absolute()
        .size_0()
}

/// À poser dans une boîte `relative()` qui ne se dessine qu'à moins de `margin` de l'écran : sa vue portée se
/// reconstruit quand elle y entre, et quand elle en sort.
pub fn watch(margin: f32) -> impl IntoElement {
    let probe = move |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
        let height = window.viewport_size().height;
        let near = Bounds::from_corners(point(px(-FAR), px(-margin)), point(px(FAR), height + px(margin)));
        bound(bounds, near, window);
    };
    gpui::canvas(probe, |_, _, _, _| {}).absolute().inset_0()
}

/// À poser au relevé d'un bas de page qui fait venir la suite à moins de `margin` sous l'écran : sa vue portée se
/// reconstruit quand il y entre.
pub fn watch_below(bounds: Bounds<Pixels>, margin: f32, window: &mut Window) {
    let height = window.viewport_size().height;
    let near = Bounds::from_corners(point(px(-FAR), px(-FAR)), point(px(FAR), height + px(margin)));
    bound(bounds, near, window);
}

const FAR: f32 = 1.0e6;

/// Le déplacement permis, par axe, sans que `bounds` ne change de côté de `region`. PUR.
fn course(bounds: Bounds<Pixels>, region: Bounds<Pixels>) -> ((f32, f32), (f32, f32)) {
    // Sur un axe : `[a, b]` de l'élément, `[from, to]` de la région.
    let axis = |a: Pixels, b: Pixels, from: Pixels, to: Pixels| {
        let (to_enter_from_low, to_enter_from_high) = (f32::from(from - b), f32::from(to - a));
        if to_enter_from_low >= 0.0 {
            // Avant elle : il peut avancer jusqu'à elle.
            (false, (-FAR, to_enter_from_low), to_enter_from_low)
        } else if to_enter_from_high <= 0.0 {
            (false, (to_enter_from_high, FAR), -to_enter_from_high)
        } else {
            // Dedans : jusqu'à en sortir.
            (true, (to_enter_from_low, to_enter_from_high), 0.0)
        }
    };
    let (in_x, x, gap_x) = axis(bounds.left(), bounds.right(), region.left(), region.right());
    let (in_y, y, gap_y) = axis(bounds.top(), bounds.bottom(), region.top(), region.bottom());
    let free = (-FAR, FAR);
    match (in_x, in_y) {
        (true, true) => (x, y),
        // Dehors par un seul côté : lui seul retient.
        (true, false) => (free, y),
        (false, true) => (x, free),
        (false, false) if gap_y >= gap_x => (free, y),
        (false, false) => (x, free),
    }
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    fn at(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    #[test]
    fn a_picture_may_travel_until_it_has_to_be_asked_for() {
        // L'approche : la fenêtre, et 400 points au-dessus et au-dessous.
        let region = at(0.0, -400.0, 1440.0, 1700.0);
        // Dessous : elle monte de 200 au plus, descend sans fin, va de côté sans fin.
        let (x, y) = course(at(100.0, 1500.0, 160.0, 240.0), region);
        assert_eq!((x, y), ((-FAR, FAR), (-200.0, FAR)));
        // Dedans : jusqu'à en sortir, par n'importe quel bord.
        let (x, y) = course(at(100.0, 100.0, 160.0, 240.0), region);
        assert_eq!((x, y), ((-260.0, 1340.0), (-740.0, 1200.0)));
        // À droite d'une rangée, hors de la fenêtre : le défilement de la page ne la fait pas entrer.
        let (x, y) = course(at(1500.0, 100.0, 160.0, 240.0), region);
        assert_eq!((x, y), ((-60.0, FAR), (-FAR, FAR)));
    }
}
