//! LE RETOUR, côté coquille (`kit::comeback` : ce qu'une page en dit) : le bouton, toujours en haut à
//! gauche de la page, qui dit où il mène (« ← Films ») ; et ses cinq gestes — le bouton, Échap, ⌘[
//! (Alt + ← ailleurs), le bouton « précédent » de la souris, le glissé à deux doigts vers la droite.
//!
//! Échap ne revient en arrière que s'il n'a RIEN fermé : un menu, une modale, un panneau, un mode de
//! sélection passent avant (`comeback::escape_spent`).
mod swipe;

use gpui::{
    App, Canvas, DispatchPhase, KeyDownEvent, MouseButton, NavigationDirection, SharedString, Window, canvas, div,
    prelude::*, px,
};
use tentacle_gpui_kit::components::{Titled as _, modal};
use tentacle_gpui_kit::glass::{self, GlassRole, GlassSpec};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::{comeback, i18n, page, theme};

pub(crate) use swipe::swipe_goes_back;

use crate::nav_places::place;

/// Le bouton suit la main de tant, au plus.
const FOLLOW: f32 = 46.0;

/// Le retour est-il possible d'ici ? Une page à colonne, une page d'avant, aucune modale devant.
fn open_way(cx: &App) -> bool {
    route::chrome(cx) == Chrome::Shell && route::can_go_back(cx) && !modal::covers(cx)
}

pub(crate) fn go_back(cx: &mut App) -> bool {
    open_way(cx) && route::back(cx)
}

pub(crate) fn go_forward(cx: &mut App) -> bool {
    route::chrome(cx) == Chrome::Shell && !modal::covers(cx) && route::forward(cx)
}

/// Le bouton est-il montré ? Partout où l'on peut revenir, sauf à l'accueil : c'est là que tout ramène.
pub(crate) fn shown(cx: &App) -> bool {
    route::chrome(cx) == Chrome::Shell && route::can_go_back(cx) && route::current(cx).path != "/"
}

/// Le nom de la page où l'on revient : celui qu'elle s'est donné, celui de la colonne, celui de sa
/// famille ; à défaut, « Retour ».
fn destination(label_of: &dyn Fn(&str) -> Option<SharedString>, cx: &App) -> SharedString {
    let Some((route, visit)) = route::previous(cx) else {
        return i18n::tr("common:back").into();
    };
    comeback::name_of(visit, cx)
        .or_else(|| label_of(&route.path))
        .unwrap_or_else(|| i18n::tr(family_key(&route.path)).into())
}

/// Le nom d'une famille de pages. PUR, testé.
fn family_key(path: &str) -> &'static str {
    let first = path.trim_start_matches('/').split('/').next().unwrap_or_default();
    match first {
        "" => "nav:home",
        "recommendations" => "nav:forYou",
        "watchlist" => "common:myList",
        "favorites" => "nav:myFavorites",
        "library" => "nav:library",
        "search" => "nav:search",
        "settings" => "nav:preferences",
        "admin" => "nav:admin",
        "stats" => "nav:stats",
        "support" => "nav:help",
        "about" => "nav:about",
        "watch-together" => "watchTogether:title",
        "pair-device" => "quickConnect:title",
        "credits" => "nav:credits",
        "downloads" => "nav:downloads",
        "on-device" => "nav:downloads",
        "octave" => "music:mode.enter",
        _ => "common:back",
    }
}

/// Le bouton (`.back`), à la place de la page.
pub(crate) fn button(label_of: &dyn Fn(&str) -> Option<SharedString>, cx: &App) -> Option<impl IntoElement + use<>> {
    if !shown(cx) {
        tentacle_gpui_kit::bench::forget("nav-back");
        return None;
    }
    let p = theme::palette();
    let label = destination(label_of, cx);
    let hint = i18n::tr_with("mue:back.hint", &[("page", label.to_string())]);
    let light = theme::mode() == theme::ThemeMode::Light;
    let drop = gpui::BoxShadow {
        color: theme::hex_alpha(0x000000, if light { 0.25 } else { 0.7 }).into(),
        offset: gpui::point(px(0.0), px(10.0)),
        blur_radius: px(15.0),
        spread_radius: px(-12.0),
        inset: false,
    };
    let inset = page::place().left + px(16.0);
    Some(
        glass::surface("nav-back", GlassSpec::new(GlassRole::Control).radius(21.0))
            .absolute()
            .top(px(14.0))
            .left(inset + px(FOLLOW * swipe::pull()))
            .max_w(px(300.0))
            .h(px(42.0))
            .occlude()
            .child(place("nav-back"))
            .flex()
            .items_center()
            .gap(px(9.0))
            .pl(px(14.0))
            .pr(px(18.0))
            .plate(px(21.0), Grade::Light)
            .shadow(vec![drop])
            .cursor_pointer()
            .group("nav-back")
            // Le jour du survol, SUR la matière.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(21.0))
                    .bg(p.fill_medium)
                    .opacity(0.0)
                    .group_hover("nav-back", |style| style.opacity(1.0)),
            )
            .text_color(p.text_primary)
            .text_size(px(14.5))
            .line_height(px(20.0))
            .font_weight(theme::WEIGHT_650)
            .child(icon(Icon::ArrowLeftBold, px(17.0), p.text_primary))
            .child(div().min_w_0().truncate().child(label))
            .title(hint)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| {
                go_back(cx);
            }),
    )
}

/// Échap, une fois passé partout : s'il n'a rien fermé, il ramène en arrière. Écouté par la RACINE.
pub(crate) fn escape_goes_back(event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let stroke = &event.keystroke;
    let typing = window.context_stack().iter().any(|context| context.contains("Input"));
    if stroke.key != "escape" || stroke.modifiers.modified() || event.is_held || typing || !open_way(cx) {
        comeback::take_escape_spent();
        return;
    }
    // Ce qui OBSERVE la touche (un panneau ouvert) passe après les écouteurs : on décide ensuite.
    cx.defer(|cx| {
        if !comeback::take_escape_spent() {
            go_back(cx);
        }
    });
}

/// Le bouton « précédent » (et « suivant ») de la souris. Écouté par la FENÊTRE, pas par un élément : la
/// colonne, un menu, une carte arrêtent le pointeur (`occlude`), et la racine n'y serait plus survolée.
/// À poser en DERNIER enfant de la racine, avec le glissé.
pub(crate) fn mouse_goes_back() -> Canvas<()> {
    canvas(
        |_, _, _| (),
        |_, (), window, _| {
            window.on_mouse_event(|event: &gpui::MouseDownEvent, phase, _, cx| {
                let MouseButton::Navigate(way) = event.button else {
                    return;
                };
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let went = match way {
                    NavigationDirection::Back => go_back(cx),
                    NavigationDirection::Forward => go_forward(cx),
                };
                if went {
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_of_pages_has_a_name() {
        assert_eq!(
            (family_key("/"), family_key("/library/12")),
            ("nav:home", "nav:library")
        );
        assert_eq!(
            (family_key("/admin/users"), family_key("/inconnue")),
            ("nav:admin", "common:back")
        );
    }
}
