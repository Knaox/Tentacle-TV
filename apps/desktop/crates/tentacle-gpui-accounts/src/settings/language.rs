//! Réglages › Langues › la langue de l'INTERFACE. Le choix change toute l'interface aussitôt et se garde
//! par le moteur (document « language »).
//!
//! UN sélecteur pour l'app : la ligne de mes Réglages ET les Réglages d'Octave (« Aussi dans
//! Tentacle », `OctaveSettingsView.tsx`), qui le demande à `settings_slot` (`interfaceLanguage`) —
//! le même état, le même geste.
use gpui::{App, AppContext, Context, Entity, Global, IntoElement, Render, Window};

use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::settings_slot;

use super::segmented::{segmented, segments};

/// Les langues de l'interface et leur nom dans LEUR langue (`INTERFACE_LANGUAGES`).
const LANGUAGES: [(Lang, &str); 2] = [(Lang::Fr, "Français"), (Lang::En, "English")];

/// Le sélecteur.
pub struct LanguageSelect;

struct Shared(Entity<LanguageSelect>);

impl Global for Shared {}

/// Le sélecteur de l'app (créé au premier usage).
pub(crate) fn shared(cx: &mut App) -> Entity<LanguageSelect> {
    if let Some(shared) = cx.try_global::<Shared>() {
        return shared.0.clone();
    }
    let entity = cx.new(|_| LanguageSelect);
    cx.set_global(Shared(entity.clone()));
    entity
}

/// Octave le demande (`interfaceLanguage`) : le contrôle seul, Octave pose le titre autour.
pub(crate) fn provide(cx: &mut App) {
    settings_slot::provide(cx, "interfaceLanguage", |_, cx| Some(shared(cx).into_any_element()));
}

impl Render for LanguageSelect {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let choices = LANGUAGES.map(|(lang, name)| (lang.code(), name.to_owned()));
        segmented(
            "interfaceLanguage",
            i18n::current_lang().code(),
            segments(choices),
            |code, _, cx| {
                if let Some((lang, _)) = LANGUAGES.iter().find(|(lang, _)| lang.code() == code) {
                    crate::auth::choose_language(*lang, cx);
                    // Toute page ouverte se redit dans la langue choisie.
                    cx.refresh_windows();
                }
            },
        )
    }
}
