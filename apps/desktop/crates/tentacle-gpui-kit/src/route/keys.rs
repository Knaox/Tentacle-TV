//! Ce qui, d'une adresse à l'autre, compte pour « une AUTRE page » (`routeTransition/routeKeys.ts`
//! du web) — la clé change : la page quittée reste à l'écran le temps que la suivante soit prête,
//! puis s'efface ; la clé reste : le contenu change EN PLACE, sans sortie (changer un filtre ou une
//! rubrique des réglages ne fait pas clignoter tout l'écran).

/// Premiers segments des routes rendues HORS de la coquille (`AppLayout`) : les écrans immersifs
/// et ceux d'avant la connexion. Tout le reste vit dans la coquille.
const OUTSIDE_SHELL: [&str; 7] = ["login", "register", "share", "watch", "media", "person", "offline"];

/// La clé du lecteur (`/watch/…`) : il n'entre jamais dans la transition des pages.
pub const PLAYER_GROUP: &str = "watch";

fn segments(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|segment| !segment.is_empty())
}

/// Niveau 1 (`<Routes>`) : la coquille entière est UNE page ; chaque fiche en est une
/// (`media/<id>`) ; la connexion, le lecteur, la page d'une personne… une chacun.
pub fn group_key(path: &str) -> String {
    let mut parts = segments(path);
    let first = parts.next().unwrap_or("");
    match (first, parts.next()) {
        ("media", Some(id)) => format!("media/{id}"),
        // Le lecteur des bandes-annonces (`/trailer`, M-11) est un lecteur : jamais de transition non plus.
        ("trailer", _) => PLAYER_GROUP.to_owned(),
        _ if OUTSIDE_SHELL.contains(&first) => first.to_owned(),
        _ => "shell".to_owned(),
    }
}

/// Niveau 2 (l'`<Outlet>` de la coquille) : la SECTION, pas l'adresse — les réglages et
/// l'administration gardent leur rail ; une bibliothèque est une page à part entière.
pub fn section_key(path: &str) -> String {
    let mut parts = segments(path);
    match (parts.next().unwrap_or(""), parts.next()) {
        ("library", Some(id)) => format!("library/{id}"),
        (first, _) => first.to_owned(),
    }
}

/// D'une adresse à l'autre, est-ce une AUTRE page (une transition) ou la même, mise à jour en place ?
pub fn is_another_page(from: &str, to: &str) -> bool {
    let (group, next) = (group_key(from), group_key(to));
    group != next || (group == "shell" && section_key(from) != section_key(to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_cles_du_web() {
        assert_eq!(group_key("/"), "shell");
        assert_eq!(group_key("/settings/playback"), "shell");
        assert_eq!(group_key("/media/abc"), "media/abc");
        assert_eq!(group_key("/watch/abc"), PLAYER_GROUP);
        assert_eq!(group_key("/trailer"), PLAYER_GROUP);
        assert_eq!(group_key("/login"), "login");
        assert_eq!(section_key("/library/a/x"), "library/a");
        assert_eq!(section_key("/admin/users"), "admin");
        assert_eq!(section_key("/"), "");
    }

    #[test]
    fn une_autre_page_ou_la_meme() {
        assert!(!is_another_page("/settings/playback", "/settings/languages"));
        assert!(!is_another_page("/search", "/search"));
        assert!(is_another_page("/library/a", "/library/b"));
        assert!(is_another_page("/", "/recommendations"));
        assert!(is_another_page("/media/a", "/media/b"));
        assert!(is_another_page("/", "/media/a"));
        assert!(!is_another_page("/media/a", "/media/a"));
    }
}
