//! Le HAUT de la colonne : la place des feux de macOS et le repli, la marque, la bascule Vidéo / Octave,
//! la recherche. Et la plaque qui porte le tout.
use gpui::{App, BoxShadow, Div, MouseButton, Stateful, WeakEntity, Window, div, point, prelude::*, px};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::{Titled as _, tip};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::icons::{Icon, icon, logo};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{connectivity, i18n, route};

use super::row::height;
use super::state::dense;
use super::{Column, toggle_thin};
use crate::nav_places::{self, place};

/// Les coins de la colonne.
const RADIUS: f32 = 22.0;

/// La plaque (`.spine`) : le verre natif quand il est allumé, à la teinte du THÈME ; ailleurs la même
/// matière, calculée (`paint::frost`) — le violet reste, le film passe au travers.
pub(super) fn slab() -> GlassSurface {
    let p = theme::palette();
    let light = theme::mode() == ThemeMode::Light;
    let drop = BoxShadow {
        color: theme::hex_alpha(0x000000, if light { 0.22 } else { 0.6 }).into(),
        offset: point(px(0.0), px(18.0)),
        blur_radius: px(25.0),
        spread_radius: px(-18.0),
        inset: false,
    };
    glass::surface("nav-column", GlassSpec::bar().radius(RADIUS))
        .relative()
        // Elle arrête le pointeur : cliquer entre deux lignes n'atteint pas la page dessous.
        .occlude()
        .easing_plate(px(RADIUS), Grade::Light)
        .shadow(vec![drop])
        .text_color(p.text_primary)
}

pub(super) fn head(me: &WeakEntity<Column>, thin: bool, window: &Window, cx: &App) -> Div {
    let offline = connectivity::offline(cx);
    let head = div()
        .flex()
        .flex_col()
        .flex_none()
        .children(lights(thin, window))
        .child(brand(thin, window))
        .children(mode(thin, cx));
    // Hors ligne, rien à chercher sur le serveur : la puce à la place.
    if offline {
        head.children(crate::offline_nav::chip(me, thin, cx))
    } else {
        // Une zone qui met sa liste dans la colonne y met sa propre recherche (Octave) ; ⌘K cherche toujours partout.
        let path = route::current(cx).path;
        let own = tentacle_gpui_kit::column::sections(&path, cx).is_some();
        head.children((!own).then(|| search(thin)))
    }
}

/// Les feux de macOS sont-ils dans la colonne ? Ailleurs, et en plein écran, leur rangée n'existe pas.
fn has_lights(window: &Window) -> bool {
    cfg!(target_os = "macos") && !window.is_fullscreen()
}

/// Le bouton qui replie et déplie la colonne.
fn collapse(thin: bool) -> Stateful<Div> {
    let p = theme::palette();
    let label = i18n::tr(if thin {
        "mue:column.expand"
    } else {
        "mue:column.collapse"
    });
    div()
        // Deux états, deux identités : l'infobulle du premier s'en va avec lui.
        .id(if thin { "nav-expand" } else { "nav-collapse" })
        .tab_index(0)
        .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
        .relative()
        .child(place("nav-collapse"))
        .size(px(26.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_subtle))
        .child(icon(Icon::Rows, px(18.0), p.text_tertiary))
        .title(label)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(|_, _, cx| toggle_thin(cx))
}

/// La rangée des feux : leur place, tenue à la poignée de la fenêtre ; le repli au bout. Sans feux, le
/// repli va au bout de la marque (`brand`).
fn lights(thin: bool, window: &Window) -> Option<Div> {
    let mac = has_lights(window);
    let grip = div().on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move());
    if thin {
        // Les feux tiennent tout juste dans la largeur repliée : le repli passe dessous.
        let rows = div().flex().flex_col().items_center().gap(px(4.0)).pb(px(6.0));
        return Some(
            rows.when(mac, |rows| rows.child(grip.w_full().h(px(20.0))))
                .child(collapse(thin)),
        );
    }
    mac.then(|| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(26.0))
            .mb(px(6.0))
            .child(grip.flex_1().h_full())
            .child(collapse(thin))
    })
}

/// La marque (`.mark`) : la mascotte de 32 et le nom, en Bricolage large.
fn brand(thin: bool, window: &Window) -> Div {
    let p = theme::palette();
    let brand = div()
        .id("nav-brand")
        .relative()
        .child(place("nav-brand"))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(9.0))
        .h(px(32.0))
        .cursor_pointer()
        .hover(|style| style.opacity(0.85))
        .child(logo(px(32.0)))
        .on_click(|_, _, cx| route::navigate("/", cx));
    if thin {
        return div()
            .mb(px(10.0))
            .child(brand.justify_center().tooltip(tip(i18n::tr("nav:brandHome"))));
    }
    let brand = brand.px(px(8.0)).child(
        div()
            .flex()
            .font_family(theme::FONT_DISPLAY)
            .text_size(px(19.0))
            .line_height(px(24.0))
            .font_weight(theme::WEIGHT_BOLD)
            .child("Tentacle")
            .child(
                div()
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child("\u{a0}TV"),
            ),
    );
    div()
        .flex()
        .items_center()
        .justify_between()
        .mb(px(10.0))
        .child(brand)
        .when(!has_lights(window), |row| row.child(collapse(thin)))
}

/// La bascule (`.mode`) : seulement si la musique est là (`octave` la propose) — rien de musical dans
/// Tentacle sinon (D-15).
fn mode(thin: bool, cx: &App) -> Option<Div> {
    if !bar::available(BarAction::Octave, cx) {
        return None;
    }
    let p = theme::palette();
    let in_octave = route::current(cx).path.starts_with("/octave");
    let light = theme::mode() == ThemeMode::Light;
    // La moitié choisie prend le jour par le haut (`inset 0 .5px 0`).
    let rim = BoxShadow {
        color: theme::hex_alpha(0xFFFFFF, 0.25).into(),
        offset: point(px(0.0), px(0.5)),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: true,
    };
    let side = |id: &'static str, glyph: Icon, label: String, hint: &str, on: bool| {
        let ink = if on { p.text_primary } else { p.text_secondary };
        div()
            .id(id)
            .tab_index(0)
            .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
            .relative()
            .child(place(id))
            .h(px(if dense() { 28.0 } else { 34.0 }))
            .flex()
            // Deux moitiés égales, quel que soit le mot.
            .map(|side| {
                if thin {
                    side.flex_none()
                } else {
                    side.flex_1().min_w_0().w_0()
                }
            })
            .items_center()
            .justify_center()
            .gap(px(7.0))
            .rounded(px(10.0))
            .cursor_pointer()
            .text_size(px(13.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(ink)
            .when(on, |side| side.bg(p.fill_medium).shadow(vec![rim.clone()]))
            .when(!on, |side| side.hover(move |style| style.text_color(p.text_primary)))
            .child(icon(glyph, px(17.0), ink))
            .when(!thin, |side| side.child(label))
            .tooltip(tip(i18n::tr(hint)))
    };
    let video = side(
        "nav-video",
        Icon::FilmSlateFill,
        i18n::tr("mue:column.video"),
        "music:mode.exitHint",
        !in_octave,
    )
    .on_click(|_, _, cx| {
        if route::current(cx).path.starts_with("/octave") {
            route::navigate("/", cx);
        }
    });
    let octave = side(
        "nav-octave",
        Icon::MusicNotesFill,
        i18n::tr("music:mode.enter"),
        "music:mode.enterHint",
        in_octave,
    )
    .on_click(|_, window, cx| {
        if !route::current(cx).path.starts_with("/octave") {
            bar::run(BarAction::Octave, nav_places::of("nav-octave"), window, cx);
        }
    });
    Some(
        div()
            .flex()
            .when(thin, |mode| mode.flex_col())
            .gap(px(3.0))
            .p(px(3.0))
            .mb(px(if dense() { 6.0 } else { 10.0 }))
            .rounded(px(13.0))
            .bg(if light {
                p.fill_soft
            } else {
                theme::hex_alpha(0x000000, 0.2)
            })
            .child(video)
            .child(octave),
    )
}

/// La recherche (`.nav.find`) : ⌘K au bout.
fn search(thin: bool) -> Stateful<Div> {
    let p = theme::palette();
    let label = i18n::tr("nav:search");
    let line = div()
        .id("nav-search")
        .tab_index(0)
        .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
        .relative()
        .child(place("nav-search"))
        .w_full()
        .h(px(height()))
        .mb(px(if dense() { 4.0 } else { 8.0 }))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(11.0))
        .rounded(px(11.0))
        .bg(p.fill_subtle)
        .text_color(p.text_secondary)
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_medium).text_color(p.text_primary))
        .on_click(|_, window, cx| crate::nav_menu::search(window, cx));
    let line = route::aimed(line, "/search");
    let glyph = icon(Icon::MagnifyingGlass, px(19.0), p.text_secondary);
    if thin {
        return line.justify_center().child(glyph).tooltip(tip(label));
    }
    line.px(px(10.0))
        .child(glyph)
        .child(div().flex_1().min_w_0().truncate().child(label))
        .child(
            div()
                .flex_none()
                .text_size(px(12.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .child(tentacle_gpui_kit::keys::search_shortcut()),
        )
}
