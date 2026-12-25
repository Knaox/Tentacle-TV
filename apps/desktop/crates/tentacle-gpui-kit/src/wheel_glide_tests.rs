//! LA MOLETTE QUI GLISSE (`vendor/gpui-pre`, retouche n° 9), dans une vraie fenêtre GPUI (plateforme d'essai) : un cran
//! traverse la page image par image, au même endroit, et s'arrête à l'appui. Sa physique a ses essais à elle
//! (`vendor/gpui-pre/src/window/wheel/course.rs`). macOS garde sa molette : rien à y éprouver.
#![cfg(not(target_os = "macos"))]
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Context, InteractiveElement, IntoElement, Modifiers, MouseButton, ParentElement, Pixels, Point, Render,
    ScrollDelta, ScrollEvent, ScrollHandle, StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext,
    Window, div, point, px,
};

use crate::wheel::{HorizontalTrack, notches};

/// Deux colonnes qui défilent, l'une à côté de l'autre ; une rangée horizontale en tête de la première.
#[derive(Clone, Default)]
struct Seen {
    left: ScrollHandle,
    right: ScrollHandle,
    track: ScrollHandle,
    /// Les crans comptés par la colonne de gauche, évènement par évènement.
    notches: Rc<RefCell<Vec<f32>>>,
    hovered: Rc<Cell<bool>>,
}

impl Render for Seen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (told, hovered) = (self.notches.clone(), self.hovered.clone());
        let column = |id: &'static str, at: f32, handle: &ScrollHandle| {
            div()
                .id(id)
                .absolute()
                .left(px(at))
                .top_0()
                .w(px(200.0))
                .h(px(400.0))
                .overflow_y_scroll()
                .track_scroll(handle)
        };
        let track = div()
            .id("track")
            .w(px(200.0))
            .h(px(100.0))
            .horizontal_track()
            .track_scroll(&self.track)
            .child(div().w(px(2000.0)).h(px(100.0)));
        div()
            .size_full()
            .child(
                column("left", 0.0, &self.left)
                    .on_scroll(move |event, window, _| told.borrow_mut().push(notches(event, window).y))
                    .child(track)
                    .child(div().h(px(5000.0))),
            )
            .child(
                column("right", 200.0, &self.right)
                    .on_hover(move |on, _, _| hovered.set(*on))
                    .child(div().h(px(5000.0))),
            )
    }
}

const ON_LEFT: Point<Pixels> = Point {
    x: px(50.0),
    y: px(50.0),
};

fn notch(cx: &mut VisualTestContext, lines: Point<f32>) {
    cx.simulate_event(ScrollEvent {
        position: ON_LEFT,
        delta: ScrollDelta::Lines(lines),
        ..ScrollEvent::default()
    });
}

/// Une image : ce qu'elle doit jouer, puis son dessin. Rend si elle avait quelque chose à jouer.
fn frame(cx: &mut VisualTestContext) -> bool {
    std::thread::sleep(Duration::from_millis(4));
    let played = cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    played > 0
}

fn page(cx: &mut TestAppContext) -> (Seen, &mut VisualTestContext) {
    let seen = Seen::default();
    let shown = seen.clone();
    let (_, cx) = cx.add_window_view(move |_, _| shown);
    cx.run_until_parked();
    (seen, cx)
}

#[gpui::test]
fn a_notch_crosses_the_page_frame_by_frame(cx: &mut TestAppContext) {
    let (seen, cx) = page(cx);
    notch(cx, point(0.0, -3.0));
    assert_eq!(seen.left.offset().y, px(0.0), "rien ne saute à l'arrivée du cran");
    let mut places = vec![0.0_f32];
    while frame(cx) {
        places.push(f32::from(seen.left.offset().y));
    }
    // Au moins une place entre le départ et l'arrivée : leur nombre est celui des images que la machine a eu le temps de voir.
    assert!(places.len() > 2, "une course, pas un saut : {places:?}");
    assert!(places.is_sorted_by(|a, b| a >= b), "jamais en arrière : {places:?}");
    // Un cran vaut 120 points, comme dans Chrome sous KDE — et la rangée qu'il traverse ne le prend pas.
    assert!((places.last().expect("une place") + 120.0).abs() < 0.1, "{places:?}");
    assert_eq!(seen.track.offset().x, px(0.0));
    // Qui compte les crans en voit UN, une fois.
    let told = seen.notches.borrow();
    assert_eq!(
        told.iter().filter(|notches| **notches != 0.0).collect::<Vec<_>>(),
        [&-1.0]
    );
}

#[gpui::test]
fn a_sideways_notch_goes_to_the_track_alone(cx: &mut TestAppContext) {
    let (seen, cx) = page(cx);
    notch(cx, point(-3.0, 0.0));
    while frame(cx) {}
    assert!((f32::from(seen.track.offset().x) + 120.0).abs() < 0.1);
    assert_eq!(seen.left.offset().y, px(0.0));
}

#[gpui::test]
fn the_course_stays_where_the_notch_fell(cx: &mut TestAppContext) {
    let (seen, cx) = page(cx);
    notch(cx, point(0.0, -6.0));
    frame(cx);
    // La main repart vers l'autre colonne : elle la survole, elle ne la fait pas défiler.
    cx.simulate_mouse_move(point(px(300.0), px(50.0)), None, Modifiers::default());
    assert!(seen.hovered.get());
    while frame(cx) {
        assert!(seen.hovered.get(), "le survol reste sous la main");
    }
    assert!((f32::from(seen.left.offset().y) + 240.0).abs() < 0.1);
    assert_eq!(seen.right.offset().y, px(0.0));
}

#[gpui::test]
fn a_press_stops_the_page_dead(cx: &mut TestAppContext) {
    let (seen, cx) = page(cx);
    notch(cx, point(0.0, -9.0));
    while seen.left.offset().y == px(0.0) {
        assert!(frame(cx), "la page part");
    }
    cx.simulate_mouse_down(ON_LEFT, MouseButton::Left, Modifiers::default());
    let held = seen.left.offset().y;
    assert!(held < px(0.0) && held > px(-360.0));
    while frame(cx) {}
    assert_eq!(seen.left.offset().y, held);
}

#[gpui::test]
fn a_trackpad_stays_direct_and_takes_over(cx: &mut TestAppContext) {
    let (seen, cx) = page(cx);
    notch(cx, point(0.0, -3.0));
    cx.simulate_event(ScrollEvent {
        position: ON_LEFT,
        delta: ScrollDelta::Pixels(point(px(0.0), px(-17.0))),
        ..ScrollEvent::default()
    });
    assert_eq!(seen.left.offset().y, px(-17.0), "les points d'un pavé : tout de suite");
    while frame(cx) {}
    assert_eq!(
        seen.left.offset().y,
        px(-17.0),
        "la course du cran s'est effacée devant lui"
    );
}

#[gpui::test]
fn reduced_motion_keeps_the_plain_jump(cx: &mut TestAppContext) {
    let (seen, cx) = page(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    notch(cx, point(0.0, -3.0));
    assert_eq!(seen.left.offset().y, px(-120.0));
}
