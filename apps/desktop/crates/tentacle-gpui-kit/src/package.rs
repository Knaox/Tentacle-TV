//! CE PAQUET, tel qu'il a été COMPILÉ : son numéro de build — la RÈGLE de lecture, une seule. Lu
//! par la coquille (le canal `dev` des mises à jour le compare, `--build-info` le redit) et par
//! « À propos », qui l'écrit à côté de la version : sur le canal `dev` et sur TestFlight la version
//! ne bouge pas, seul ce nombre dit quel paquet tourne.
//!
//! Le kit ne lit PAS la variable lui-même : chaque crate qui s'en sert passe son
//! `option_env!("TENTACLE_PACKAGE_BUILD")` — lue ici, elle ferait recompiler toutes les zones à
//! chaque paquet (elle change à chaque run de la CI).

/// Le NUMÉRO DE BUILD d'après le texte compilé (`TENTACLE_PACKAGE_BUILD` : la CI y met les minutes
/// depuis le 2024-01-01, le même nombre que le CFBundleVersion de macOS) ; 0 : inconnu (un binaire
/// de développement). Des chiffres seulement, sans zéro en tête ; tout le reste se lit « inconnu ».
pub fn build_of(text: Option<&str>) -> u64 {
    text.filter(|text| !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_compiled_build_is_digits_only_and_anything_else_is_unknown() {
        assert_eq!(super::build_of(Some("1538123")), 1_538_123);
        for odd in [
            None,
            Some(""),
            Some("0"),
            Some("012"),
            Some("12a"),
            Some("-3"),
            Some("1.5"),
            Some(" 7"),
        ] {
            assert_eq!(super::build_of(odd), 0, "{odd:?}");
        }
    }
}
