//! Ce que la barre du haut OUVRE : ses deux menus (le compte, « Plus »), posés sous leur bouton ;
//! les boutons de la capsule des actions, dont le geste est fourni par une zone (`kit::bar`) ; et
//! les gestes sans vue — ⌘K (la recherche), Échap (referme le menu ouvert).
use gpui::{
    Anchor, AnyElement, AnyWindowHandle, App, Div, Global, IntoElement, MouseDownEvent, Stateful, WeakEntity, Window,
    div, point, prelude::*, px,
};
use tentacle_client::NavBarView;
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::cards::tip;
use tentacle_gpui_kit::components::floating;
use tentacle_gpui_kit::{Icon, route, theme};

use crate::nav_places::{self, place};
use crate::octave_switch::{octave_switch, switch_on};
use crate::parts::icon_button;
use crate::top_nav::TopNav;

/// Ce que la barre ouvre elle-même.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavMenu {
    Account,
    More,
    /// « Personnaliser la barre » (`NavBarEditorPanel`), ouvert depuis « Plus ».
    Editor,
    /// Le menu de la puce « Hors ligne » (`ConnectivityChip`).
    Connectivity,
}

impl NavMenu {
    /// Son nom pour le banc (`state.navMenu`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::More => "more",
            Self::Editor => "editor",
            Self::Connectivity => "connectivity",
        }
    }

    /// Le préfixe des repères de ses lignes.
    pub fn items_prefix(self) -> &'static str {
        match self {
            Self::Account => "nav-account-",
            Self::More => "nav-more-",
            Self::Editor => "nav-editor-",
            Self::Connectivity => "nav-connectivity-",
        }
    }

    /// Le bouton qui l'ouvre (sa place dans `nav_places`).
    pub fn trigger(self) -> &'static str {
        match self {
            Self::Account => "nav-avatar",
            Self::More | Self::Editor => "nav-more",
            Self::Connectivity => "nav-connectivity",
        }
    }
}

/// La barre et sa fenêtre, pour les gestes sans vue (⌘K, Échap).
struct NavHandle {
    nav: WeakEntity<TopNav>,
    window: AnyWindowHandle,
}

impl Global for NavHandle {}

pub fn set_handle(nav: WeakEntity<TopNav>, window: AnyWindowHandle, cx: &mut App) {
    cx.set_global(NavHandle { nav, window });
}

/// Le menu ouvert de la barre, pour le banc.
pub fn open_name(cx: &App) -> Option<&'static str> {
    let nav = cx.try_global::<NavHandle>()?.nav.upgrade()?;
    nav.read(cx).open().map(NavMenu::name)
}

/// Échap : referme le menu ouvert de la barre ; faux s'il n'y en avait pas (la touche continue).
pub fn dismiss(cx: &mut App) -> bool {
    let Some(nav) = cx.try_global::<NavHandle>().map(|handle| handle.nav.clone()) else {
        return false;
    };
    nav.update(cx, |nav, cx| nav.close_menu(cx)).unwrap_or(false)
}

/// ⌘K : la recherche de la page si elle la réclame, sinon la recherche globale, par la zone qui la
/// fournit (sinon sa page, si elle existe) — partout hors du lecteur et d'Octave (`omniboxStore.ts`).
pub fn open_search(cx: &mut App) {
    open_search_from(true, cx);
}

/// `page_first` : ⌘K cède à la recherche d'une page qui la réclame ; « / » ouvre toujours la globale
/// (`omniboxStore.ts`, que la page d'une extension n'écoute pas).
fn open_search_from(page_first: bool, cx: &mut App) {
    let path = route::current(cx).path;
    if path.starts_with("/watch/") || path.starts_with("/octave") {
        return;
    }
    let Some(window) = cx.try_global::<NavHandle>().map(|handle| handle.window) else {
        return;
    };
    // Différé : ⌘K arrive pendant la mise à jour de la fenêtre, qui ne se prête pas deux fois. Une page
    // qui a SA recherche (`SearchField::claims_hotkey`, le hub d'une extension) la prend d'abord.
    cx.defer(move |cx| {
        let _ = window.update(cx, |_, window, cx| {
            if !(page_first && tentacle_gpui_kit::components::focus_page_search(window, cx)) {
                search(window, cx);
            }
        });
    });
}

/// « / » hors d'un champ (`omniboxStore.ts` : `!isTypingTarget`) — écouté par la RACINE : une
/// liaison à prédicat (« !Input ») ne s'évalue pas sur une pile vide et glisse au parent d'un champ
/// focalisé. Dans un champ de saisie (contexte « Input » de gpui-base), la barre oblique reste une lettre.
pub fn slash_opens_search(event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut App) {
    let stroke = &event.keystroke;
    let bare = !stroke.modifiers.platform && !stroke.modifiers.control && !stroke.modifiers.alt;
    let typing = window.context_stack().iter().any(|context| context.contains("Input"));
    if stroke.key == "/" && bare && !typing {
        cx.stop_propagation();
        open_search_from(false, cx);
    }
}

pub fn search(window: &mut Window, cx: &mut App) {
    if !bar::run(BarAction::Search, nav_places::of("nav-search"), window, cx) && route::knows("/search", cx) {
        route::navigate("/search", cx);
    }
}

/// Ce que la zone dit du bouton : panneau ouvert (`--fill-soft`, survol compris) et pastille.
fn marked(button: Stateful<Div>, action: BarAction, cx: &App) -> Stateful<Div> {
    let p = theme::palette();
    let count = bar::badge(action, cx);
    button
        .when(bar::is_open(action, cx), |button| {
            button.bg(p.fill_soft).hover(move |style| style.bg(p.fill_soft))
        })
        .when(count > 0, |button| button.child(crate::parts::badge(count)))
}

/// Le contenu de la capsule des actions : Octave, téléchargements, Watch Together, notifications.
pub fn actions_content(nav: &WeakEntity<TopNav>, cx: &App) -> Div {
    // Hors ligne : ni Watch Together ni la cloche (`TopNav.tsx`), la puce en tête.
    let offline = tentacle_gpui_kit::connectivity::offline(cx);
    let muted = theme::palette().text_secondary;
    // Un geste fourni par une zone, ancré à son bouton.
    let ask = |action: BarAction, name: &'static str| {
        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
            bar::run(action, nav_places::of(name), window, cx);
        }
    };
    // `DownloadsNavButton` : seulement là où la page des transferts existe.
    let bell = if bar::badge(BarAction::Notifications, cx) > 0 {
        Icon::BellFill
    } else {
        Icon::Bell
    };
    let downloads = crate::queue_ring::downloads_button(muted, cx);
    let notifications = tentacle_gpui_kit::cards::shared::feature_available(cx, "community.notifications");
    div()
        .gap(px(2.0))
        .px_1()
        .children(crate::offline_nav::chip(nav, cx))
        // La bascule d'Octave, seulement si la musique est là (`octave` la propose) : rien de
        // musical dans Tentacle sinon (D-15).
        .children(bar::available(BarAction::Octave, cx).then(|| {
            let in_octave = route::current(cx).path.starts_with("/octave");
            // `title` de `OctaveModeSwitch` : la bulle au survol tenu (REC-42).
            let hint = if in_octave {
                "music:mode.exitHint"
            } else {
                "music:mode.enterHint"
            };
            octave_switch(in_octave)
                .tooltip(tip::text(tentacle_gpui_kit::i18n::tr(hint)))
                .child(place("nav-octave"))
                .on_click(|_, window, cx| {
                    switch_on();
                    window.refresh();
                    bar::run(BarAction::Octave, nav_places::of("nav-octave"), window, cx);
                })
        }))
        .children(downloads)
        .when(!offline, |row| {
            // `WatchTogetherButton.tsx` : rien pour un invité de la Famille ni quand l'accès ne permet
            // pas de rejoindre — la zone qui tient le geste le dit (`bar::provide_when`).
            row.when(bar::available(BarAction::WatchTogether, cx), |row| {
                row.child(
                    marked(
                        icon_button("nav-wt", Icon::UsersThree, muted),
                        BarAction::WatchTogether,
                        cx,
                    )
                    .tooltip(tip::text(tentacle_gpui_kit::i18n::tr("watchTogether:title")))
                    .child(place("nav-wt"))
                    .on_click(ask(BarAction::WatchTogether, "nav-wt")),
                )
            })
            // `NotificationBell.tsx` : la cloche PLEINE tant qu'il reste des non lues. Seulement là
            // où le registre du moteur rend les notifications (un serveur) : en direct, aucune (D-25).
            .when(notifications, |row| {
                row.child(
                    marked(icon_button("nav-bell", bell, muted), BarAction::Notifications, cx)
                        .child(place("nav-bell"))
                        .on_click(ask(BarAction::Notifications, "nav-bell")),
                )
            })
        })
}

/// Le menu ouvert, posé sous son bouton : le compte à 8, bord droit aligné (`Dropdown
/// placement="bottom-end"`) ; « Plus » à 14, bord gauche aligné (`FloatingLayer gap={14}`).
pub fn open_menu(
    open: Option<NavMenu>,
    nav: &WeakEntity<TopNav>,
    bar_view: Option<&NavBarView>,
    rows: &tentacle_gpui_kit::focus::MenuFocus,
    cx: &App,
) -> Option<AnyElement> {
    let menu = open?;
    let trigger = nav_places::of(menu.trigger())?;
    let me = nav.clone();
    let close = move |event: &MouseDownEvent, _: &mut Window, cx: &mut App| {
        // Un appui sur le bouton qui l'a ouvert : c'est son clic qui le referme.
        let on_trigger = nav_places::of(menu.trigger()).is_some_and(|place| place.contains(&event.position));
        if !on_trigger {
            me.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        }
    };
    Some(match menu {
        NavMenu::Account => {
            let content = crate::account_menu::account_menu(nav, rows, cx)?;
            let at = point(trigger.right(), trigger.bottom() + px(8.0));
            floating("nav-account-menu", Anchor::TopRight, at, content, close).into_any_element()
        }
        NavMenu::More => {
            let content = crate::more_panel::more_panel(bar_view?, nav, cx);
            let at = point(trigger.left(), trigger.bottom() + px(14.0));
            floating("nav-more-panel", Anchor::TopLeft, at, content, close).into_any_element()
        }
        // `FloatingLayer side="bottom" align="start" gap={14}` : sous « Plus », bord gauche aligné.
        // `FloatingLayer` sous la puce, bord droit aligné.
        NavMenu::Connectivity => {
            let content = crate::offline_nav::popover(nav, cx)?;
            let at = point(trigger.right(), trigger.bottom() + px(8.0));
            floating("nav-connectivity-menu", Anchor::TopRight, at, content, close).into_any_element()
        }
        NavMenu::Editor => {
            let content = crate::bar_editor::panel(bar_view?, nav, cx);
            let at = point(trigger.left(), trigger.bottom() + px(14.0));
            floating("nav-editor-panel", Anchor::TopLeft, at, content, close).into_any_element()
        }
    })
}
