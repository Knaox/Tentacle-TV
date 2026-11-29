//! LES RÉGLAGES DE LECTURE DU COMPTE pour l'écran des réglages — `playbackPresets.ts`
//! (shared) et le magasin du web : les trois modes qu'on CHOISIT (« Par défaut », « Me
//! proposer », « Faire tout seul »), le constat « Personnalisé » (jamais écrit, LU : un seul
//! champ qui s'écarte suffit), et l'écriture d'un mode ou d'un réglage fin. Le document est
//! celui de la lecture (`playback`, `{ stored, settings }`) ; la règle des réglages est
//! `normalize_playback_settings`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::pref_shapes::{account_pref_shape, read_shaped_pref, write_shaped_pref};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::segments::{
    NextEpisodeSettings, PlaybackSettings, SegmentAction, SegmentSettings, default_playback_settings,
    normalize_playback_settings,
};

const DOCUMENT: &str = "playback";

/// Un mode ; `Custom` se lit, il ne s'écrit jamais.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackPreset {
    Default,
    Manual,
    Automatic,
    Custom,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlaybackPrefsIntent {
    /// Les réglages du compte et le mode qui les décrit.
    PlaybackPrefs,
    /// Choisir un mode (`Custom` refusé).
    PlaybackPreset { preset: PlaybackPreset },
    /// Écrire des réglages fins (normalisés d'abord).
    PlaybackWrite {
        #[ts(type = "unknown")]
        settings: Value,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackPrefsView {
    pub settings: PlaybackSettings,
    pub preset: PlaybackPreset,
}

/// La réponse : la vue après lecture ou écriture, sous le `type` de l'intention (la porte
/// lit un `type` sur chaque réponse).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackPrefsAnswer {
    PlaybackPrefs(Box<PlaybackPrefsView>),
    PlaybackPreset(Box<PlaybackPrefsView>),
    PlaybackWrite(Box<PlaybackPrefsView>),
}

impl PlaybackPrefsAnswer {
    pub fn view(self) -> PlaybackPrefsView {
        match self {
            Self::PlaybackPrefs(view) | Self::PlaybackPreset(view) | Self::PlaybackWrite(view) => *view,
        }
    }
}

pub const REFUSAL_PRESET_CUSTOM: &str = "accounts_playback_preset_custom";

fn segment(action: SegmentAction) -> SegmentSettings {
    SegmentSettings {
        action,
        ..default_playback_settings().intro
    }
}

/// Les réglages complets d'un mode (`presetSettings`) ; `None` pour « Personnalisé ».
pub fn preset_settings(preset: PlaybackPreset) -> Option<PlaybackSettings> {
    use SegmentAction::{Auto, Button};
    let base = default_playback_settings();
    let next = |auto: bool| NextEpisodeSettings {
        next_countdown: auto,
        next_auto_play: auto,
        ..base.next.clone()
    };
    Some(match preset {
        PlaybackPreset::Default => base,
        PlaybackPreset::Manual => PlaybackSettings {
            intro: segment(Button),
            outro: segment(Button),
            outro_film: segment(Button),
            recap: segment(Button),
            preview: segment(Button),
            next: next(false),
        },
        PlaybackPreset::Automatic => PlaybackSettings {
            intro: segment(Auto),
            outro: segment(Auto),
            outro_film: segment(Auto),
            recap: segment(Auto),
            preview: segment(Auto),
            next: next(true),
        },
        PlaybackPreset::Custom => return None,
    })
}

/// Le mode que ces réglages décrivent (`detectPreset`) : `Custom` dès qu'un champ s'écarte.
pub fn detect_preset(settings: &PlaybackSettings) -> PlaybackPreset {
    [
        PlaybackPreset::Default,
        PlaybackPreset::Manual,
        PlaybackPreset::Automatic,
    ]
    .into_iter()
    .find(|preset| preset_settings(*preset).as_ref() == Some(settings))
    .unwrap_or(PlaybackPreset::Custom)
}

fn view_of(settings: PlaybackSettings) -> PlaybackPrefsView {
    PlaybackPrefsView {
        preset: detect_preset(&settings),
        settings,
    }
}

/// `{ stored, settings }` → les réglages ; rien de gardé : ceux livrés.
fn settings_of(envelope: &Value) -> PlaybackSettings {
    match envelope.get("settings") {
        Some(settings) => normalize_playback_settings(settings),
        None => default_playback_settings(),
    }
}

async fn write(context: &CoreContext, settings: &PlaybackSettings) -> Result<PlaybackPrefsView, Refusal> {
    let shape = account_pref_shape(DOCUMENT).ok_or(Refusal(REFUSAL_PRESET_CUSTOM))?;
    let body = serde_json::to_value(settings).map_err(|_| Refusal("accounts_pref_invalid"))?;
    let written = write_shaped_pref(context, shape, &body).await?;
    Ok(view_of(settings_of(&written)))
}

pub async fn handle_playback_prefs(
    context: &CoreContext,
    intent: PlaybackPrefsIntent,
) -> Result<PlaybackPrefsAnswer, Refusal> {
    Ok(match intent {
        PlaybackPrefsIntent::PlaybackPrefs => {
            let shape = account_pref_shape(DOCUMENT).ok_or(Refusal(REFUSAL_PRESET_CUSTOM))?;
            let view = view_of(settings_of(&read_shaped_pref(context, shape).await?));
            PlaybackPrefsAnswer::PlaybackPrefs(Box::new(view))
        }
        PlaybackPrefsIntent::PlaybackPreset { preset } => {
            let settings = preset_settings(preset).ok_or(Refusal(REFUSAL_PRESET_CUSTOM))?;
            PlaybackPrefsAnswer::PlaybackPreset(Box::new(write(context, &settings).await?))
        }
        PlaybackPrefsIntent::PlaybackWrite { settings } => {
            let view = write(context, &normalize_playback_settings(&settings)).await?;
            PlaybackPrefsAnswer::PlaybackWrite(Box::new(view))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_modes_se_relisent_et_un_ecart_est_personnalise() {
        for preset in [
            PlaybackPreset::Default,
            PlaybackPreset::Manual,
            PlaybackPreset::Automatic,
        ] {
            let settings = preset_settings(preset).expect("mode");
            assert_eq!(detect_preset(&settings), preset);
        }
        let mut settings = preset_settings(PlaybackPreset::Manual).expect("mode");
        assert_eq!(settings.intro.action, SegmentAction::Button);
        assert!(!settings.next.next_auto_play);
        settings.intro.auto_delay_ms += 1.0;
        assert_eq!(detect_preset(&settings), PlaybackPreset::Custom);
        assert!(preset_settings(PlaybackPreset::Custom).is_none());
    }

    #[test]
    fn un_compte_qui_n_a_rien_garde_est_par_defaut() {
        let view = view_of(settings_of(&serde_json::json!({ "stored": false })));
        assert_eq!(view.preset, PlaybackPreset::Default);
    }
}
