//! LE PREMIER ÉCRAN RÉEL, décidé AVANT la plongée : jamais une page qu'une autre va remplacer — l'accueil avant « Qui
//! regarde ? », avant la connexion, avant l'app hors ligne. Sinon l'écran du poulpe s'allumerait sur ce que l'on
//! verrait disparaître. Le jumeau de `mobileBootArrival` et `bootIntroOutcome` ; l'attente est bornée par l'horloge.
use gpui::App;
use tentacle_gpui_kit::session::{self, SessionStatus};
use tentacle_gpui_kit::{connectivity, first_screen, route};

/// Les pages qui disent ELLES-MÊMES quand elles sont montrées d'un bloc ; toute autre l'est dès qu'elle est là.
const SELF_REPORTING: [&str; 2] = ["/", "/who-is-watching"];

/// Ce que l'app sait d'elle-même à cet instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scene<'a> {
    path: &'a str,
    /// La session du lancement précédent est relue (il y en a une, ou non).
    session_read: bool,
    signed_in: bool,
    /// « Qui regarde ? » peut encore s'imposer.
    in_doubt: bool,
    /// Le serveur répond-il ? On ne le sait pas encore : l'app hors ligne prendrait la place de l'accueil.
    reaching: bool,
    /// La page l'a dit.
    told: bool,
}

/// Peut-on y entrer ? PURE, testée.
fn there(scene: Scene) -> bool {
    if !scene.session_read || scene.in_doubt {
        return false;
    }
    if !SELF_REPORTING.contains(&scene.path) {
        return true;
    }
    scene.told && !(scene.path == "/" && scene.signed_in && scene.reaching)
}

pub(super) fn ready(cx: &App) -> bool {
    let route = route::current(cx);
    let status = session::status(cx);
    there(Scene {
        path: &route.path,
        session_read: status != SessionStatus::Unknown,
        signed_in: matches!(status, SessionStatus::SignedIn(_)),
        in_doubt: first_screen::in_doubt(),
        reaching: connectivity::view(cx).is_none(),
        told: first_screen::is_ready(&route.path),
    })
}

/// Un lancement DANS Octave (l'app quittée en mode musique) : la page gardée d'emblée, comme sur le mobile.
pub(super) fn in_octave(cx: &App) -> bool {
    route::current(cx).path.starts_with("/octave")
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: Scene<'static> = Scene {
        path: "/",
        session_read: true,
        signed_in: true,
        in_doubt: false,
        reaching: false,
        told: true,
    };

    #[test]
    fn the_home_is_entered_once_shown_and_sure_to_stay() {
        assert!(there(HOME));
        assert!(!there(Scene { told: false, ..HOME }));
        // La session pas encore relue : la connexion prendra peut-être sa place.
        assert!(!there(Scene {
            session_read: false,
            ..HOME
        }));
        // « Qui regarde ? » peut encore s'imposer ; l'app hors ligne aussi.
        assert!(!there(Scene { in_doubt: true, ..HOME }));
        assert!(!there(Scene { reaching: true, ..HOME }));
    }

    #[test]
    fn who_is_watching_is_entered_with_its_portraits_whatever_the_network() {
        let who = Scene {
            path: "/who-is-watching",
            reaching: true,
            ..HOME
        };
        assert!(there(who));
        assert!(!there(Scene { told: false, ..who }));
    }

    #[test]
    fn any_other_page_is_there_as_soon_as_it_is_the_one() {
        for path in ["/login", "/setup", "/on-device", "/media/42"] {
            let page = Scene {
                path,
                told: false,
                signed_in: false,
                ..HOME
            };
            assert!(there(page), "{path}");
            assert!(
                !there(Scene {
                    session_read: false,
                    ..page
                }),
                "{path}"
            );
        }
    }
}
