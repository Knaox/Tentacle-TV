//! « À propos » et « Crédits & Licences » (`About.tsx`, `Credits.tsx`) : deux pages de la
//! coquille, colonne de 672 centrée. La version est celle du bureau (`versions.json` → `desktop`,
//! lue à la compilation comme la coquille).
mod about;
mod credits;
mod guide;
mod guide_status;
mod guide_steps;
mod licenses;

use gpui::{App, AppContext, ClickEvent, ElementId, ParentElement, Pixels, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon};

use crate::text::tracked_line;

pub const APP_VERSION: &str = env!("TENTACLE_DESKTOP_VERSION");

pub fn register(cx: &mut App) {
    route::register(cx, "/about", |_, _, _, cx| cx.new(|_| about::AboutPage).into());
    route::register(cx, "/credits", |_, _, _, cx| cx.new(|_| credits::CreditsPage).into());
    route::register(cx, "/help/trailers", |_, _, _, cx| cx.new(guide::GuidePage::new).into());
}

/// L'année de l'horloge de l'appareil (le pied « Tentacle TV 1.50.0 — 2026 »).
fn current_year() -> i64 {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() / 86_400) as i64;
    // Jours depuis 1970 → année civile (algorithme de Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + i64::from(month <= 2)
}

/// La colonne de la page (`mx-auto max-w-2xl px-6 pb-16`), `top` de marge sous la barre.
fn column(top: Pixels) -> gpui::Div {
    div()
        .w_full()
        .max_w(px(672.0))
        .mx_auto()
        .px(px(24.0))
        .pt(theme::TOPNAV_HEIGHT + top)
        .pb(px(64.0))
}

/// La page qui défile (la barre de défilement de la coquille), la colonne dedans.
fn frame(id: &'static str, body: gpui::Div, cx: &App) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&tentacle_gpui_kit::page::scroll(cx))
        .child(body)
}

/// Un titre de section (`mt-10 text-heading-2`).
fn heading(text: String, window: &mut Window) -> gpui::Div {
    div().mt(px(40.0)).child(tracked_line(
        text,
        theme::HEADING_2,
        theme::palette().text_primary,
        window,
    ))
}

/// `btn btn-soft pr-3.5` avec le chevron de 16 APRÈS le libellé.
fn soft_link(
    id: impl Into<ElementId>,
    label: String,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let p = theme::palette();
    div()
        .id(id)
        .h(px(40.0))
        .pl(px(18.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_soft)
        .text_size(px(14.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_strong))
        .child(label)
        .child(icon(Icon::CaretRight, px(16.0), p.text_primary))
        .on_click(on_click)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_year_comes_from_the_clock() {
        assert!(super::current_year() >= 2026);
    }
}
