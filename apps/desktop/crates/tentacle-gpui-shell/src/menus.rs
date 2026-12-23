//! La BARRE DE MENUS de macOS — celle de la coquille de référence
//! (`apps/desktop-cef/src/platform/macos/shell_menu_mac.mm`) : Application (à propos, services,
//! masquer, quitter), Édition, Fenêtre. Mêmes éléments, même ordre, mêmes raccourcis ; les textes
//! viennent des locales (`desktopShell:menu.*`).
//!
//! Les commandes d'ÉDITION sont les actions du champ de saisie (`gpui_base::input`) : GPUI les
//! remet à l'élément qui a le focus, et grise l'élément du menu quand rien ne peut les recevoir.
use gpui::{App, KeyBinding, Menu, MenuItem, OsAction, SystemMenuType, Window, actions};
use gpui_base::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use tentacle_gpui_kit::{i18n, route};

/// Le nom de l'app dans ses menus.
const APP_NAME: &str = "Tentacle TV";

actions!(
    tentacle,
    [
        About,
        Hide,
        HideOthers,
        ShowAll,
        Quit,
        Minimize,
        Zoom,
        ToggleFullscreen,
        CloseWindow,
        OpenSearch,
        DismissMenu,
        GoBack,
        GoForward
    ]
);

/// Le geste sur la fenêtre active (aucune : rien). DIFFÉRÉ : déclenché par un raccourci, il arrive
/// PENDANT la mise à jour de cette fenêtre, qui ne se prête pas une seconde fois (GPUI rendrait
/// « fenêtre introuvable », et le geste serait perdu en silence).
fn on_window(cx: &mut App, gesture: impl FnOnce(&mut Window) + 'static) {
    cx.defer(move |cx| {
        if let Some(window) = cx.active_window() {
            let _ = window.update(cx, |_, window, _| gesture(window));
        }
    });
}

/// Les touches du plein écran EN PLUS de `ctrl-cmd-f` (celle de macOS, liée partout). Linux : F11 —
/// KWin ne lie d'office aucune touche au plein écran, et une fenêtre en plein écran n'y a plus de barre
/// de titre : sans F11, la page retrouvée en plein écran à la sortie du lecteur n'offrait aucune
/// sortie (retour de Damien, 03/12). macOS et Windows : rien de plus, inchangés.
const fn extra_fullscreen_keys() -> &'static [&'static str] {
    if cfg!(target_os = "linux") { &["f11"] } else { &[] }
}

/// Les touches de « Quitter » EN PLUS de `cmd-q`. Linux : Ctrl+Q, la touche des apps du bureau (GNOME,
/// KDE) — l'app n'y a pas de barre de menus, et GPUI y lit `cmd-q` Super+Q, que Plasma prend pour son
/// sélecteur d'activités : « Quitter » n'avait sinon aucune touche (relevé du banc X11, 06/12). macOS et
/// Windows : rien de plus, inchangés.
const fn extra_quit_keys() -> &'static [&'static str] {
    if cfg!(target_os = "linux") { &["ctrl-q"] } else { &[] }
}

/// Revenir, avancer : ⌘[ et ⌘] sur un Mac ; Alt + ← et → ailleurs, la touche des navigateurs.
const fn back_keys() -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        &["cmd-["]
    } else {
        &["alt-left"]
    }
}

const fn forward_keys() -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        &["cmd-]"]
    } else {
        &["alt-right"]
    }
}

fn named(key: &str) -> String {
    i18n::tr_with(key, &[("name", APP_NAME.to_owned())])
}

/// Les menus dans la langue courante (à reposer quand elle change).
pub fn set_menus(cx: &mut App) {
    let t = i18n::tr;
    cx.set_menus([
        Menu::new(APP_NAME).items([
            MenuItem::action(named("desktopShell:menu.about"), About),
            MenuItem::separator(),
            MenuItem::os_submenu(t("desktopShell:menu.services"), SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action(named("desktopShell:menu.hide"), Hide),
            MenuItem::action(t("desktopShell:menu.hideOthers"), HideOthers),
            MenuItem::action(t("desktopShell:menu.showAll"), ShowAll),
            MenuItem::separator(),
            MenuItem::action(named("desktopShell:menu.quit"), Quit),
        ]),
        Menu::new(t("desktopShell:menu.edit")).items([
            MenuItem::os_action(t("desktopShell:menu.undo"), Undo, OsAction::Undo),
            MenuItem::os_action(t("desktopShell:menu.redo"), Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action(t("desktopShell:menu.cut"), Cut, OsAction::Cut),
            MenuItem::os_action(t("desktopShell:menu.copy"), Copy, OsAction::Copy),
            MenuItem::os_action(t("desktopShell:menu.paste"), Paste, OsAction::Paste),
            MenuItem::os_action(t("desktopShell:menu.selectAll"), SelectAll, OsAction::SelectAll),
        ]),
        Menu::new(t("desktopShell:menu.window")).items([
            MenuItem::action(t("desktopShell:menu.minimize"), Minimize),
            MenuItem::action(t("desktopShell:menu.zoom"), Zoom),
            MenuItem::separator(),
            MenuItem::action(t("desktopShell:menu.fullscreen"), ToggleFullscreen),
        ]),
    ]);
}

/// Pose les gestes de l'app, leurs raccourcis (ceux de macOS) et la barre de menus.
pub(crate) fn install(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| crate::exit::request(cx));
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &About, cx| route::navigate("/about", cx));
    cx.on_action(|_: &Minimize, cx| on_window(cx, |window| window.minimize_window()));
    cx.on_action(|_: &Zoom, cx| on_window(cx, |window| window.zoom_window()));
    cx.on_action(|_: &ToggleFullscreen, cx| on_window(cx, |window| window.toggle_fullscreen()));
    // Linux : la seule fenêtre ordinaire est la principale — la fermer, c'est quitter (`exit.rs`).
    cx.on_action(|_: &CloseWindow, cx| {
        if cfg!(target_os = "linux") {
            crate::exit::request(cx);
        } else {
            on_window(cx, |window| window.remove_window());
        }
    });
    // ⌘K : la recherche (`SearchLauncher`). Échap : le menu ouvert de la barre se referme ; sans
    // menu, la touche continue sa route (une modale, le lecteur, un champ la prennent).
    cx.on_action(|_: &OpenSearch, cx| crate::nav_menu::open_search(cx));
    cx.on_action(|_: &DismissMenu, cx| {
        if !crate::nav_menu::dismiss(cx) {
            cx.propagate();
        }
    });
    cx.on_action(|_: &GoBack, cx| {
        if !crate::comeback::go_back(cx) {
            cx.propagate();
        }
    });
    cx.on_action(|_: &GoForward, cx| {
        if !crate::comeback::go_forward(cx) {
            cx.propagate();
        }
    });
    cx.bind_keys(back_keys().iter().map(|key| KeyBinding::new(key, GoBack, None)));
    cx.bind_keys(forward_keys().iter().map(|key| KeyBinding::new(key, GoForward, None)));
    cx.bind_keys([
        // ⌘K sur un Mac, Ctrl+K ailleurs (`cmd-k` y serait Win+K, « Caster » de Windows).
        KeyBinding::new(tentacle_gpui_kit::keys::SEARCH_BINDING, OpenSearch, None),
        KeyBinding::new("escape", DismissMenu, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("ctrl-cmd-f", ToggleFullscreen, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
    ]);
    // Sur toute page comme dans le lecteur : un raccourci passe AVANT les touches de la page.
    cx.bind_keys(
        extra_fullscreen_keys()
            .iter()
            .map(|key| KeyBinding::new(key, ToggleFullscreen, None)),
    );
    cx.bind_keys(extra_quit_keys().iter().map(|key| KeyBinding::new(key, Quit, None)));
    set_menus(cx);
}

#[cfg(test)]
mod tests {
    use super::{back_keys, extra_fullscreen_keys, extra_quit_keys, forward_keys};

    #[test]
    fn the_way_back_and_forth_are_keys_gpui_can_read() {
        for key in back_keys().iter().chain(forward_keys()) {
            assert!(gpui::Keystroke::parse(key).is_ok(), "{key}");
        }
    }

    #[test]
    fn ctrl_q_quits_on_linux_and_nowhere_else() {
        let keys = extra_quit_keys();
        assert_eq!(keys.contains(&"ctrl-q"), cfg!(target_os = "linux"));
        assert_eq!(
            keys.is_empty(),
            !cfg!(target_os = "linux"),
            "macOS et Windows : inchangés"
        );
        for key in keys {
            assert!(gpui::Keystroke::parse(key).is_ok(), "{key}");
        }
    }

    #[test]
    fn f11_toggles_fullscreen_on_linux_and_nowhere_else() {
        let keys = extra_fullscreen_keys();
        assert_eq!(keys.contains(&"f11"), cfg!(target_os = "linux"));
        assert_eq!(
            keys.is_empty(),
            !cfg!(target_os = "linux"),
            "macOS et Windows : inchangés"
        );
        // Chaque touche est une frappe que GPUI sait lire (`KeyBinding::new` paniquerait au lancement).
        for key in keys {
            assert!(gpui::Keystroke::parse(key).is_ok(), "{key}");
        }
    }
}
