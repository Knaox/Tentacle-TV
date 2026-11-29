//! Les GARDES de route : l'adresse où aller À LA PLACE de celle-ci (sans session → la connexion),
//! relues à chaque navigation et quand la session change.
use gpui::App;
use std::rc::Rc;

use super::{Route, Router, current, replace};

/// Pose une garde (dans l'`init` d'une zone). Les gardes sont relues à chaque navigation ET quand
/// la coquille le demande (`apply_guards` : la session vient de changer).
pub fn add_guard(cx: &mut App, guard: impl Fn(&Route, &App) -> Option<Route> + 'static) {
    cx.global_mut::<Router>().guards.push(Rc::new(guard));
}

/// Relit les gardes pour l'adresse courante et REMPLACE celle-ci si l'une redirige (au plus quatre
/// redirections de suite : une boucle de gardes s'arrête). Vrai si l'adresse a changé.
pub fn apply_guards(cx: &mut App) -> bool {
    let mut changed = false;
    for _ in 0..4 {
        let route = current(cx);
        let guards = cx.global::<Router>().guards.clone();
        let Some(target) = guards
            .iter()
            .find_map(|guard| guard(&route, cx))
            .filter(|target| *target != route)
        else {
            break;
        };
        replace(target, cx);
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::{can_go_back, install};

    #[gpui::test]
    fn a_guard_redirects_and_a_loop_of_guards_stops(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            install(cx);
            add_guard(cx, |route, _| (route.path == "/").then(|| Route::parse("/login")));
            assert!(apply_guards(cx));
            assert_eq!(current(cx).path, "/login");
            assert!(!can_go_back(cx), "une redirection remplace : pas d'entrée de plus");
            // Deux gardes qui se renvoient la balle : au plus quatre redirections, puis on s'arrête.
            add_guard(cx, |route, _| (route.path == "/login").then(|| Route::parse("/a")));
            add_guard(cx, |route, _| (route.path == "/a").then(|| Route::parse("/login")));
            apply_guards(cx);
            assert!(["/login", "/a"].contains(&current(cx).path.as_str()));
        });
    }
}
