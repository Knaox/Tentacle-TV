//! La barre latérale d'Octave — `shell/OctaveSidebar.tsx` : la marque (signée Tentacle) et ‹ ›,
//! le cartouche du mode (la bascule et « Films et séries »), les cinq destinations, vos playlists,
//! et en pied les réglages d'Octave. Un RAIL posé sur l'encre, sans dalle ni bordure ; l'entrée
//! active est une pastille NEUTRE, son icône PLEINE à la teinte franche.

use gpui::{AnyElement, App, Div, SharedString, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{components, route, t};

use super::mode_slot;
use crate::components::artwork::Artwork;
use crate::components::collection_menu;
use crate::components::collection_subject::Subject;
use crate::components::fade;
use crate::data::models::Playlist;
use crate::paths;
use crate::theme as oc;

/// Les cinq destinations (`OCTAVE_DESTINATIONS`) : nom (`modeScope`), adresse, clé, icône au trait, icône pleine.
const DESTINATIONS: [(&str, &str, &str, Icon, Icon); 5] = [
    ("home", paths::HOME, "music:nav.home", Icon::House, Icon::HouseFill),
    (
        "search",
        paths::SEARCH,
        "music:nav.search",
        Icon::MagnifyingGlass,
        Icon::MagnifyingGlassFill,
    ),
    (
        "library",
        paths::LIBRARY,
        "music:nav.library",
        Icon::Books,
        Icon::BooksFill,
    ),
    ("liked", paths::LIKED, "music:nav.liked", Icon::Heart, Icon::HeartFill),
    (
        "playlists",
        paths::PLAYLISTS,
        "music:nav.playlists",
        Icon::Playlist,
        Icon::PlaylistFill,
    ),
];

/// L'adresse courante désigne-t-elle cette destination (`NavLink end` pour l'accueil) ?
pub(super) fn active(path: &str, to: &str) -> bool {
    if to == paths::HOME {
        return path == to;
    }
    path == to || path.starts_with(&format!("{to}/"))
}

/// Une entrée du rail : `h-10 gap-3 rounded-[10px] px-3 text-sm font-medium`, survol `--oc-hover`.
pub(super) fn nav_link(
    id: SharedString,
    current: bool,
    rest: gpui::Rgba,
    window: &mut gpui::Window,
    cx: &App,
) -> Stateful<Div> {
    let oc = oc::palette();
    let p = oc.base;
    // `transition-colors duration-150` : le voile et l'encre du texte se fondent au survol.
    let reveal = fade::amount(&id, window, cx);
    let key = id.clone();
    let link = div()
        .id(id)
        .on_hover(move |hovered, _, cx| fade::hovered(&key, *hovered, cx))
        .flex()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .cursor_pointer()
        .text_sm()
        .font_weight(WEIGHT_MEDIUM);
    if current {
        // `aria-current="page"` : la pastille neutre, le texte primaire, en semi-gras.
        link.bg(oc.selected)
            .text_color(p.text_primary)
            .font_weight(WEIGHT_SEMIBOLD)
    } else {
        link.bg(fade::over(oc.hover, reveal))
            .text_color(fade::mix(rest, p.text_primary, reveal))
    }
}

/// ‹ › : page précédente, page suivante (`HistoryButtons`).
fn history_buttons(cx: &App) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    let chip = |id: &'static str, glyph: Icon, enabled: bool, tip: String| {
        let base = div()
            .id(id)
            .flex()
            .size_8()
            .items_center()
            .justify_center()
            .rounded_full()
            .child(icon(glyph, px(20.0), p.text_secondary))
            .tooltip(components::tip(tip));
        if enabled {
            base.cursor_pointer().hover(move |style| style.bg(oc.hover))
        } else {
            base.opacity(0.35)
        }
    };
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            chip(
                "octave-back",
                Icon::CaretLeft,
                route::can_go_back(cx),
                t!("music:shell.back"),
            )
            .on_click(|_, _, cx| {
                route::back(cx);
            }),
        )
        .child(
            chip(
                "octave-forward",
                Icon::CaretRight,
                route::can_go_forward(cx),
                t!("music:shell.forward"),
            )
            .on_click(|_, _, cx| {
                route::forward(cx);
            }),
        )
}

/// Une playlist du rail (`RailPlaylist`) : sa jaquette 36 px, son nom (`px-2 py-1.5 text-sm`) et — si le menu a de
/// quoi offrir — « … » à droite, révélé au survol (`h-8 w-8`), et le clic droit.
fn rail_playlist(playlist: &Playlist, path: &str, window: &mut gpui::Window, cx: &mut App) -> AnyElement {
    let to = paths::playlist(&playlist.jellyfin_id);
    let current = path == to;
    let cover = playlist.cover_urls().into_iter().next();
    let id = SharedString::from(format!("octave-rail-pl-{}", playlist.jellyfin_id));
    let reveal = fade::amount(&id, window, cx);
    let subject = Subject::Playlist(playlist.clone());
    let menu = collection_menu::collection_menu("rail", &subject, 32.0, Some(reveal), cx);
    let menu_key = menu.is_some().then(|| collection_menu::key_of("rail", &subject));
    let link = nav_link(id, current, oc::palette().base.text_secondary, window, cx)
        .px_2()
        .py_1p5()
        .font_weight(if current {
            WEIGHT_SEMIBOLD
        } else {
            gpui::FontWeight::NORMAL
        })
        .child(
            Artwork::new(
                format!("octave-rail-art-{}", playlist.jellyfin_id),
                cover.as_deref(),
                px(36.0),
            )
            .label(playlist.name.clone())
            .thumb()
            .render(cx),
        )
        .child(div().min_w_0().truncate().child(playlist.name.clone()))
        // `pr-9` : le nom s'arrête avant « … ».
        .when(menu.is_some(), |link| link.pr_9())
        .on_click(move |_, _, cx| route::navigate(to.as_str(), cx));
    crate::components::track_drag::playlist_target(div().relative(), playlist)
        .child(link)
        .children(menu.map(|menu| div().absolute().right_1().top(px(8.0)).child(menu)))
        .when_some(menu_key, |row, key| {
            row.on_mouse_down(gpui::MouseButton::Right, move |_, _, cx| {
                cx.stop_propagation();
                collection_menu::open(key.clone(), cx);
            })
        })
        .into_any_element()
}

/// Le rail entier ; `playlists` : celles du compte (vide tant qu'elles n'ont pas répondu).
pub fn sidebar(playlists: &[Playlist], window: &mut gpui::Window, cx: &mut App) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    let path = route::current(cx).path;
    let mut destinations = Vec::with_capacity(DESTINATIONS.len());
    for (name, to, key, regular, fill) in DESTINATIONS {
        // Hors ligne, le rail n'offre que ce que la musique gardée sert (`modeScope`).
        if !crate::data::scope::offers(name, cx) {
            continue;
        }
        let current = active(&path, to);
        let id = SharedString::from(format!("octave-nav-{key}"));
        // L'icône suit l'encre du lien (`currentColor`) ; la page courante : pleine, à la teinte franche.
        let ink = fade::mix(p.text_secondary, p.text_primary, fade::amount(&id, window, cx));
        let glyph = icon(
            if current { fill } else { regular },
            px(20.0),
            if current { oc.accent } else { ink },
        );
        destinations.push(
            nav_link(id, current, p.text_secondary, window, cx)
                .h_10()
                .px_3()
                .child(glyph)
                .child(t!(key))
                .on_click(move |_, _, cx| route::navigate(to, cx)),
        );
    }
    let rows: Vec<AnyElement> = playlists
        .iter()
        .map(|playlist| rail_playlist(playlist, &path, window, cx))
        .collect();
    let settings_current = active(&path, paths::SETTINGS);
    div()
        .flex()
        .flex_col()
        .h_full()
        .w(oc::SIDEBAR_WIDTH)
        .flex_none()
        .gap_5()
        .px_3()
        .pb_3()
        .pt_4()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .pl_3()
                        .child(super::wordmark::wordmark())
                        .child(history_buttons(cx)),
                )
                .child(mode_slot::mode_slot(window, cx)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .children(destinations)
                .children(super::device_link::device_link(&path, window, cx)),
        )
        .child(
            div()
                .id("octave-rail-playlists")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .pb_1()
                        .pl_3()
                        .pr_1()
                        .child(crate::components::eyebrow(t!("music:nav.yourPlaylists")).py_1())
                        .children(
                            crate::data::scope::current(cx)
                                .writes
                                .then(|| crate::views::import_playlist::rail_entry(cx))
                                .flatten(),
                        ),
                )
                .child(div().flex().flex_col().gap(px(2.0)).children(rows)),
        )
        .child(
            // `-mb-3 gap-2.5 px-3 py-1.5 text-[13px] font-medium text-content-tertiary`.
            nav_link(
                SharedString::from("octave-nav-settings"),
                settings_current,
                p.text_tertiary,
                window,
                cx,
            )
            .mb(px(-12.0))
            .gap(px(10.0))
            .px_3()
            .py_1p5()
            .text_size(px(13.0))
            .child(icon(
                Icon::SlidersHorizontal,
                px(16.0),
                if settings_current { oc.accent } else { p.text_tertiary },
            ))
            .child(t!("octaveShell:settings.nav"))
            .on_click(|_, _, cx| route::navigate(paths::SETTINGS, cx)),
        )
        .children(super::profile::profile_button(window, cx))
}
