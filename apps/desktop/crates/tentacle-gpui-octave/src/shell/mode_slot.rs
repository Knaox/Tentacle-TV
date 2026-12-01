//! Le cartouche du mode — `shell/OctaveModeSlot.tsx` : la bascule « Mode musique » (allumée : on
//! est dans Octave ; l'éteindre, c'est sortir) et, dessous, « Films et séries », le retour dit en
//! toutes lettres. `rounded-tile bg-octave-hover p-1`, `gap-0.5`.

use std::cell::Cell;
use std::time::Instant;

use gpui::{Div, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, components, device, route, t};

use crate::components::fade;
use crate::theme as oc;

thread_local! {
    /// L'instant où l'on a éteint la bascule (le clic) : son pouce glisse aussitôt, la page change derrière.
    static OFF_AT: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Sortir d'Octave : retour à l'accueil de Tentacle, sans entrée d'historique (`navigate("/", { replace })`).
/// La bascule s'éteint AU CLIC (l'état optimiste de `OctaveModeSwitch`) : le geste se voit avant la page.
pub fn exit(cx: &mut gpui::App) {
    OFF_AT.set(Some(Instant::now()));
    fade::poke(cx);
    route::replace("/", cx);
}

/// Une page d'Octave naît : la bascule est allumée, d'emblée.
pub fn entered() {
    OFF_AT.set(None);
}

/// L'extinction en cours (0 : allumée, 1 : éteinte) — `--duration-base`, `--ease-out`, comme la bascule de la
/// barre ; mouvement réduit : d'un coup. Une image de plus tant qu'elle bouge.
fn off_amount(window: &mut gpui::Window) -> f32 {
    let Some(at) = OFF_AT.get() else { return 0.0 };
    let raw = at.elapsed().as_secs_f32() / theme::DURATION_BASE.as_secs_f32();
    if raw >= 1.0 || device::reduced_motion() {
        return 1.0;
    }
    window.request_animation_frame();
    (theme::ease_out())(raw)
}

/// La piste (`.octave-switch-track` + `::before` à `--accent`) et son pouce blanc à la note d'Octave
/// (`translateX(22px)`, glyphe `--brand-accent-dark`) ; `off` : elle s'éteint (le pouce revient à 2, l'accent
/// s'efface sur `--fill-strong`).
fn switch_track(off: f32) -> Div {
    let p = theme::palette();
    div()
        .relative()
        .flex_none()
        .w(px(50.0))
        .h(px(30.0))
        .rounded_full()
        .bg(fade::mix(p.accent, p.fill_strong, off))
        .border_1()
        .border_color(fade::mix(p.accent, p.border_subtle, off))
        .child(
            div()
                .absolute()
                .top(px(2.0))
                .left(px(22.0 - 20.0 * off))
                .flex()
                .items_center()
                .justify_center()
                .size(px(24.0))
                .rounded_full()
                .bg(theme::hex(0xFFFFFF))
                .shadow(vec![gpui::BoxShadow {
                    // `0 1px 3px rgba(0,0,0,.4)` en dur dans `octaveModeSwitch.css`.
                    color: theme::hex_alpha(0x000000, 0.4).into(),
                    offset: gpui::point(px(0.0), px(1.0)),
                    blur_radius: px(1.5),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .child(icon(Icon::OctaveGlyph, px(18.0), p.brand_accent_dark)),
        )
}

/// Le cartouche, et à sa droite le repère de la première visite.
pub fn mode_slot(window: &mut gpui::Window, cx: &gpui::App) -> Div {
    div()
        .relative()
        .child(slot(off_amount(window)).children(super::offline_row::offline_row(cx)))
        .children(super::first_visit::bubble(cx))
}

fn slot(off: f32) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .rounded(theme::RADIUS_XL)
        .bg(oc.hover)
        .p_1()
        .child(
            div()
                .id("octave-switch")
                .relative()
                .children(bench::probe("octave-switch"))
                .flex()
                .w_full()
                .min_h(px(36.0))
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .rounded(oc::RADIUS_NAV)
                .px_2()
                .py(px(2.0))
                .cursor_pointer()
                .hover(move |style| style.bg(oc.selected))
                .tooltip(components::tip(t!("music:mode.exitHint")))
                .child(
                    div()
                        .text_sm()
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_secondary)
                        .child(t!("music:mode.switchLabel")),
                )
                .child(switch_track(off))
                .on_click(|_, _, cx| exit(cx)),
        )
        .child(
            div()
                .id("octave-back-to-films")
                .flex()
                .w_full()
                .min_h(px(36.0))
                .items_center()
                .gap(px(10.0))
                .rounded(oc::RADIUS_NAV)
                .px_2()
                .cursor_pointer()
                .text_sm()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_secondary)
                .hover(move |style| style.bg(oc.selected).text_color(p.text_primary))
                .tooltip(components::tip(t!("octaveShell:backToFilms.hint")))
                .child(icon(Icon::FilmSlate, px(18.0), p.text_secondary))
                .child(div().truncate().child(t!("octaveShell:backToFilms.label")))
                .on_click(|_, _, cx| exit(cx)),
        )
}
