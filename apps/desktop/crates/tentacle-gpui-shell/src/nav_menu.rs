//! Ce que la colonne OUVRE : le menu du compte, l'éditeur, le menu de la puce « Hors ligne », à droite de
//! leur ligne ; et les gestes sans vue — ⌘K (la recherche), Échap (referme le menu ouvert).
use gpui::{
    Anchor, AnyElement, AnyWindowHandle, App, Entity, Global, IntoElement, MouseDownEvent, WeakEntity, Window, point,
    px,
};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::floating;
use tentacle_gpui_kit::{page, route, theme};

use crate::bar_editor::Editor;
use crate::column::Column;
use crate::nav_places;

/// Ce que la barre ouvre elle-même.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavMenu {
    Account,
    /// « Personnaliser la colonne ».
    Editor,
    /// Le menu de la puce « Hors ligne » (`ConnectivityChip`).
    Connectivity,
}

impl NavMenu {
    /// Son nom pour le banc (`state.navMenu`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Editor => "editor",
            Self::Connectivity => "connectivity",
        }
    }

    /// Le préfixe des repères de ses lignes.
    pub fn items_prefix(self) -> &'static str {
        match self {
            Self::Account => "nav-account-",
            Self::Editor => "nav-editor-",
            Self::Connectivity => "nav-connectivity-",
        }
    }

    /// L'identifiant de son panneau.
    fn panel(self) -> &'static str {
        match self {
            Self::Account => "nav-account-menu",
            Self::Editor => "nav-editor-panel",
            Self::Connectivity => "nav-connectivity-menu",
        }
    }

    /// Le bouton qui l'ouvre (sa place dans `nav_places`).
    pub fn trigger(self) -> &'static str {
        match self {
            Self::Account => "nav-avatar",
            Self::Editor => "nav-customize",
            Self::Connectivity => "nav-connectivity",
        }
    }
}

/// La barre et sa fenêtre, pour les gestes sans vue (⌘K, Échap).
struct NavHandle {
    nav: WeakEntity<Column>,
    window: AnyWindowHandle,
}

impl Global for NavHandle {}

pub fn set_handle(nav: WeakEntity<Column>, window: AnyWindowHandle, cx: &mut App) {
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
    nav.update(cx, |nav, cx| nav.dismiss(cx)).unwrap_or(false)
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

/// L'écart entre la colonne et ce qu'elle ouvre.
const GAP: f32 = 14.0;
/// Le bas du menu du compte, contre le bas de la fenêtre (`.pop`).
const BOTTOM: f32 = 12.0;

/// Le menu ouvert, à DROITE de sa ligne et dans la fenêtre : depuis le pied, il monte (son bas à la
/// hauteur de la ligne) ; depuis le reste, il descend (son haut à la hauteur de la ligne).
pub fn open_menu(
    open: Option<NavMenu>,
    nav: &WeakEntity<Column>,
    editor: &Entity<Editor>,
    rows: &tentacle_gpui_kit::focus::MenuFocus,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    let menu = open?;
    // « Personnaliser », par le clic droit : colonne repliée, ou sans bibliothèque, son bouton n'y est pas.
    let trigger = nav_places::of(menu.trigger()).or_else(|| nav_places::of("nav-collapse"))?;
    let me = nav.clone();
    let close = move |event: &MouseDownEvent, _: &mut Window, cx: &mut App| {
        // Un appui sur le bouton qui l'a ouvert : c'est son clic qui le referme.
        let on_trigger = nav_places::of(menu.trigger()).is_some_and(|place| place.contains(&event.position));
        if !on_trigger {
            me.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        }
    };
    // Posé sur la page, il prend SES couleurs, pas celles de la colonne qui le construit.
    let content = theme::in_scope(theme::Scope::Page, || {
        Some(match menu {
            NavMenu::Account => crate::account_menu::account_menu(nav, rows, window, cx)?.into_any_element(),
            NavMenu::Connectivity => crate::offline_nav::popover(nav, cx)?.into_any_element(),
            NavMenu::Editor => editor.clone().into_any_element(),
        })
    })?;
    let left = page::place().left + px(GAP - page::COLUMN_INSET + 6.0);
    let bottom = window.viewport_size().height - px(BOTTOM);
    let (corner, at) = match menu {
        NavMenu::Account => (Anchor::BottomLeft, point(left, bottom)),
        NavMenu::Connectivity => (Anchor::TopLeft, point(left, trigger.top())),
        NavMenu::Editor => (Anchor::TopLeft, point(left, editor.read(cx).top(trigger.top(), bottom))),
    };
    Some(floating(menu.panel(), corner, at, content, close).into_any_element())
}
