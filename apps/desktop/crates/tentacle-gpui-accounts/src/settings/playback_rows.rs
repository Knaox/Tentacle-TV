//! Lecture › « Intros, résumés et génériques » : le MODE (`PlaybackPresetPicker.tsx`) — trois
//! tuiles qu'on choisit (« Par défaut », « Me proposer », « Faire tout seul ») et « Personnalisé »,
//! un CONSTAT qui ne paraît que lorsqu'on y est (on y tombe en touchant un réglage fin). Le
//! document de la lecture et la règle des modes sont au moteur (`accounts/playbackPrefs`).
use gpui::{AnyElement, Context, IntoElement};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, Client, PlaybackPrefsAnswer, PlaybackPrefsIntent, PlaybackPrefsView, PlaybackPreset,
};
use tentacle_gpui_kit::engine::{self, Refused};
use tentacle_gpui_kit::i18n;

use super::controls::{ChoiceTile, choice_tiles};
use super::page::SettingsPage;

fn preset_id(preset: PlaybackPreset) -> &'static str {
    match preset {
        PlaybackPreset::Default => "default",
        PlaybackPreset::Manual => "manual",
        PlaybackPreset::Automatic => "automatic",
        PlaybackPreset::Custom => "custom",
    }
}

fn preset_of(id: &str) -> Option<PlaybackPreset> {
    Some(match id {
        "default" => PlaybackPreset::Default,
        "manual" => PlaybackPreset::Manual,
        "automatic" => PlaybackPreset::Automatic,
        _ => return None,
    })
}

/// `PRESET_LABEL_KEYS`, `PRESET_HINT_KEYS` (shared `playbackPresets.ts`).
fn words(id: &str) -> (String, String) {
    let stem = match id {
        "default" => "playbackModeDefault",
        "manual" => "playbackModeManual",
        "automatic" => "playbackModeAutomatic",
        _ => "playbackModeCustom",
    };
    (
        i18n::tr(&format!("preferences:{stem}")),
        i18n::tr(&format!("preferences:{stem}Hint")),
    )
}

/// Les réglages et le mode du compte ; un refus (hors ligne) laisse les lignes sans contrôle.
pub async fn read_playback(client: Client) -> Result<PlaybackPrefsView, Refused> {
    let intent = AccountsIntent::Playback(PlaybackPrefsIntent::PlaybackPrefs);
    match client.ask(intent).await? {
        AccountsAnswer::Playback(PlaybackPrefsAnswer::PlaybackPrefs(view)) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

impl SettingsPage {
    /// Les tuiles du mode ; `None` tant que le mode n'est pas lu.
    pub(super) fn playback_mode(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let preset = self.docs.playback.get()?.preset;
        let mut ids = vec!["default", "manual", "automatic"];
        if preset == PlaybackPreset::Custom {
            ids.push("custom");
        }
        let tiles = ids
            .into_iter()
            .map(|id| {
                let (label, hint) = words(id);
                ChoiceTile {
                    id,
                    label: label.into(),
                    hint: Some(hint.into()),
                    icon: None,
                    preview: Some(super::playback_mini::playback_mini(id)),
                }
            })
            .collect();
        let page = cx.entity().downgrade();
        Some(
            choice_tiles("playbackMode", preset_id(preset), tiles, move |id| {
                let page = page.clone();
                Box::new(move |_, _, cx| {
                    // « Personnalisé » est un constat, pas un choix.
                    let Some(chosen) = preset_of(id) else { return };
                    let client = engine::client(cx);
                    page.update(cx, |page, cx| {
                        if let Some(mut view) = page.docs.playback.get().cloned() {
                            view.preset = chosen;
                            page.docs.playback.set(view);
                        }
                        cx.notify();
                        cx.spawn(async move |page, cx| {
                            let intent =
                                AccountsIntent::Playback(PlaybackPrefsIntent::PlaybackPreset { preset: chosen });
                            let kept = match client.ask(intent).await {
                                Ok(AccountsAnswer::Playback(PlaybackPrefsAnswer::PlaybackPreset(view))) => Some(*view),
                                _ => None,
                            };
                            let _ = page.update(cx, |page, cx| {
                                if let Some(kept) = kept {
                                    page.docs.playback.set(kept);
                                }
                                cx.notify();
                            });
                        })
                        .detach();
                    })
                    .ok();
                })
            })
            .into_any_element(),
        )
    }
}
