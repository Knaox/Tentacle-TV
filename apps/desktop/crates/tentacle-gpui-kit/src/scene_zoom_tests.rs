//! La scène À L'ÉCHELLE et FONDUE (`vendor/gpui-pre`, retouches n° 1 à 3) : ce que GPUI montre d'une page réduite, et
//! qu'une vue gardée en cache se rejoue juste quand le zoom change ; figée, elle se rejoue quoi qu'il arrive. La crate retouchée ne joue pas ses essais seule : ils sont ici.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyView, AppContext, Bounds, Context, Entity, IntoElement, Pixels, Render, SceneZoom, StyleRefinement, Styled,
    TestAppContext, Window, canvas, div, fill, point, prelude::*, px, red, size,
};

use crate::motion::plane::{Shown, onto, plane};

fn boxed(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
}

/// La page : un carré au milieu, un autre dans un coin.
struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            |_, (), window, _| {
                window.paint_quad(fill(boxed(100.0, 60.0, 40.0, 20.0), red()));
                window.paint_quad(fill(boxed(300.0, 200.0, 10.0, 10.0), red()));
            },
        )
        .size_full()
    }
}

struct Root {
    page: Entity<Page>,
    zoom: Rc<Cell<Option<SceneZoom<Pixels>>>>,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let zoom = self.zoom.get();
        let set = move |zoom| {
            canvas(|_, _, _| (), move |_, (), window, _| window.set_scene_zoom(zoom))
                .absolute()
                .size_0()
        };
        div()
            .size_full()
            .child(set(zoom))
            .child(AnyView::from(self.page.clone()).cached(StyleRefinement::default().absolute().size_full()))
            .child(set(None))
    }
}

/// Ce qui se voit : les carrés, rognés à leur découpe, en points de la fenêtre.
fn seen(window: &Window) -> Vec<(f32, f32, f32, f32)> {
    let scale = window.scale_factor();
    window
        .painted_quads()
        .iter()
        .map(|quad| {
            let at = quad.bounds.intersect(&quad.content_mask.bounds);
            let points = |side: gpui::ScaledPixels| side.0 / scale;
            (
                points(at.origin.x),
                points(at.origin.y),
                points(at.size.width),
                points(at.size.height),
            )
        })
        .collect()
}

#[gpui::test]
fn a_page_is_shown_smaller_moved_and_clipped_and_comes_back_whole_from_its_cache(cx: &mut TestAppContext) {
    let zoom = Rc::new(Cell::new(None));
    let shared = zoom.clone();
    let (root, cx) = cx.add_window_view(move |_, cx| Root {
        page: cx.new(|_| Page),
        zoom: shared,
    });
    cx.run_until_parked();
    let whole = [(100.0, 60.0, 40.0, 20.0), (300.0, 200.0, 10.0, 10.0)];
    assert_eq!(cx.update(|window, _| seen(window)), whole);

    // À moitié, déplacée de (10, 20), rognée : le premier carré est coupé, le second est dehors.
    zoom.set(Some(SceneZoom {
        factor: 0.5,
        offset: point(px(10.0), px(20.0)),
        clip: boxed(0.0, 0.0, 70.0, 100.0),
        hidden: false,
    }));
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(cx.update(|window, _| seen(window)), [(60.0, 50.0, 10.0, 10.0)]);

    // Peinte sans être montrée.
    zoom.set(zoom.get().map(|zoom| SceneZoom { hidden: true, ..zoom }));
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(cx.update(|window, _| seen(window)), []);

    // Le zoom retiré, la page rejouée de son cache est entière : rien n'avait été gardé réduit.
    zoom.set(None);
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(cx.update(|window, _| seen(window)), whole);
}

/// Une page qui compte ses rendus, et dont la couleur en dépend.
struct Counted(Rc<Cell<u32>>);

impl Render for Counted {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.set(self.0.get() + 1);
        canvas(
            |_, _, _| (),
            |_, (), window, _| window.paint_quad(fill(boxed(10.0, 10.0, 20.0, 20.0), red())),
        )
        .size_full()
    }
}

struct Leaving {
    page: Entity<Counted>,
    shown: Rc<Cell<Shown>>,
}

impl Render for Leaving {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = AnyView::from(self.page.clone()).cached(StyleRefinement::default().absolute().size_full());
        div().size_full().child(plane(self.shown.get(), page))
    }
}

#[gpui::test]
fn a_page_that_leaves_fades_and_shrinks_without_being_drawn_again(cx: &mut TestAppContext) {
    let (renders, shown) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(Shown::PLAIN)));
    let (counted, shared) = (renders.clone(), shown.clone());
    let (root, cx) = cx.add_window_view(move |_, cx| Leaving {
        page: cx.new(|_| Counted(counted)),
        shown: shared,
    });
    cx.run_until_parked();
    let drawn = renders.get();
    for step in 1..=4 {
        shown.set(Shown {
            zoom: Some(onto(
                boxed(0.0, 0.0, 40.0, 40.0),
                boxed(0.0, 0.0, 20.0, 20.0),
                0.5,
                boxed(0.0, 0.0, 900.0, 900.0),
            )),
            opacity: 1.0 - step as f32 * 0.2,
            frozen: true,
            glass: 0.0,
        });
        // L'app entière se redessine (un changement de couleurs), et la page le demande : figée, elle se rejoue.
        root.update(cx, |root, cx| {
            root.page.update(cx, |_, cx| cx.notify());
            cx.notify();
        });
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert_eq!(cx.update(|window, _| seen(window)), [(5.0, 5.0, 10.0, 10.0)]);
        let alpha = cx.update(|window, _| window.painted_quads()[0].background.as_solid().map(|color| color.a));
        assert!((alpha.unwrap_or_default() - shown.get().opacity).abs() < 1e-3);
    }
    assert_eq!(renders.get(), drawn, "pas un rendu de plus");
    // Éteinte, elle ne se montre plus ; rendue à elle-même, elle est entière.
    shown.set(Shown {
        opacity: 0.0,
        ..shown.get()
    });
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(cx.update(|window, _| seen(window)), []);
    shown.set(Shown::PLAIN);
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(cx.update(|window, _| seen(window)), [(10.0, 10.0, 20.0, 20.0)]);
}
