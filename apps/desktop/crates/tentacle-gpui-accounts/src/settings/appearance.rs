//! Réglages › Apparence › « Clair ou sombre » : Sombre, Clair, Automatique (suit le système), en direct.
//! Le choix se garde sur l'appareil (`tentacle_theme_mode` : `light`, `dark`, `auto` — la clé de la
//! référence, par `kit::device`) ; la coquille le relit au lancement. Il est à part du thème de
//! couleurs, qui est au profil (`theme_panel`).
use gpui::{AnyElement, App, Global, IntoElement, Window, WindowAppearance};
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{device, t};

use super::segmented::{segmented, segments};

/// Le choix de l'utilisateur (`ThemeMode` du web : `light`, `dark`, `auto`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeChoice {
    Light,
    Dark,
    Auto,
}

struct Chosen(ThemeChoice);

impl Global for Chosen {}

impl ThemeChoice {
    pub fn id(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Auto => "auto",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "light" => Self::Light,
            "auto" => Self::Auto,
            _ => Self::Dark,
        }
    }
}

/// Le choix courant ; jamais fait dans ce lancement : celui du schéma affiché.
/// La clé de l'appareil (celle de la référence : jamais renommée).
const THEME_MODE_KEY: &str = "tentacle_theme_mode";

pub fn chosen(cx: &App) -> ThemeChoice {
    if let Some(chosen) = cx.try_global::<Chosen>() {
        return chosen.0;
    }
    // Rien choisi pendant ce lancement : ce que l'appareil a gardé, sinon le schéma affiché.
    match device::get(THEME_MODE_KEY, cx) {
        Some(id) => ThemeChoice::from_id(&id),
        None if theme::mode() == ThemeMode::Light => ThemeChoice::Light,
        None => ThemeChoice::Dark,
    }
}

/// Le schéma que donne un choix : « Automatique » suit l'apparence du système.
pub fn mode_of(choice: ThemeChoice, system: WindowAppearance) -> ThemeMode {
    match choice {
        ThemeChoice::Light => ThemeMode::Light,
        ThemeChoice::Dark => ThemeMode::Dark,
        ThemeChoice::Auto => match system {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
            _ => ThemeMode::Light,
        },
    }
}

/// Choisir le thème : toute l'interface change aussitôt.
pub fn choose(choice: ThemeChoice, window: &Window, cx: &mut App) {
    cx.set_global(Chosen(choice));
    device::set(THEME_MODE_KEY, choice.id(), cx);
    theme::set_mode(mode_of(choice, window.appearance()), cx);
}

/// Le choix, à droite de sa ligne.
pub fn mode_choice(cx: &App) -> AnyElement {
    segmented(
        "theme",
        chosen(cx).id(),
        segments([
            ("dark", t!("preferences:themeDark")),
            ("light", t!("preferences:themeLight")),
            ("auto", t!("preferences:themeAuto")),
        ]),
        |id, window, cx| choose(ThemeChoice::from_id(id), window, cx),
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_follows_the_system_and_a_choice_holds() {
        assert_eq!(mode_of(ThemeChoice::Auto, WindowAppearance::Dark), ThemeMode::Dark);
        assert_eq!(mode_of(ThemeChoice::Auto, WindowAppearance::Light), ThemeMode::Light);
        assert_eq!(mode_of(ThemeChoice::Light, WindowAppearance::Dark), ThemeMode::Light);
        assert_eq!(ThemeChoice::from_id(ThemeChoice::Auto.id()), ThemeChoice::Auto);
        assert_eq!(ThemeChoice::from_id("inconnu"), ThemeChoice::Dark);
    }
}
