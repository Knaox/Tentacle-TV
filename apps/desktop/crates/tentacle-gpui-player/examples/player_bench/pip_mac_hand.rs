//! Les gestes et les relevés de l'épreuve « PiP » de macOS (`pip_mac.rs`) : l'état de la fenêtre
//! PiP, un appui-glisser-lâcher de la main passé par la VUE (évènements de GPUI, pointeur d'écran
//! factice), un survol, un rendu, une pause photographiable.
use gpui::{
    AsyncApp, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, WindowHandle, point, px,
};
use serde_json::Value;

use crate::report::pause;
use crate::stage::BenchStage;

pub fn state(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) -> Value {
    handle
        .update(cx, |s, _, cx| s.player.read(cx).pip_mac_state())
        .ok()
        .flatten()
        .unwrap_or(Value::Null)
}

pub fn rect(v: &Value) -> [f64; 4] {
    let n = |i: usize| v[i].as_f64().unwrap_or(f64::NAN);
    [n(0), n(1), n(2), n(3)]
}

/// La carte est-elle DANS la zone de la page (au point près) ?
pub fn inside(card: [f64; 4], page: [f64; 4]) -> bool {
    card[0] >= page[0] - 0.5
        && card[1] >= page[1] - 0.5
        && card[0] + card[2] <= page[0] + page[2] + 0.5
        && card[1] + card[3] <= page[1] + page[3] + 0.5
}

pub fn input(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, event: PlatformInput) {
    let _ = handle.update(cx, |s, _, cx| s.player.update(cx, |p, cx| p.pip_input(event, cx)));
}

fn pointer(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, at: Option<(f64, f64)>) {
    let _ = handle.update(cx, |s, _, cx| s.player.update(cx, |p, _| p.pip_fake_pointer(at)));
}

/// Un geste de la main : appui en `at` (repère de la fenêtre PiP), le pointeur d'écran parti de
/// `screen`, déplacé de `by` en quatre pas, puis lâché.
pub async fn gesture(
    handle: WindowHandle<BenchStage>,
    cx: &mut AsyncApp,
    at: (f64, f64),
    screen: (f64, f64),
    by: (f64, f64),
) {
    // Le banc est DERRIÈRE les autres fenêtres : occultée, GPUI ne redessine pas la fenêtre PiP
    // (ses zones de saisie resteraient d'avant). Une main n'agit que sur une fenêtre vue : dessinée.
    let _ = handle.update(cx, |s, _, cx| s.player.update(cx, |p, cx| p.pip_draw(cx)));
    let position = point(px(at.0 as f32), px(at.1 as f32));
    pointer(handle, cx, Some(screen));
    input(
        handle,
        cx,
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Default::default(),
            click_count: 1,
            first_mouse: false,
        }),
    );
    for step in 1..=4 {
        let k = f64::from(step) / 4.0;
        pointer(handle, cx, Some((screen.0 + by.0 * k, screen.1 + by.1 * k)));
        input(
            handle,
            cx,
            PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position,
                pressed_button: Some(MouseButton::Left),
                modifiers: Default::default(),
            }),
        );
        pause(cx, 40).await;
    }
    input(
        handle,
        cx,
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Default::default(),
            click_count: 1,
        }),
    );
    pointer(handle, cx, None);
    pause(cx, 120).await;
}

/// `TENTACLE_PIP_STEP_MS` : une pause après chaque étape (pour la photographier de dehors).
pub async fn breathe(cx: &mut AsyncApp) {
    if let Some(ms) = std::env::var("TENTACLE_PIP_STEP_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        pause(cx, ms).await;
    }
}

pub fn hover(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, at: (f64, f64)) {
    input(
        handle,
        cx,
        PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px(at.0 as f32), px(at.1 as f32)),
            pressed_button: None,
            modifiers: Default::default(),
        }),
    );
}
