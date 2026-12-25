//! Le CLIC et la MOLETTE du canal de banc : le pointeur posé, puis appui et relâché (gauche ou
//! droit), `count` fois ; un cran de molette, précis (pavé tactile) ou non (souris).
use gpui::{
    App, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point,
    ScrollDelta, ScrollEvent, TouchPhase, Window, point, px,
};

/// Un cran de molette de `delta` points. `notch` : celui d'une SOURIS (en lignes, sans phase ni
/// verrou d'axe) ; sinon un déplacement précis de pavé tactile, à la `phase` dite (`started`,
/// `ended` ; `moved` par défaut).
pub(super) fn wheel(
    window: &mut Window,
    cx: &mut App,
    at: Point<Pixels>,
    delta: (f32, f32),
    notch: bool,
    phase: Option<&str>,
) {
    let delta = if notch {
        let line = ScrollDelta::Lines(point(1.0, 1.0)).pixel_delta(window.line_height());
        let line = f32::from(line.y).max(1.0);
        ScrollDelta::Lines(point(delta.0 / line, delta.1 / line))
    } else {
        ScrollDelta::Pixels(point(px(delta.0), px(delta.1)))
    };
    let scroll = ScrollEvent {
        position: at,
        delta,
        modifiers: Modifiers::default(),
        touch_phase: match phase {
            Some("started") => TouchPhase::Started,
            Some("ended") => TouchPhase::Ended,
            _ => TouchPhase::Moved,
        },
        source: Default::default(),
    };
    window.dispatch_event(PlatformInput::Scroll(scroll), cx);
}

pub(super) fn click(window: &mut Window, cx: &mut App, at: Point<Pixels>, count: usize, button: MouseButton) {
    let none = Modifiers::default();
    window.dispatch_event(
        PlatformInput::MouseMove(MouseMoveEvent {
            position: at,
            pressed_button: None,
            modifiers: none,
        }),
        cx,
    );
    for click_count in 1..=count {
        let down = MouseDownEvent {
            button,
            position: at,
            modifiers: none,
            click_count,
            first_mouse: false,
        };
        window.dispatch_event(PlatformInput::MouseDown(down), cx);
        let up = MouseUpEvent {
            button,
            position: at,
            modifiers: none,
            click_count,
        };
        window.dispatch_event(PlatformInput::MouseUp(up), cx);
    }
}
