//! Le MODE HORS LIGNE de l'app (`useOfflineMode`, `App.tsx` de la référence) : le moteur dit la
//! connectivité (`kit::connectivity`), la coquille en tire la navigation.
//!
//! - Hors ligne (de lui-même ou à la main), une session ouverte : seules les pages qui vivent sans
//!   serveur restent (`onlineOnly` de la référence) ; l'accueil devient le catalogue de l'appareil
//!   (`/` → `OfflineCatalog` ; ici `/on-device`, et l'accueil revient au retour du réseau).
//! - « Passer hors ligne » du menu du compte (`BarAction::GoOffline`) : le mode manuel, proposé
//!   en ligne, hors d'une session de PROFIL (qui n'a rien de gardé à elle).
//! - Une session de PROFIL qui perd le réseau (`offlineSessionFallback`) : le mode manuel est
//!   annulé ; hors ligne de lui-même, la session revient d'office au compte de l'appareil si la
//!   zone des profils sait le faire sans serveur ; sinon le catalogue dit pourquoi rien n'est là.
//! - Le message TEMPORAIRE du passage (`OfflineSwitchBanner`) : `offline_notice`. Jamais un voile.
use std::cell::Cell;
use std::rc::Rc;

use gpui::App;
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{connectivity, session};

use crate::offline_nav::ON_DEVICE;

/// Ce qui reste hors ligne (préfixes de chemin) : le catalogue, les transferts, les fiches
/// hors ligne, la FICHE d'un titre (I-9 : la même qu'en ligne, nourrie par le moteur depuis ce que
/// l'appareil garde), le lecteur, Octave (sa bascule décide seule), les réglages de l'appareil — et
/// « Qui regarde ? » (une PORTE chez la référence, jamais arrachée) : c'est lui qui dit que le
/// serveur ne répond pas et offre ses sorties (`profiles/unreachable.rs` de `comptes`).
const OFFLINE_PAGES: [&str; 8] = [
    ON_DEVICE,
    "/downloads",
    "/offline/",
    "/media/",
    "/watch/",
    "/octave",
    "/settings",
    "/who-is-watching",
];

fn lives_offline(path: &str) -> bool {
    OFFLINE_PAGES
        .iter()
        .any(|prefix| path == prefix.trim_end_matches('/') || path.starts_with(prefix))
}

/// La garde : l'adresse où aller À LA PLACE de celle-ci. PURE (testée).
fn redirect(path: &str, offline: bool, signed_in: bool, profile: bool) -> Option<&'static str> {
    if !signed_in {
        return None;
    }
    if offline && (path == "/" || !lives_offline(path)) {
        return Some(ON_DEVICE);
    }
    // En ligne, le catalogue d'un PROFIL n'existe pas (`<Navigate to="/" />`).
    (!offline && profile && path == ON_DEVICE).then_some("/")
}

pub fn install(cx: &mut App) {
    connectivity::install(cx);
    bar::provide_when(
        cx,
        BarAction::GoOffline,
        |cx| !connectivity::offline(cx) && session::profile_session(cx).is_none() && route::knows(ON_DEVICE, cx),
        |_, _, cx| connectivity::set_manual(true, cx),
    );
    // L'accueil remplacé par le catalogue : il revient au retour du réseau (même adresse `/` chez
    // la référence). « Garé » dès que la GARDE y mène — la bascule, « Continuer hors ligne » de
    // « Qui regarde ? », une ouverture hors ligne —, jamais une visite voulue de la page.
    let parked = Rc::new(Cell::new(false));
    let guard_parks = parked.clone();
    route::add_guard(cx, move |route: &Route, cx: &App| {
        let signed_in = session::view(cx).is_some();
        let profile = session::profile_session(cx).is_some();
        let to = redirect(&route.path, connectivity::offline(cx), signed_in, profile);
        if to == Some(ON_DEVICE) {
            guard_parks.set(true);
        }
        to.map(Route::from)
    });
    connectivity::on_change(cx, move |cx| {
        let offline = connectivity::offline(cx);
        if offline {
            fall_back(cx);
        }
        route::apply_guards(cx);
        if !offline && parked.replace(false) && route::current(cx).path == ON_DEVICE {
            route::replace("/", cx);
        }
    })
    .detach();
    crate::offline_notice::install(cx);
}

/// `offlineSessionFallback` : ce que devient une session de PROFIL sans réseau.
fn fall_back(cx: &mut App) {
    if session::profile_session(cx).is_none() {
        return;
    }
    if connectivity::manual(cx) {
        // Un mode manuel n'a rien à montrer à un profil : il est annulé.
        connectivity::set_manual(false, cx);
    } else if connectivity::account_return_available(cx) {
        // Le message de passage le dit (`connectivity::fell_back`), quel que soit l'appelant.
        connectivity::return_to_account(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{ON_DEVICE, redirect};

    #[test]
    fn hors_ligne_seules_les_pages_sans_serveur_restent() {
        assert_eq!(redirect("/", true, true, false), Some(ON_DEVICE));
        assert_eq!(redirect("/library/abc", true, true, false), Some(ON_DEVICE));
        for kept in [
            ON_DEVICE,
            "/downloads",
            "/offline/item/a",
            "/offline/series/b",
            "/media/abc",
            "/media/abc?season=s2",
            "/watch/c",
            "/octave",
            "/settings/appearance",
            "/who-is-watching",
            "/who-is-watching?from=launch",
        ] {
            assert_eq!(redirect(kept, true, true, false), None, "{kept}");
        }
    }

    #[test]
    fn sans_session_ou_en_ligne_rien_ne_bouge() {
        assert_eq!(redirect("/library/abc", true, false, false), None);
        assert_eq!(redirect("/library/abc", false, true, false), None);
        assert_eq!(redirect(ON_DEVICE, false, true, false), None);
    }

    #[test]
    fn en_ligne_le_catalogue_d_un_profil_ramene_a_l_accueil() {
        assert_eq!(redirect(ON_DEVICE, false, true, true), Some("/"));
    }
}
