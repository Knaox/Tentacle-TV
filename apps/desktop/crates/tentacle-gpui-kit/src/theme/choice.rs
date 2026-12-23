//! LE CHOIX DE L'UTILISATEUR : son thème et ce qui se passe avec un film — PAR PROFIL, gardés sur
//! l'appareil (décision du 23/12 : rien au serveur).
//!
//! ```ignore
//! choice::choose(themes::READY[1].skin, cx);          // un thème prêt, ou le sien
//! choice::preview(peau, cx);                          // un curseur qu'on tire : montré, pas gardé
//! if !choice::apply_code(&texte, cx) { /* code refusé : rien n'a changé */ }
//! choice::choose_film_mode(FilmMode::Take, cx);
//! ```
//! Le clair / sombre reste où il était (`tentacle_theme_mode`), intact.
use gpui::App;

use super::dress::FilmMode;
use super::skin::Skin;
use super::{live, themes};
use crate::{device, session};

/// `tentacle_theme_skin:<profil>` : le code du thème (`themes::code`).
const SKIN_KEY: &str = "tentacle_theme_skin";
/// `tentacle_theme_film:<profil>` : `keep`, `blend`, `take`.
const FILM_KEY: &str = "tentacle_theme_film";

impl FilmMode {
    /// Dans l'ordre où ils se présentent.
    pub const ALL: [Self; 3] = [Self::Keep, Self::Blend, Self::Take];

    /// Le nom gardé sur l'appareil : jamais renommé.
    pub fn id(self) -> &'static str {
        match self {
            Self::Keep => "keep",
            Self::Blend => "blend",
            Self::Take => "take",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.id() == id)
    }
}

/// La clé d'un profil. Un identifiant de Jellyfin s'écrit avec ou sans tirets : une seule forme.
fn key(base: &str, user: &str) -> String {
    let user: String = user.chars().filter(|c| *c != '-').collect();
    format!("{base}:{}", user.to_ascii_lowercase())
}

fn user(cx: &App) -> Option<String> {
    session::view(cx).map(|view| view.user_id).filter(|id| !id.is_empty())
}

/// Ce que l'appareil garde pour un profil ; une valeur abîmée vaut « jamais réglée ».
fn stored(user: Option<&str>, cx: &App) -> (Skin, FilmMode) {
    let read = |base| device::get(&key(base, user?), cx);
    (
        read(SKIN_KEY)
            .and_then(|code| themes::parse(&code))
            .unwrap_or(Skin::BRAND),
        read(FILM_KEY).and_then(|id| FilmMode::from_id(&id)).unwrap_or_default(),
    )
}

/// Au lancement, la séance relue et avant la fenêtre : le thème du profil dès la première image,
/// puis celui de chaque profil qui s'ouvre. La coquille seule l'appelle.
pub fn install(cx: &mut App) {
    let mut shown = user(cx);
    let (skin, mode) = stored(shown.as_deref(), cx);
    live::start(skin, mode);
    session::observe_app(cx, move |cx| {
        let now = user(cx);
        if now != shown {
            shown = now;
            let (skin, mode) = stored(shown.as_deref(), cx);
            live::set_film_mode(mode, cx);
            live::set_theme(skin, cx);
        }
    });
}

fn keep(base: &str, value: &str, cx: &App) {
    if let Some(user) = user(cx) {
        device::set(&key(base, &user), value, cx);
    }
}

/// Le thème choisi : porté (en 700 ms) et gardé pour ce profil.
pub fn choose(skin: Skin, cx: &mut App) {
    let skin = skin.clamped();
    keep(SKIN_KEY, &themes::code(skin), cx);
    live::set_theme(skin, cx);
}

/// Le thème qu'un curseur donne pendant qu'on le tire : montré tout de suite, pas gardé (`choose` au
/// relâché).
pub fn preview(skin: Skin, cx: &mut App) {
    live::show_theme(skin.clamped(), cx);
}

/// Un code reçu. Refusé (`false`) : rien n'a changé.
pub fn apply_code(text: &str, cx: &mut App) -> bool {
    match themes::parse(text) {
        Some(skin) => {
            choose(skin, cx);
            true
        }
        None => false,
    }
}

/// Le code du thème porté, à partager.
pub fn current_code() -> String {
    themes::code(live::theme())
}

/// Ce qui se passe avec un film : gardé pour ce profil.
pub fn choose_film_mode(mode: FilmMode, cx: &mut App) {
    keep(FILM_KEY, mode.id(), cx);
    live::set_film_mode(mode, cx);
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    use super::*;

    #[derive(Default)]
    struct Memory(RefCell<HashMap<String, String>>);

    impl device::DeviceStore for Memory {
        fn get(&self, key: &str) -> Option<String> {
            self.0.borrow().get(key).cloned()
        }
        fn set(&self, key: &str, value: &str) {
            self.0.borrow_mut().insert(key.to_owned(), value.to_owned());
        }
        fn remove(&self, key: &str) {
            self.0.borrow_mut().remove(key);
        }
    }

    #[test]
    fn a_profile_has_one_key_whatever_its_spelling() {
        assert_eq!(key(SKIN_KEY, "AB-12-cd"), "tentacle_theme_skin:ab12cd");
        assert_eq!(key(SKIN_KEY, "ab12cd"), key(SKIN_KEY, "AB12-CD"));
    }

    #[gpui::test]
    fn each_profile_finds_its_own_theme_and_a_broken_value_is_none(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let store = Rc::new(Memory::default());
            device::install(store.clone(), cx);
            let lagoon = themes::READY[1].skin;
            device::set(&key(SKIN_KEY, "nora"), &themes::code(lagoon), cx);
            device::set(&key(FILM_KEY, "nora"), "take", cx);
            device::set(&key(SKIN_KEY, "malo"), "mue-999", cx);
            device::set(&key(FILM_KEY, "malo"), "autre", cx);
            assert_eq!(stored(Some("nora"), cx), (lagoon, FilmMode::Take));
            for other in [Some("malo"), Some("lou"), None] {
                assert_eq!(stored(other, cx), (Skin::BRAND, FilmMode::Blend));
            }
            // Le clair / sombre n'est pas à nous.
            assert!(!store.0.borrow().contains_key("tentacle_theme_mode"));
        });
    }
}
