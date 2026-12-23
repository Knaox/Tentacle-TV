//! La scène À L'ÉCHELLE (`vendor/gpui-pre`, retouche n° 1) : ce que GPUI montre d'une page réduite, et qu'une vue
//! gardée en cache se rejoue juste quand le zoom change. La crate retouchée ne joue pas ses essais seule : ils sont ici.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyView, AppContext, Bounds, Context, Entity, IntoElement, Pixels, Render, SceneZoom, StyleRefinement, Styled,
    TestAppContext, Window, canvas, div, fill, point, prelude::*, px, red, size,
};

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
