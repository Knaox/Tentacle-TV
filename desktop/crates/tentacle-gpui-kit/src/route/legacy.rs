//! Les ADRESSES HÉRITÉES de la référence (`App.tsx`, les `<Navigate replace>`) : des liens d'avant
//! (cloche, notifications, favoris, mails) qui doivent mener quelque part, jamais à « Page
//! introuvable » (REC-39). Une redirection REMPLACE l'adresse (pas d'entrée de plus). Les anciennes
//! rubriques des réglages (`/settings/data`…) restent à la page des réglages (`WIDE_LEGACY_PATHS`).
use gpui::App;

use super::{Route, add_guard};

/// Où mène une adresse héritée ; `None` : elle n'en est pas une.
pub fn legacy_target(path: &str) -> Option<&'static str> {
    let path = path.strip_suffix('/').filter(|rest| !rest.is_empty()).unwrap_or(path);
    Some(match path {
        // Le chemin de la Famille commun aux clients : sa rubrique (sans famille, les réglages
        // se replient eux-mêmes sur leur première rubrique).
        "/family" => "/settings/family",
        // La page « profil » du web étroit : sur le bureau, les réglages.
        "/profile" => "/settings/playback",
        "/preferences" => "/settings",
        // La liste des bibliothèques n'existe que sur le miroir.
        "/libraries" => "/",
        "/swipe" => "/recommendations/refine",
        // L'installation est finie dès qu'un client est connecté.
        "/setup" => "/",
        _ if path.starts_with("/profile/") => "/settings/playback",
        _ => return None,
    })
}

/// Pose la garde des adresses héritées (au démarrage de la coquille).
pub fn install(cx: &mut App) {
    add_guard(cx, |route: &Route, _| legacy_target(&route.path).map(Route::from));
}

#[cfg(test)]
mod tests {
    use super::legacy_target;

    #[test]
    fn les_adresses_d_avant_menent_quelque_part() {
        assert_eq!(legacy_target("/family"), Some("/settings/family"));
        assert_eq!(legacy_target("/family/"), Some("/settings/family"));
        assert_eq!(legacy_target("/profile"), Some("/settings/playback"));
        assert_eq!(legacy_target("/profile/playback"), Some("/settings/playback"));
        assert_eq!(legacy_target("/preferences"), Some("/settings"));
        assert_eq!(legacy_target("/libraries"), Some("/"));
        assert_eq!(legacy_target("/swipe"), Some("/recommendations/refine"));
        assert_eq!(legacy_target("/setup"), Some("/"));
    }

    #[test]
    fn une_adresse_vivante_n_est_jamais_detournee() {
        for path in [
            "/",
            "/settings/family",
            "/library/abc",
            "/recommendations",
            "/profiles",
            "/familyx",
        ] {
            assert_eq!(legacy_target(path), None, "{path}");
        }
    }
}
