//! Les GARDES de route (celles d'`App.tsx`) : sans session, toute page mène à la connexion ; avec
//! une session, la connexion et l'inscription mènent là où l'on allait (sinon l'accueil). Tant que
//! le moteur n'a pas relu la session du lancement précédent, rien ne bouge.
use gpui::{App, AppContext, Entity, Global, Subscription};
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::session::{self, SessionStatus};

struct Guard {
    _session: Subscription,
    _route: Subscription,
}

struct GuardHandle(#[allow(dead_code)] Entity<Guard>);

impl Global for GuardHandle {}

/// Les pages ouvertes SANS session (`/share/*` : un lien de partage ; `/dev/*` : le banc).
pub fn is_public(path: &str) -> bool {
    matches!(path, "/login" | "/register" | "/setup")
        || path == crate::profiles::PATH
        || path.starts_with("/share/")
        || path.starts_with("/dev/")
}

/// Les pages qui n'ont plus lieu d'être une fois connecté.
fn is_sign_in(path: &str) -> bool {
    matches!(path, "/login" | "/register")
}

/// L'adresse de la connexion depuis une page gardée : elle retient où l'on allait (`?redirect=`),
/// pour une adresse simple (ni requête, ni ancre) autre que l'accueil.
pub fn login_address(from: &Route) -> String {
    if from.path == "/" || !from.query.is_empty() || !from.hash.is_empty() {
        return "/login".to_owned();
    }
    format!("/login?redirect={}", from.path)
}

/// Où mener après la connexion : le `redirect` s'il est une adresse de l'app (`/…`, jamais `//…`).
pub fn after_sign_in(from: &Route) -> String {
    match from.query_value("redirect") {
        Some(target) if target.starts_with('/') && !target.starts_with("//") && !is_sign_in(target) => {
            target.to_owned()
        }
        _ => "/".to_owned(),
    }
}

fn enforce(cx: &mut App) {
    crate::connect::expired::watch(cx);
    let current = route::current(cx);
    let status = session::status(cx);
    // D'où vient la session (relue, ou ouverte ici) : la question de l'ouverture en dépend.
    crate::profiles::launch::track(&status);
    match status {
        SessionStatus::Unknown => {}
        SessionStatus::SignedOut if !is_public(&current.path) => route::replace(login_address(&current), cx),
        SessionStatus::SignedIn(_) if is_sign_in(&current.path) => route::replace(after_sign_in(&current), cx),
        // Une session relue du lancement précédent, ou ouverte ici par une connexion : « Qui
        // regarde ? » se demande (une fois par session).
        SessionStatus::SignedIn(_) => crate::profiles::decide_at_launch(cx),
        _ => {}
    }
}

pub fn install(cx: &mut App) {
    let guard = cx.new(|cx| Guard {
        _session: session::observe(cx, |_, cx| enforce(cx)),
        _route: route::observe(cx, |_, cx| enforce(cx)),
    });
    cx.set_global(GuardHandle(guard));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guarded_page_is_remembered_and_the_home_is_not() {
        assert_eq!(login_address(&Route::parse("/")), "/login");
        assert_eq!(
            login_address(&Route::parse("/settings/appearance")),
            "/login?redirect=/settings/appearance"
        );
        // Une adresse à requête ne se glisse pas dans une autre requête.
        assert_eq!(login_address(&Route::parse("/search?q=a")), "/login");
    }

    #[test]
    fn the_redirect_is_an_address_of_the_app_only() {
        assert_eq!(after_sign_in(&Route::parse("/login?redirect=/watchlist")), "/watchlist");
        assert_eq!(after_sign_in(&Route::parse("/login?redirect=//ailleurs.example")), "/");
        assert_eq!(after_sign_in(&Route::parse("/login?redirect=/login")), "/");
        assert_eq!(after_sign_in(&Route::parse("/login")), "/");
    }

    #[test]
    fn the_public_pages_are_a_closed_list() {
        assert!(is_public("/login") && is_public("/register") && is_public("/share/abc"));
        assert!(!is_public("/") && !is_public("/settings/profile") && !is_public("/loginx"));
    }
}
