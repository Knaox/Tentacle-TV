//! L'aide et ce qui parle de l'app : « À propos », le générique des crédits, l'aide aux
//! bandes-annonces. La version est celle du bureau (`versions.json` → `desktop`, lue à la compilation).
mod about;
mod about_updates;
mod credits;
mod guide;
mod guide_checks;
mod guide_status;
mod guide_steps;
mod licenses;

use gpui::{App, Pixels, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{page, route, theme};

pub const APP_VERSION: &str = env!("TENTACLE_DESKTOP_VERSION");

pub fn register(cx: &mut App) {
    route::register(cx, "/about", |_, _, _, cx| cx.new(about::AboutPage::new).into());
    route::register(cx, "/credits", |_, _, _, cx| cx.new(credits::CreditsPage::new).into());
    route::register(cx, "/help/trailers", |_, _, _, cx| cx.new(guide::GuidePage::new).into());
}

/// L'année de l'horloge de l'appareil (le pied « Tentacle TV 1.50.0 — 2026 ») — le calendrier du moteur
/// (`text::calendar`), à l'heure de l'appareil (H-10).
fn current_year() -> i64 {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_secs_f64() * 1000.0);
    tentacle_client::civil_time(now_ms, tentacle_gpui_kit::device::tz_offset_minutes()).year
}

/// Une phrase des pages d'aide (15 / 23, secondaire).
fn prose(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .text_size(px(15.0))
        .line_height(px(23.0))
        .text_color(theme::palette().text_secondary)
        .child(text.into())
}

/// Un intertitre dans la page.
fn heading(text: impl Into<SharedString>, width: Pixels) -> gpui::Div {
    div()
        .mt(px(48.0))
        .mb(px(14.0))
        .child(title(text, TitleSize::D3).max_width(width))
}

/// La place du contenu, `most` au plus.
fn room(most: f32, window: &Window) -> Pixels {
    (page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(px(most))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_year_comes_from_the_clock() {
        assert!(super::current_year() >= 2026);
    }
}
