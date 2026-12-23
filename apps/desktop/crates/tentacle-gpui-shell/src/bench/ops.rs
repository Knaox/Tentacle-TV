//! Les GESTES du canal de banc, exécutés sur le fil de l'interface. Un refus est un code d'une
//! liste fermée : `bad_request`, `no_window`, `not_found`, `no_capture`, `capture_failed`, `timeout`.
use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, AsyncApp, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent,
    MouseExitEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, Window, point, px,
};
use serde_json::{Value, json};
use tentacle_gpui_kit::{bench, i18n, route, theme};

pub(super) fn refused(code: &str) -> Value {
    json!({ "ok": false, "error": code })
}

fn number(request: &Value, name: &str) -> Option<f32> {
    request.get(name).and_then(Value::as_f64).map(|value| value as f32)
}

fn text<'a>(request: &'a Value, name: &str) -> Option<&'a str> {
    request.get(name).and_then(Value::as_str)
}

/// Le point visé : `x`, `y`, ou le centre du repère `find`.
fn target(request: &Value) -> Result<Point<Pixels>, Value> {
    if let Some(name) = text(request, "find") {
        let bounds = bench::bounds_of(name).ok_or_else(|| refused("not_found"))?;
        return Ok(bounds.center());
    }
    match (number(request, "x"), number(request, "y")) {
        (Some(x), Some(y)) => Ok(point(px(x), px(y))),
        _ => Err(refused("bad_request")),
    }
}

/// `cmd-k`, `shift-tab`, `enter`, `a` → la frappe. Le caractère n'est porté que par une touche
/// simple sans ⌘ ni ctrl (une touche nommée n'insère rien : `verdict-socle.md` § 8).
fn keystroke(source: &str) -> Keystroke {
    let mut modifiers = Modifiers::default();
    let mut key = String::new();
    for part in source.split('-') {
        match part {
            "cmd" | "super" | "win" => modifiers.platform = true,
            "ctrl" | "control" => modifiers.control = true,
            "alt" | "option" => modifiers.alt = true,
            "shift" => modifiers.shift = true,
            "fn" => modifiers.function = true,
            other => key = other.to_owned(),
        }
    }
    let printable = key.chars().count() == 1 && !modifiers.platform && !modifiers.control;
    let key_char = printable.then(|| {
        if modifiers.shift {
            key.to_uppercase()
        } else {
            key.clone()
        }
    });
    Keystroke {
        modifiers,
        key,
        key_char,
    }
}

fn press(window: &mut Window, cx: &mut App, stroke: Keystroke) {
    if stroke.key_char.is_some() {
        window.dispatch_keystroke(stroke, cx);
    } else {
        let down = KeyDownEvent {
            keystroke: stroke.clone(),
            is_held: false,
            prefer_character_input: false,
        };
        window.dispatch_event(PlatformInput::KeyDown(down), cx);
        // Le relâché aussi, comme un vrai doigt : GPUI change Entrée / Espace en clic AU RELÂCHÉ.
        window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: stroke }), cx);
    }
}

#[cfg(feature = "bench")]
fn shot(window: &Window, path: &str) -> Value {
    match window.render_to_image() {
        Ok(image) => match image.save(path) {
            Ok(()) => json!({ "ok": true, "path": path, "width": image.width(), "height": image.height() }),
            Err(_) => refused("capture_failed"),
        },
        Err(_) => refused("capture_failed"),
    }
}

#[cfg(not(feature = "bench"))]
fn shot(_: &Window, _: &str) -> Value {
    refused("no_capture")
}

pub(super) async fn run(request: &Value, cx: &mut AsyncApp) -> Value {
    let Some(op) = text(request, "op") else {
        return refused("bad_request");
    };
    if op == "waitCalm" {
        let limit = number(request, "ms").unwrap_or(8000.0);
        return super::report::wait_calm(cx, Duration::from_millis(limit as u64)).await;
    }
    // `"window": 1` : la DEUXIÈME fenêtre de l'app (le PiP) ; la page sinon.
    let index = number(request, "window").map_or(0, |index| index as usize);
    let Some(handle): Option<AnyWindowHandle> = cx.update(|cx| cx.windows().get(index).copied()) else {
        return refused("no_window");
    };
    // La fenêtre est tenue, jamais une entité : un évènement injecté rappelle ses écouteurs.
    let answer = handle.update(cx, |_, window, cx| act(op, request, window, cx));
    answer.unwrap_or_else(|_| refused("no_window"))
}

/// Une requête faite À la fenêtre (d'un banc au-dehors, ou d'un parcours joué dedans : `play.rs`).
pub(super) fn act(op: &str, request: &Value, window: &mut Window, cx: &mut App) -> Value {
    let done = || json!({ "ok": true });
    match op {
        "state" => super::report::state(window, cx),
        "navTimes" => super::report::nav_times(cx),
        "go" => match text(request, "route") {
            Some(address) => {
                bench::clear();
                // Le geste du banc vaut un appui : la mesure de l'instantané part d'ici.
                crate::nav_clock::input();
                route::navigate(address, cx);
                done()
            }
            None => refused("bad_request"),
        },
        "back" => {
            crate::nav_clock::input();
            json!({ "ok": route::back(cx) })
        }
        "resize" => match (number(request, "width"), number(request, "height")) {
            (Some(width), Some(height)) => {
                window.resize(gpui::size(gpui::px(width), gpui::px(height)));
                done()
            }
            _ => refused("bad_request"),
        },
        "poke" => {
            crate::page_host::poke(cx);
            done()
        }
        // Ce qu'une zone dirait d'un bouton de la barre : `{"op":"barMark","badge":3,"open":true}` (la cloche).
        "barMark" => {
            let action = match text(request, "action") {
                Some("watchTogether") => tentacle_gpui_kit::bar::BarAction::WatchTogether,
                _ => tentacle_gpui_kit::bar::BarAction::Notifications,
            };
            tentacle_gpui_kit::bar::set_badge(cx, action, number(request, "badge").unwrap_or(0.0) as usize);
            tentacle_gpui_kit::bar::set_open(cx, action, request.get("open").and_then(Value::as_bool) == Some(true));
            // `"queue": 0.42` : un lot hors ligne à 42 % (l'anneau des transferts) ; absent : rien en file.
            tentacle_gpui_kit::bar::set_queue(cx, number(request, "queue"));
            done()
        }
        "theme" => {
            let mode = if text(request, "mode") == Some("light") {
                theme::ThemeMode::Light
            } else {
                theme::ThemeMode::Dark
            };
            theme::set_mode(mode, cx);
            done()
        }
        "ribbon" => super::ribbon::run(request, cx),
        "ribbonTrace" => super::ribbon::report(),
        "skin" => super::skin::run(request, cx),
        "skinTrace" => crate::skin_trace::report(),
        "play" | "frames" | "census" => super::play::run(op, request, window),
        "lang" => {
            i18n::set_lang(i18n::Lang::from_tag(text(request, "lang").unwrap_or("fr")), cx);
            crate::menus::set_menus(cx);
            done()
        }
        "pointer" => match target(request) {
            Ok(at) => {
                // `"pressed": true` : le bouton gauche reste tenu (un glisser, entre `down` et `up`).
                let held = request.get("pressed").and_then(Value::as_bool) == Some(true);
                let moved = MouseMoveEvent {
                    position: at,
                    pressed_button: held.then_some(MouseButton::Left),
                    modifiers: Modifiers::default(),
                };
                window.dispatch_event(PlatformInput::MouseMove(moved), cx);
                done()
            }
            Err(why) => why,
        },
        // Le pointeur SORT de la fenêtre (vers une autre fenêtre, vers le PiP), sans dernier mouvement :
        // ce que la plateforme envoie quand la main part vite, à la dernière place vue.
        "leave" => {
            let exited = MouseExitEvent {
                position: window.mouse_position(),
                pressed_button: None,
                modifiers: Modifiers::default(),
            };
            window.dispatch_event(PlatformInput::MouseExited(exited), cx);
            done()
        }
        // Un glisser en trois temps : `down`, des `pointer` avec `"pressed": true`, puis `up`.
        "down" | "up" => match target(request) {
            Ok(position) => {
                let none = Modifiers::default();
                let event = if op == "down" {
                    PlatformInput::MouseDown(MouseDownEvent {
                        button: MouseButton::Left,
                        position,
                        modifiers: none,
                        click_count: 1,
                        first_mouse: false,
                    })
                } else {
                    PlatformInput::MouseUp(MouseUpEvent {
                        button: MouseButton::Left,
                        position,
                        modifiers: none,
                        click_count: 1,
                    })
                };
                window.dispatch_event(event, cx);
                done()
            }
            Err(why) => why,
        },
        "click" => match target(request) {
            Ok(at) => {
                super::pointer::click(
                    window,
                    cx,
                    at,
                    number(request, "count").map_or(1, |count| count as usize),
                    // `"button": "right"` : le clic droit (le menu d'une carte d'Octave).
                    // `back`, `forward` : ceux de côté d'une souris (le retour).
                    match text(request, "button") {
                        Some("right") => MouseButton::Right,
                        Some("back") => MouseButton::Navigate(gpui::NavigationDirection::Back),
                        Some("forward") => MouseButton::Navigate(gpui::NavigationDirection::Forward),
                        _ => MouseButton::Left,
                    },
                );
                done()
            }
            Err(why) => why,
        },
        "wheel" => match target(request) {
            Ok(at) => {
                let delta = (
                    number(request, "dx").unwrap_or(0.0),
                    number(request, "dy").unwrap_or(0.0),
                );
                let notch = request.get("notch").and_then(Value::as_bool).unwrap_or(false);
                super::pointer::wheel(window, cx, at, delta, notch, text(request, "phase"));
                done()
            }
            Err(why) => why,
        },
        "key" => match text(request, "key") {
            Some(source) => {
                press(window, cx, keystroke(source));
                done()
            }
            None => refused("bad_request"),
        },
        "type" => match text(request, "text") {
            Some(typed) => {
                for ch in typed.chars() {
                    let stroke = Keystroke {
                        modifiers: Modifiers::default(),
                        key: ch.to_string(),
                        key_char: Some(ch.to_string()),
                    };
                    window.dispatch_keystroke(stroke, cx);
                }
                done()
            }
            None => refused("bad_request"),
        },
        "find" => {
            let marks: Vec<Value> = bench::marks(text(request, "name").unwrap_or(""))
                .into_iter()
                .map(|(name, b)| {
                    json!({ "name": name, "x": f32::from(b.origin.x), "y": f32::from(b.origin.y),
                        "width": f32::from(b.size.width), "height": f32::from(b.size.height) })
                })
                .collect();
            json!({ "ok": true, "marks": marks })
        }
        "shot" => match text(request, "path") {
            Some(path) => shot(window, path),
            None => refused("bad_request"),
        },
        "quit" => {
            // La VRAIE porte de sortie (`exit.rs`), pas `cx.quit()` : c'est elle que les bancs éprouvent.
            crate::exit::request(cx);
            done()
        }
        _ => refused("bad_request"),
    }
}
