//! Les réglages d'Octave — `settings/OctaveSettingsView.tsx` : « Octave », « Réglages d'Octave »,
//! puis la section « Apparence » (l'apparence propre d'Octave : comme Tentacle, clair, sombre ;
//! appliquée tout de suite, gardée sur l'appareil), « Transition douce » (`settings_crossfade`). La tenue à jour
//! des playlists gardées et les réglages partagés avec Tentacle (langue, profils, démarrage, transferts) :
//! rapport.

use gpui::{AnyElement, Context, IntoElement, Render, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Segmented, Switch};
use tentacle_gpui_kit::{device, t};

use super::settings_line::{line, lines, section};
use crate::components::scene::{head, plain};
use crate::shell::appearance::{self, OCTAVE_THEME_KEY};

pub struct SettingsView {
    /// Un réglage changé hors de la vue (la transition douce, le verre) : elle se redessine.
    _poke: gpui::Subscription,
}

impl SettingsView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            _poke: crate::components::fade::observe(cx),
        }
    }
}

/// L'apparence propre d'Octave : comme Tentacle, claire, sombre ; appliquée tout de suite.
fn theme_choice(cx: &Context<SettingsView>) -> Segmented {
    let view = cx.entity().downgrade();
    Segmented::new("octave-theme")
        .selected(device::get(OCTAVE_THEME_KEY, cx).unwrap_or_else(|| "same".to_owned()))
        .option("same", t!("octaveShell:appearance.themeSame"))
        .option("light", t!("octaveShell:appearance.themeLight"))
        .option("dark", t!("octaveShell:appearance.themeDark"))
        .on_select(move |value, _, cx| {
            device::set(OCTAVE_THEME_KEY, value, cx);
            if value == "same" {
                appearance::leave(cx);
            } else {
                appearance::enter(cx);
            }
            view.update(cx, |_, cx| cx.notify()).ok();
        })
}

/// « Liquid Glass dans Octave », seulement là où le verre natif existe. Absent du stockage : allumé
/// (`readOctaveLiquidGlass`).
fn glass_row(cx: &Context<SettingsView>) -> Option<AnyElement> {
    use tentacle_gpui_kit::glass::setting;
    if !setting::capable() {
        return None;
    }
    let on = device::get(setting::OCTAVE_KEY, cx).is_none_or(|raw| raw == "true");
    let switch = Switch::new("octave-liquid-glass", on).on_change(|on, _, cx| setting::set_octave_setting(on, cx));
    Some(line(t!("octaveShell:appearance.glass"), "", switch).into_any_element())
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme_row = line(t!("octaveShell:appearance.theme"), "", theme_choice(cx)).into_any_element();
        let appearance = section(
            t!("octaveShell:settings.appearance"),
            t!("octaveShell:appearance.caption"),
            "octave",
            lines([theme_row].into_iter().chain(glass_row(cx))),
        );
        let crossfade = section(
            t!("octaveShell:crossfade.section"),
            t!("octaveShell:crossfade.caption"),
            "octave",
            super::settings_crossfade::fields(cx),
        );
        let continuous = super::settings_continuous::section(cx);
        let autosync = super::settings_autosync::fields(cx).map(|fields| {
            section(
                t!("musicOffline:autosync.section"),
                t!("musicOffline:autosync.caption"),
                "octave",
                fields,
            )
        });
        plain()
            .child(head(t!("octaveShell:settings.title"), None, None, window, cx))
            .child(
                div()
                    .mt(px(36.0))
                    .w_full()
                    .max_w(px(846.0))
                    .child(appearance)
                    .child(crossfade)
                    .children(continuous)
                    .children(autosync)
                    .child(super::settings_shared::shared(window, cx)),
            )
    }
}
