//! LA QUALITÉ D'UN TITRE GARDÉ : on lit le fichier de l'appareil, sans réseau. Rien n'y est à choisir, et on le dit — un
//! bouton qui disparaît laisse chercher.

use gpui::{AnyElement, App, IntoElement, Styled, Window};
use tentacle_client::SourceResolution;
use tentacle_gpui_kit::{Icon, t};

use crate::chrome::choice::{Words, choice, state};
use crate::chrome::quality::resolution_label;

/// Le fichier d'origine, ou une version allégée.
pub(super) fn kept_label(light: bool) -> String {
    if light {
        t!("player:chrome.choices.keptLight")
    } else {
        t!("player:chrome.choices.original")
    }
}

pub(super) fn kept_rows(
    light: bool,
    definition: Option<SourceResolution>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let detail = if light {
        t!("player:chrome.choices.keptLightDetail")
    } else {
        t!("player:chrome.choices.originalDetail")
    };
    let words = Words {
        title: kept_label(light).into(),
        detail: Some(detail.into()),
        marks: definition.map(resolution_label).into_iter().collect(),
        side: None,
    };
    let why = state(
        Icon::HardDrive,
        t!("player:chrome.choices.kept"),
        t!("player:chrome.choices.keptDetail"),
    );
    // Ce n'est pas un bouton : la main ne s'y change pas.
    let row = choice("player-quality-kept", true, words, window, cx).cursor_default();
    vec![why.into_any_element(), row.into_any_element()]
}
