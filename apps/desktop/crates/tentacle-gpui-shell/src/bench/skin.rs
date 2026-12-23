//! Les couleurs, depuis le canal de banc :
//! `{"op":"skin"}` dit où l'on en est ; `"theme"` : un thème prêt (`lagoon`) ou un code (`mue-…`),
//! choisi comme dans les réglages ; `"mode"` : `keep`, `blend`, `take` ; `"film"` : la peau d'un film
//! à l'écran (un code), ou `null` ; `"from"` : celle de l'image à cette adresse. Tout changement se
//! mesure : `{"op":"skinTrace"}`.
use gpui::App;
use serde_json::{Value, json};
use tentacle_gpui_kit::theme::{self, FilmMode, Skin, choice, extract, live, themes};

use super::ops::refused;

fn skin_named(name: &str) -> Option<Skin> {
    let ready = themes::READY.iter().find(|theme| theme.id == name);
    ready.map(|theme| theme.skin).or_else(|| themes::parse(name))
}

fn state() -> Value {
    json!({
        "ok": true,
        "theme": choice::current_code(),
        "mode": live::film_mode().id(),
        "film": live::film().map(themes::code),
        "moving": live::moving(),
        "page": hex(theme::palette().surface_0),
        "key": hex(theme::palette().accent),
    })
}

fn hex(color: gpui::Rgba) -> String {
    let byte = |v: f32| (v * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(color.r), byte(color.g), byte(color.b))
}

pub(super) fn run(request: &Value, cx: &mut App) -> Value {
    crate::skin_trace::start();
    let text = |name: &str| request.get(name).and_then(Value::as_str);
    if let Some(name) = text("theme") {
        let Some(skin) = skin_named(name) else {
            return refused("bad_request");
        };
        choice::choose(skin, cx);
    }
    if let Some(id) = text("mode") {
        let Some(mode) = FilmMode::from_id(id) else {
            return refused("bad_request");
        };
        choice::choose_film_mode(mode, cx);
    }
    match request.get("film") {
        Some(Value::Null) => live::set_film(None, cx),
        Some(Value::String(code)) => match skin_named(code) {
            Some(skin) => live::set_film(Some(skin), cx),
            None => return refused("bad_request"),
        },
        _ => {}
    }
    if let Some(url) = text("from") {
        let task = extract::of(url, cx);
        cx.spawn(async move |cx| {
            let skin = task.await;
            cx.update(|cx| live::set_film(skin, cx));
        })
        .detach();
    }
    state()
}
