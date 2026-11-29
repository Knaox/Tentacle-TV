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
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{device, settings_slot, t};

use super::settings::SettingsView;

/// « Au démarrage, ouvrir » (`OCTAVE_STARTUP_KEY`) : jamais renommée.
const STARTUP_KEY: &str = "tentacle_octave_startup";
const STARTUP: [(&str, &str); 3] = [
    ("last", "music:mode.startupLast"),
    ("octave", "music:mode.startupOctave"),
    ("tentacle", "music:mode.startupTentacle"),
];

fn label(text: String) -> gpui::Div {
    let p = theme::palette();
    div()
        .mb_2()
        .text_sm()
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_primary)
        .child(text)
}

fn hint(text: String) -> gpui::Div {
    let p = theme::palette();
    div()
        .mt_2()
        .text_xs()
        .line_height(px(19.5))
        .text_color(p.text_tertiary)
        .child(text)
}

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
    div()
        .p_5()
        .child(label(t!("music:mode.startupLabel")))
        .child(choice)
        .child(hint(t!("music:mode.startupHint")))
        .into_any_element()
}

/// Les transferts en arrière-plan (`OctaveTransfersSetting`) : le libellé, l'aide, et l'interrupteur du hors ligne.
fn transfers(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let kept = crate::data::offline::kept(cx)?;
    if !kept.visible || !kept.surface["library"].as_bool().unwrap_or(false) {
        return None;
    }
    let toggle = settings_slot::render("downloadsBackground.trailing", window, cx)?;
    let p = theme::palette();
    Some(
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap_4()
            .p_5()
            .child(
                div()
                    .min_w_0()
                    .child(label(t!("settingsWeb:entries.downloadsBackground.label")).mb_0())
                    .child(
                        div()
                            .mt_1()
                            .text_xs()
                            .line_height(px(19.5))
                            .text_color(p.text_tertiary)
                            .child(t!("settingsWeb:entries.downloadsBackground.description")),
                    ),
            )
            .child(toggle)
            .into_any_element(),
    )
}

/// La partie entière : son titre, sa phrase, puis chaque section qui a quelque chose à montrer.
pub fn shared(window: &mut Window, cx: &mut Context<SettingsView>) -> AnyElement {
    let p = theme::palette();
    let mut sections: Vec<AnyElement> = Vec::new();
    if let Some(language) = settings_slot::render("interfaceLanguage", window, cx) {
        let body = div()
            .p_5()
            .child(label(t!("octaveShell:settings.languageLabel")))
            .child(language);
        sections.push(
            super::settings::scoped_section(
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
            super::settings::scoped_section(
                t!("octaveShell:settings.profiles"),
                t!("octaveShell:settings.profilesCaption"),
                "account",
                profiles,
            )
            .into_any_element(),
        );
    }
    sections.push(
        super::settings::scoped_section(
            t!("octaveShell:settings.startup"),
            t!("music:mode.startupCaption"),
            "device",
            startup(cx),
        )
        .into_any_element(),
    );
    if let Some(body) = transfers(window, cx) {
        sections.push(
            super::settings::scoped_section(
                t!("settingsWeb:groups.downloads.transfers"),
                String::new(),
                "device",
                body,
            )
            .into_any_element(),
        );
    }
    div()
        .mt_10()
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(18.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(p.text_primary)
                .child(t!("octaveShell:settings.shared")),
        )
        .child(
            div()
                .mt_1()
                .mb_5()
                .text_sm()
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(t!("octaveShell:settings.sharedLead")),
        )
        .children(sections)
        .into_any_element()
}
