//! LE CHOIX DE L'UTILISATEUR : son thème et ce qui se passe avec un film — PAR PROFIL, gardés sur
//! l'appareil (décision du 23/12 : rien au serveur). ⚠️ Les clés et leurs valeurs ne changent pas : le
//! bureau livré les lit. Le clair et le sombre (`tentacle_theme_mode`) restent à l'app.
use super::look::FilmMode;
use super::skin::Skin;
use super::themes;

/// `tentacle_theme_skin:<profil>` : le code du thème (`themes::code`).
pub const SKIN_KEY: &str = "tentacle_theme_skin";
/// `tentacle_theme_film:<profil>` : `keep`, `blend`, `take`.
pub const FILM_KEY: &str = "tentacle_theme_film";

/// Ce qu'un profil a choisi ; d'office, « Encre » et « Mélanger ».
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub theme: Skin,
    pub film_mode: FilmMode,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            theme: Skin::BRAND,
            film_mode: FilmMode::default(),
        }
    }
}

impl Choice {
    /// D'après ce que l'appareil garde ; une valeur abîmée vaut « jamais réglée ».
    pub fn read(skin: Option<&str>, film: Option<&str>) -> Self {
        let office = Self::default();
        Self {
            theme: skin.and_then(themes::parse).unwrap_or(office.theme),
            film_mode: film.and_then(FilmMode::from_id).unwrap_or(office.film_mode),
        }
    }
}

/// La clé d'un profil. Un identifiant de Jellyfin s'écrit avec ou sans tirets : une seule forme.
pub fn key(base: &str, user: &str) -> String {
    let user: String = user.chars().filter(|c| *c != '-').collect();
    format!("{base}:{}", user.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_has_one_key_whatever_its_spelling() {
        assert_eq!(key(SKIN_KEY, "AB-12-cd"), "tentacle_theme_skin:ab12cd");
        assert_eq!(key(SKIN_KEY, "ab12cd"), key(SKIN_KEY, "AB12-CD"));
    }

    #[test]
    fn a_broken_value_is_a_value_never_set() {
        let lagoon = themes::READY[1].skin;
        let kept = Choice::read(Some(&themes::code(lagoon)), Some("take"));
        assert_eq!((kept.theme, kept.film_mode), (lagoon, FilmMode::Take));
        for (skin, film) in [(Some("mue-999"), Some("autre")), (None, None), (Some(""), Some(""))] {
            assert_eq!(Choice::read(skin, film), Choice::default());
        }
    }
}
