//! LA LIGNE QUI NE SE CONSTRUIT QUE PRÈS DE L'ÉCRAN. Une liste longue (cinq cents favoris rangés par genre) posait
//! toutes ses lignes à chaque image. Chacune garde sa place, à sa hauteur dite d'avance ; ce qu'elle porte ne se
//! construit qu'à moins de `MARGIN` de la fenêtre, d'après sa VRAIE place, sans calcul de défilement chez l'appelant.
//!
//! ```ignore
//! near(px(340.0), move |reach, window, cx| (reach == Reach::Close).then(|| ligne(…).into_any_element()))
//! ```
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Style, Window, point, px, relative,
};

/// Au-delà de l'approche d'une image (400, `images::approach`) : ce qui doit se charger d'avance est construit.
const MARGIN: Pixels = px(480.0);
/// Jusqu'où une image vue reste en service (`images::approach`, 800) : la ligne la tient encore (`Reach::Held`).
const HELD: Pixels = px(820.0);

/// Où est la ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// À l'écran, ou à son approche : elle se construit.
    Close,
    /// Plus loin, pas encore oubliée : de quoi garder ses images, rien à dessiner.
    Held,
}

type Build = Box<dyn FnOnce(Reach, &mut Window, &mut App) -> Option<AnyElement>>;

/// Une ligne de `height`, toute la largeur de son parent, construite par `build` d'après la place qu'elle a.
pub fn near(height: Pixels, build: impl FnOnce(Reach, &mut Window, &mut App) -> Option<AnyElement> + 'static) -> Near {
    Near {
        height,
        build: Some(Box::new(build)),
    }
}

pub struct Near {
    height: Pixels,
    build: Option<Build>,
}

/// Où est cette boîte, dans une fenêtre haute de `view` ? `None` : trop loin pour qu'on s'en occupe. PUR.
fn reach(top: Pixels, bottom: Pixels, view: Pixels) -> Option<Reach> {
    let within = |margin: Pixels| bottom > -margin && top < view + margin;
    match (within(MARGIN), within(HELD)) {
        (true, _) => Some(Reach::Close),
        (false, true) => Some(Reach::Held),
        _ => None,
    }
}

impl IntoElement for Near {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Near {
    type RequestLayoutState = ();
    type PrepaintState = Option<AnyElement>;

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
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = self.height.into();
        style.flex_shrink = 0.0;
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        // Portée par sa page, elle s'y reconstruit en changeant d'état.
        for margin in [MARGIN, HELD] {
            let (from, to) = (
                point(px(-1.0e6), -margin),
                point(px(1.0e6), window.viewport_size().height + margin),
            );
            crate::carry::bound(bounds, Bounds::from_corners(from, to), window);
        }
        let reach = reach(bounds.top(), bounds.bottom(), window.viewport_size().height)?;
        let mut line = self.build.take()?(reach, window, cx)?;
        line.layout_as_root(bounds.size.into(), window, cx);
        line.prepaint_at(bounds.origin, window, cx);
        Some(line)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        line: &mut Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(line) = line {
            line.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_built_before_it_is_seen() {
        let at = |top: f32| reach(px(top), px(top + 340.0), px(900.0));
        assert_eq!((at(0.0), at(1300.0)), (Some(Reach::Close), Some(Reach::Close)));
        assert_eq!((at(1400.0), at(1800.0)), (Some(Reach::Held), None));
        assert_eq!((at(-800.0), at(-830.0)), (Some(Reach::Close), Some(Reach::Held)));
        assert_eq!(at(-1200.0), None);
    }
}
