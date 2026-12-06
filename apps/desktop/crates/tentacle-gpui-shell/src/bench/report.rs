//! Ce que le canal de banc RELIT : l'état de la fenêtre, le calme, les durées de la dernière
//! navigation (`navTimes`, la mesure de l'instantané).
use std::time::{Duration, Instant};

use gpui::{App, AsyncApp, Window};
use serde_json::{Value, json};
use tentacle_gpui_kit::{activity, i18n, images, page, route, theme};

use super::ops::refused;

pub(super) fn state(window: &Window, cx: &App) -> Value {
    let viewport = window.viewport_size();
    json!({
        "ok": true,
        "route": route::current(cx).address(),
        "routes": route::registered(cx),
        "theme": if theme::mode() == theme::ThemeMode::Light { "light" } else { "dark" },
        "lang": i18n::current_lang().code(),
        "inFlight": activity::in_flight(),
        "imagesLoading": images::loading_in_service(cx),
        "transition": page::transition_in_progress(cx),
        "scrollTop": f32::from(page::scroll_top(cx)),
        "window": {
            "width": f32::from(viewport.width),
            "height": f32::from(viewport.height),
            "scale": window.scale_factor(),
            // L'état que GPUI TIENT de la fenêtre (sous Wayland : celui du dernier `configure`).
            "fullscreen": window.is_fullscreen(),
            "maximized": window.is_maximized(),
        },
        "active": window.is_window_active(),
        // Où GPUI croit le pointeur (sa dernière place vue ; `leave` : ce qu'il en reste).
        "pointer": { "x": f32::from(window.mouse_position().x), "y": f32::from(window.mouse_position().y) },
        "modal": tentacle_gpui_kit::components::modal::is_open(cx),
        // Une modale MONTRÉE (une feuille suspendue sous une scène plein cadre ne l'est pas).
        "modalShown": tentacle_gpui_kit::components::modal::covers(cx),
        "navMenu": crate::nav_menu::open_name(cx),
        "pageRenders": crate::page_host::renders(),
        "pagesAlive": crate::page_host::alive(),
        "images": images_of(cx),
        // Les jalons du lancement (ms depuis le début du processus : `launch_clock`, L-7).
        "launch": tentacle_gpui_kit::launch_clock::marks().into_iter().map(|(what, ms)| (what.to_owned(), json!(ms))).collect::<serde_json::Map<_, _>>(),
    })
}

/// Les compteurs du cache des images (la RAM des pages), en Mo.
fn images_of(cx: &App) -> Value {
    let stats = images::stats(cx);
    let mb = |bytes: usize| (bytes as f64 / 1_048_576.0 * 10.0).round() / 10.0;
    json!({
        "entries": stats.entries,
        "decodedMb": mb(stats.decoded_bytes),
        "cpuMb": mb(stats.cpu_bytes),
        "inUseMb": mb(stats.in_use_bytes),
        "encodedMb": mb(stats.encoded_bytes),
        "loads": stats.loads,
        "imgLoads": stats.img_loads,
        "evictions": stats.evictions,
    })
}

fn calm(cx: &App) -> bool {
    activity::in_flight() == 0 && images::loading_in_service(cx) == 0 && !page::transition_in_progress(cx)
}

/// Attend que la page soit AU CALME (ni demande, ni image, ni transition) 300 ms de suite.
pub(super) async fn wait_calm(cx: &mut AsyncApp, limit: Duration) -> Value {
    let started = Instant::now();
    let mut quiet_since: Option<Instant> = None;
    loop {
        if cx.update(|cx| calm(cx)) {
            let since = *quiet_since.get_or_insert_with(Instant::now);
            if since.elapsed() >= Duration::from_millis(300) {
                return json!({ "ok": true, "ms": started.elapsed().as_millis() as u64 });
            }
        } else {
            quiet_since = None;
        }
        if started.elapsed() >= limit {
            return refused("timeout");
        }
        cx.background_executor().timer(Duration::from_millis(50)).await;
    }
}

/// Les durées de la dernière navigation (`nav_clock`), depuis l'appui qui l'a causée.
pub(super) fn nav_times(cx: &App) -> Value {
    let marks = page::arrival_marks(cx);
    let mut answer = crate::nav_clock::report(&crate::nav_clock::snapshot(), marks);
    answer["ok"] = json!(true);
    answer
}
