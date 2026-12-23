//! Lecture › « Intros, résumés et génériques » : le MODE — « Par défaut », « Me proposer », « Faire tout
//! seul », et « Personnalisé », un CONSTAT qui ne paraît que lorsqu'on y est (on y tombe en touchant un
//! réglage fin). Le document de la lecture et la règle des modes sont au moteur (`accounts/playbackPrefs`).
use gpui::{AnyElement, Context, IntoElement};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, Client, PlaybackPrefsAnswer, PlaybackPrefsIntent, PlaybackPrefsView, PlaybackPreset,
};
use tentacle_gpui_kit::engine::{self, Refused};
use tentacle_gpui_kit::i18n;

use super::page::SettingsPage;
use super::segmented::{Segment, segmented};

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
    /// La phrase du mode en cours et son choix ; `None` tant que le mode n'est pas lu.
    pub(super) fn playback_mode(&self, cx: &mut Context<Self>) -> Option<(String, AnyElement)> {
        let preset = self.docs.playback.get()?.preset;
        let mut ids = vec!["default", "manual", "automatic"];
        if preset == PlaybackPreset::Custom {
            ids.push("custom");
        }
        let segments = ids
            .into_iter()
            .map(|id| Segment {
                id,
                label: words(id).0.into(),
            })
            .collect();
        let page = cx.entity().downgrade();
        let choice = segmented("playbackMode", preset_id(preset), segments, move |id, _, cx| {
            // « Personnalisé » est un constat, pas un choix.
            if let Some(chosen) = preset_of(id) {
                page.update(cx, |page, cx| page.choose_preset(chosen, cx)).ok();
            }
        });
        Some((words(preset_id(preset)).1, choice.into_any_element()))
    }

    fn choose_preset(&mut self, chosen: PlaybackPreset, cx: &mut Context<Self>) {
        if let Some(mut view) = self.docs.playback.get().cloned() {
            view.preset = chosen;
            self.docs.playback.set(view);
        }
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = AccountsIntent::Playback(PlaybackPrefsIntent::PlaybackPreset { preset: chosen });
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
    }
}
