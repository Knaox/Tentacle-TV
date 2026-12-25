//! LA LIGNE QUI NE SE CONSTRUIT QUE PRÈS DE L'ÉCRAN. Une liste longue (cinq cents favoris rangés par genre) posait
//! toutes ses lignes à chaque image. Chacune garde sa place, à sa hauteur dite d'avance ; ce qu'elle porte ne se
//! construit qu'à moins de `MARGIN` de la fenêtre, d'après sa VRAIE place, sans calcul de défilement chez l'appelant.
//!
//! ```ignore
//! near(px(340.0), move |reach, window, cx| (reach == Reach::Close).then(|| ligne(…).into_any_element()))
//! ```
use std::cell::Cell;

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

/// Combien de cartes neuves se construisent par image, pour des lignes encore hors de vue.
const AT_ONCE: usize = 4;

thread_local! {
    /// La ligne qui se construit est-elle sous les yeux ?
    static IN_VIEW: Cell<bool> = const { Cell::new(true) };
    /// Les cartes neuves construites, et à quelle image.
    static BUILT: Cell<(u64, usize)> = const { Cell::new((0, 0)) };
}

/// Une carte neuve de plus se construit-elle à cette image ? Sous les yeux, toujours. Hors de vue, `AT_ONCE` par image :
/// une ligne entière d'un coup faisait un trou dans le défilement. Refusée, l'appelant tient sa place, et la vue en
/// cours est redessinée à l'image suivante.
pub fn may_build(window: &mut Window) -> bool {
    IN_VIEW.get() || take_turn(window)
}

/// De même, pour ce que l'appelant sait invisible (une rangée retenue avant son entrée).
pub(crate) fn take_turn(window: &mut Window) -> bool {
    let (frame, built) = (window.frame_number(), BUILT.get());
    let built = if built.0 == frame { built.1 } else { 0 };
    if built >= AT_ONCE {
        let view = window.current_view();
        window.on_next_frame(move |_, cx| cx.notify(view));
        return false;
    }
    BUILT.set((frame, built + 1));
    true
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
        let screen = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
        let build = self.build.take()?;
        let around = IN_VIEW.replace(bounds.intersects(&screen));
        let line = build(reach, window, cx);
        IN_VIEW.set(around);
        let mut line = line?;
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
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{Context, Render, Styled, TestAppContext, div, prelude::*};

    use super::*;

    #[test]
    fn a_line_is_built_before_it_is_seen() {
        let at = |top: f32| reach(px(top), px(top + 340.0), px(900.0));
        assert_eq!((at(0.0), at(1300.0)), (Some(Reach::Close), Some(Reach::Close)));
        assert_eq!((at(1400.0), at(1800.0)), (Some(Reach::Held), None));
        assert_eq!((at(-800.0), at(-830.0)), (Some(Reach::Close), Some(Reach::Held)));
        assert_eq!(at(-1200.0), None);
    }

    /// Dix cartes dans une ligne, à cette hauteur ; combien se sont construites à chaque image.
    struct Page {
        top: f32,
        built: Rc<RefCell<Vec<usize>>>,
        standing: Rc<Cell<usize>>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (built, standing) = (self.built.clone(), self.standing.clone());
            let line = near(px(300.0), move |_, window, _| {
                let left = 10 - standing.get();
                let now = (0..left).filter(|_| may_build(window)).count();
                standing.set(standing.get() + now);
                built.borrow_mut().push(now);
                Some(div().into_any_element())
            });
            div().size_full().pt(px(self.top)).child(line)
        }
    }

    fn built_from(top: f32, cx: &mut TestAppContext) -> Vec<usize> {
        let built = Rc::new(RefCell::new(Vec::new()));
        let told = built.clone();
        let (_, cx) = cx.add_window_view(move |_, _| Page {
            top,
            built: told,
            standing: Rc::default(),
        });
        cx.run_until_parked();
        while cx.update(|window, cx| window.simulate_next_frame(cx)) > 0 {
            cx.run_until_parked();
        }
        built.take().into_iter().filter(|now| *now > 0).collect()
    }

    #[gpui::test]
    fn a_line_in_view_is_whole_at_once_a_coming_one_takes_a_few_frames(cx: &mut TestAppContext) {
        assert_eq!(built_from(0.0, cx), [10]);
        let height = cx.update(|cx| {
            cx.primary_display()
                .map_or(1080.0, |display| f32::from(display.bounds().size.height))
        });
        assert_eq!(built_from(height + 200.0, cx), [4, 4, 2]);
    }
}
