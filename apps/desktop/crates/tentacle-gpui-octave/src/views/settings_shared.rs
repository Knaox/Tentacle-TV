//! « Aussi dans Tentacle » des Réglages d'Octave — `OctaveSettingsView.tsx` (`data-octave-settings-part="shared"`) :
//! les réglages de Tentacle que l'on change aussi d'ici, LES MÊMES (aucune copie d'état) — la langue (le compte), les
//! profils (la Famille), le démarrage (cet appareil : `tentacle_octave_startup`), les transferts en arrière-plan.
//!
//! Le démarrage est un réglage d'Octave : rendu ici. Les autres viennent de la zone qui les tient, par les
//! EMPLACEMENTS du kit (`settings_slot`) : la langue (`interfaceLanguage`) et les profils (`octave.profiles`) chez
//! `comptes`, l'interrupteur des transferts (`downloadsBackground.trailing`) chez le hors ligne. Un emplacement que
//! personne ne fournit : sa section n'est pas montrée.

use gpui::{AnyElement, App, Context, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::{device, settings_slot, t, theme};

use super::settings::SettingsView;
use super::settings_line::{line, section};
use crate::components::heading;

/// « Au démarrage, ouvrir » (`OCTAVE_STARTUP_KEY`) : jamais renommée.
const STARTUP_KEY: &str = "tentacle_octave_startup";
const STARTUP: [(&str, &str); 3] = [
    ("last", "music:mode.startupLast"),
    ("octave", "music:mode.startupOctave"),
    ("tentacle", "music:mode.startupTentacle"),
];

/// Le démarrage (`OctaveStartupSetting`) : le dernier mode utilisé (défaut, la clé effacée), Octave, ou Tentacle.
fn startup(cx: &App) -> AnyElement {
    let current = device::get(STARTUP_KEY, cx)
        .filter(|value| STARTUP.iter().any(|(key, _)| key == value))
        .unwrap_or_else(|| "last".to_owned());
    let mut choice = Segmented::new("octave-startup").selected(current);
    for (key, text) in STARTUP {
        choice = choice.option(key, t!(text));
    }
    let choice = choice.on_select(|key, window, cx| {
        if key == "last" {
            device::remove(STARTUP_KEY, cx);
        } else {
            device::set(STARTUP_KEY, key, cx);
        }
        window.refresh();
    });
    line(t!("music:mode.startupLabel"), t!("music:mode.startupHint"), choice).into_any_element()
}

/// Les transferts en arrière-plan (`OctaveTransfersSetting`) : le libellé, l'aide, et l'interrupteur du hors ligne.
fn transfers(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let kept = crate::data::offline::kept(cx)?;
    if !kept.visible || !kept.surface["library"].as_bool().unwrap_or(false) {
        return None;
    }
    let toggle = settings_slot::render("downloadsBackground.trailing", window, cx)?;
    Some(
        line(
            t!("settingsWeb:entries.downloadsBackground.label"),
            t!("settingsWeb:entries.downloadsBackground.description"),
            toggle,
        )
        .into_any_element(),
    )
}

/// La partie entière : son titre, sa phrase, puis chaque section qui a quelque chose à montrer.
pub fn shared(window: &mut Window, cx: &mut Context<SettingsView>) -> AnyElement {
    let p = theme::palette();
    let mut sections: Vec<AnyElement> = Vec::new();
    if let Some(language) = settings_slot::render("interfaceLanguage", window, cx) {
        let body = line(t!("octaveShell:settings.languageLabel"), "", language);
        sections.push(
            section(
                t!("octaveShell:settings.language"),
                t!("octaveShell:settings.languageCaption"),
                "account",
                body,
            )
            .into_any_element(),
        );
    }
    if let Some(profiles) = settings_slot::render("octave.profiles", window, cx) {
        sections.push(
            section(
                t!("octaveShell:settings.profiles"),
                t!("octaveShell:settings.profilesCaption"),
                "account",
                profiles,
            )
            .into_any_element(),
        );
    }
    sections.push(
        section(
            t!("octaveShell:settings.startup"),
            t!("music:mode.startupCaption"),
            "device",
            startup(cx),
        )
        .into_any_element(),
    );
    if let Some(body) = transfers(window, cx) {
        sections.push(
            section(
                t!("settingsWeb:groups.downloads.transfers"),
                String::new(),
                "device",
                body,
            )
            .into_any_element(),
        );
    }
    div()
        .mt(px(44.0))
        .child(heading(t!("octaveShell:settings.shared")))
        .child(
            div()
                .mt(px(4.0))
                .mb(px(18.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(t!("octaveShell:settings.sharedLead")),
        )
        .children(sections)
        .into_any_element()
}
