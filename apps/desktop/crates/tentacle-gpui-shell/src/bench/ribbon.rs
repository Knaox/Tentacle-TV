//! Un ruban sur de VRAIES planches, depuis le canal de banc :
//! `{"op":"ribbon","item":<id>,"picture":<adresse>,"sheets":[<adresses>],"columns":10,"rows":10,"count":18}`
//! le montre à la planche `/dev/mue` et lit le film entier (`ribbon::complete`), comme une fiche dont le
//! ruban est à l'écran ; `{"op":"ribbonTrace"}` dit `done`, `ms` et `read` (y avait-il à lire ?).
use std::cell::RefCell;
use std::time::Instant;

use gpui::App;
use serde_json::{Value, json};
use tentacle_gpui_kit::ribbon::{self, Grid, RibbonSource};

use super::ops::refused;

thread_local! {
    static SHOWN: RefCell<Option<RibbonSource>> = const { RefCell::new(None) };
    static TOLD: RefCell<Option<Value>> = const { RefCell::new(None) };
}

/// Le titre que la planche montre à la place de ses exemples.
pub(crate) fn shown() -> Option<RibbonSource> {
    SHOWN.with_borrow(Clone::clone)
}

pub(super) fn run(request: &Value, cx: &mut App) -> Value {
    let text = |name: &str| request.get(name).and_then(Value::as_str);
    let number = |name: &str| request.get(name).and_then(Value::as_u64).unwrap_or(0) as u32;
    let Some(item) = text("item") else {
        return refused("bad_request");
    };
    let source = RibbonSource::new(item, text("picture"));
    SHOWN.set(Some(source.clone()));
    TOLD.set(None);
    let sheets: Vec<String> = request
        .get("sheets")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    if !sheets.is_empty() {
        let grid = Grid {
            columns: number("columns"),
            rows: number("rows"),
            count: number("count"),
        };
        let start = Instant::now();
        let reading = ribbon::complete(&source, sheets, grid, cx);
        cx.spawn(async move |_| {
            let read = reading.await;
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            TOLD.set(Some(json!({ "ok": true, "done": true, "read": read, "ms": ms })));
        })
        .detach();
    }
    cx.refresh_windows();
    json!({ "ok": true })
}

pub(super) fn report() -> Value {
    TOLD.with_borrow(Clone::clone)
        .unwrap_or_else(|| json!({ "ok": true, "done": false }))
}
