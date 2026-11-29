//! Réglages › Apparence (`SettingsAppearance.tsx`) : le THÈME — Clair, Sombre, Automatique (suit
//! le système) —, en direct. Chaque tuile porte sa miniature (`ThemeMini` : la page, un panneau,
//! deux lignes, une pastille d'accent, aux encres FIXES de chaque schéma).
//!
//! Le choix se garde sur l'appareil (`tentacle_theme_mode` : `light`, `dark`, `auto` — la clé de la
//! référence, par `kit::device`) ; la coquille le relit au lancement.
use gpui::{AnyElement, App, Global, IntoElement, ParentElement, Rgba, Styled, Window, WindowAppearance, div, px};
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{Icon, device, t};

use super::controls::ChoiceTile;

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

/// Les encres d'une miniature : page, panneau, texte, trait doux, accent — celles du schéma lui-même
/// (le clair du bureau s'écarte du web, D-47 : jamais une copie en dur).
fn inks(mode: ThemeMode) -> [Rgba; 5] {
    let p = theme::palette_of(mode);
    [p.surface_0, p.surface_1, p.text_primary, p.fill_strong, p.accent]
}

/// Une moitié de miniature.
fn half(mode: ThemeMode) -> gpui::Div {
    let [page, panel, text, soft, accent] = inks(mode);
    div()
        .relative()
        .h_full()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .bg(page)
        .child(
            div()
                .absolute()
                .left(px(10.0))
                .right(px(10.0))
                .top(px(10.0))
                .bottom_0()
                .rounded_t(theme::RADIUS_SM)
                .bg(panel),
        )
        .child(
            div()
                .absolute()
                .left(px(20.0))
                .top(px(20.0))
                .h(px(4.0))
                .w(px(32.0))
                .rounded(theme::RADIUS_PILL)
                .bg(text),
        )
        .child(
            div()
                .absolute()
                .left(px(20.0))
                .top(px(32.0))
                .h(px(4.0))
                .w(px(56.0))
                .rounded(theme::RADIUS_PILL)
                .bg(soft),
        )
        .child(
            div()
                .absolute()
                .right(px(20.0))
                .top(px(18.0))
                .h(px(8.0))
                .w(px(16.0))
                .rounded(theme::RADIUS_PILL)
                .bg(accent),
        )
}

/// `ThemeMini` : `mt-2 flex h-14 overflow-hidden rounded-lg shadow-edge`.
fn mini(choice: ThemeChoice) -> AnyElement {
    let frame = div()
        .mt(px(8.0))
        .h(px(56.0))
        .flex()
        .overflow_hidden()
        .rounded(theme::RADIUS_LG)
        .shadow(crate::paint::css_shadow(theme::shadows().shadow_edge));
    match choice {
        ThemeChoice::Light => frame.child(half(ThemeMode::Light)),
        ThemeChoice::Dark => frame.child(half(ThemeMode::Dark)),
        ThemeChoice::Auto => frame.child(half(ThemeMode::Light)).child(half(ThemeMode::Dark)),
    }
    .into_any_element()
}

/// Les trois tuiles du thème.
pub fn theme_tiles() -> Vec<ChoiceTile> {
    vec![
        ChoiceTile {
            id: "light",
            label: t!("preferences:themeLight").into(),
            hint: None,
            icon: Some(Icon::Sun),
            preview: Some(mini(ThemeChoice::Light)),
        },
        ChoiceTile {
            id: "dark",
            label: t!("preferences:themeDark").into(),
            hint: None,
            icon: Some(Icon::Moon),
            preview: Some(mini(ThemeChoice::Dark)),
        },
        ChoiceTile {
            id: "auto",
            label: t!("preferences:themeAuto").into(),
            hint: Some(t!("preferences:themeAutoHint").into()),
            icon: Some(Icon::Monitor),
            preview: Some(mini(ThemeChoice::Auto)),
        },
    ]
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
