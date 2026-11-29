//! Réglages › Langues et sous-titres › la langue de l'INTERFACE (`SettingsLanguages.tsx` : un
//! `select` de 176 à l'habit `.field`). Ici : le même champ, et la liste dans un menu ancré.
//! Le choix change toute l'interface aussitôt et se garde par le moteur (document « language »).
//!
//! UN sélecteur pour l'app : la ligne de mes Réglages ET les Réglages d'Octave (« Aussi dans
//! Tentacle », `OctaveSettingsView.tsx`), qui le demande à `settings_slot` (`interfaceLanguage`) —
//! le même état, le même geste.
use gpui::{
    App, AppContext, Context, Entity, Global, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px,
};
use tentacle_gpui_kit::components::{MenuItem, dropdown, menu};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon, settings_slot};

/// Les langues de l'interface et leur nom dans LEUR langue (`INTERFACE_LANGUAGES`).
const LANGUAGES: [(Lang, &str); 2] = [(Lang::Fr, "Français"), (Lang::En, "English")];

/// Le sélecteur ; `open` : la liste est dépliée.
pub struct LanguageSelect {
    open: bool,
}

struct Shared(Entity<LanguageSelect>);

impl Global for Shared {}

/// Le sélecteur de l'app (créé au premier usage).
pub(crate) fn shared(cx: &mut App) -> Entity<LanguageSelect> {
    if let Some(shared) = cx.try_global::<Shared>() {
        return shared.0.clone();
    }
    let entity = cx.new(|_| LanguageSelect { open: false });
    cx.set_global(Shared(entity.clone()));
    entity
}

/// Octave le demande (`interfaceLanguage`) : le contrôle seul, Octave pose le titre autour.
pub(crate) fn provide(cx: &mut App) {
    settings_slot::provide(cx, "interfaceLanguage", |_, cx| Some(shared(cx).into_any_element()));
}

impl LanguageSelect {
    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        cx.notify();
    }
}

impl Render for LanguageSelect {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let current = i18n::current_lang();
        let label = LANGUAGES
            .iter()
            .find(|(lang, _)| *lang == current)
            .map_or("", |(_, name)| *name);
        // `.field` : 40 de haut, rayon 10, `--fill-subtle`, liseré de 1 ; `w-44`.
        let trigger = div()
            .id("settings.language")
            .relative()
            .children(bench::probe("settings.language"))
            .w(px(176.0))
            .h(px(40.0))
            .px(px(14.0))
            .flex()
            .items_center()
            .justify_between()
            .rounded(theme::RADIUS_MD)
            .bg(p.fill_subtle)
            .border_1()
            .border_color(p.border_subtle)
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(p.text_primary)
            .cursor_pointer()
            .child(label)
            .child(icon(Icon::CaretDown, px(14.0), p.text_secondary))
            .on_click(cx.listener(|select, _, _, cx| select.set_open(!select.open, cx)));
        let mut list = menu();
        for (lang, name) in LANGUAGES {
            list = list.child(
                MenuItem::new(("settings-language", lang as usize), name)
                    .checked(lang == current)
                    .on_click(cx.listener(move |select, _, _, cx| {
                        select.set_open(false, cx);
                        crate::auth::choose_language(lang, cx);
                        // Toute page ouverte se redit dans la langue choisie.
                        cx.refresh_windows();
                    })),
            );
        }
        dropdown(
            "settings-language-menu",
            self.open,
            trigger,
            list,
            cx.listener(|select, _, _, cx| select.set_open(false, cx)),
        )
    }
}
