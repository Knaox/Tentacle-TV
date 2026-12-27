//! LA LECTURE, telle qu'un téléphone la règle : ce que l'on fait d'une intro, l'épisode suivant, « Vous regardez
//! encore ? », la langue. Une demande, une vue ; le reste (délais, génériques) se règle sur l'ordinateur
//! et n'est jamais touché ici.
//!
//! HORS LIGNE : le dernier réglage lu reste sur l'appareil, par compte (`kept`). Un geste s'y applique tout de suite, le
//! lecteur le suit, et il part au compte à la lecture suivante — jamais écrasé d'ici là.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::accounts::device_prefs::account_key;
use crate::accounts::playback_prefs::{PlaybackPrefsIntent, handle_playback_prefs};
use crate::accounts::pref_shapes::{LANGUAGE, read_shaped_pref, write_shaped_pref};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::segments::{PlaybackSettings, SegmentAction, normalize_playback_settings};
use crate::playback::still_watching::{
    StillWatchingChoice, StillWatchingSettings, set_still_watching, still_watching_after_choices,
    still_watching_countdown_choices, still_watching_settings,
};

use super::device;

/// La copie de l'appareil : `{ account, settings, pending }`. ⚠️ Ne se renomme pas.
const KEPT_KEY: &str = "tentacle_playback_kept";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Kept {
    account: String,
    settings: PlaybackSettings,
    /// Un geste que le compte n'a pas encore pris.
    pending: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HandheldPlayback {
    /// L'intro et le résumé, d'un même geste.
    pub intros: SegmentAction,
    pub next_auto_play: bool,
    /// `null` : ce serveur ne sait pas le demander.
    pub still_watching: Option<HandheldStillWatching>,
    /// La langue du compte ; `null` : il n'en a pas choisi, ou on ne la connaît pas.
    pub language: Option<String>,
    /// Servi de la copie de l'appareil : le compte suivra au retour du réseau.
    pub kept: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HandheldStillWatching {
    pub settings: StillWatchingSettings,
    pub after: Vec<StillWatchingChoice>,
    pub countdown: Vec<StillWatchingChoice>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "setting", content = "value", rename_all = "camelCase")]
#[ts(export)]
pub enum HandheldPlaybackChange {
    Intros(SegmentAction),
    NextAutoPlay(bool),
    StillWatching(bool),
    StillWatchingAfter(f64),
    StillWatchingCountdown(f64),
    /// La langue de l'interface : ici, et sur le compte.
    Language(String),
}

async fn kept(context: &CoreContext) -> Option<Kept> {
    let account = account_key(context).ok()?;
    let kept: Kept = context.services.store.get_json(KEPT_KEY).await.ok().flatten()?;
    (kept.account == account).then_some(kept)
}

async fn keep(context: &CoreContext, settings: &PlaybackSettings, pending: bool) {
    let Ok(account) = account_key(context) else { return };
    let copy = Kept {
        account,
        settings: settings.clone(),
        pending,
    };
    // Stockage indisponible : le réglage vaut pour cette séance.
    let _ = context.services.store.set_json(KEPT_KEY, &copy).await;
}

/// Ce que l'appareil a gardé des réglages de lecture du compte : le lecteur s'en sert quand le compte ne répond pas.
pub async fn kept_settings(context: &CoreContext) -> Option<PlaybackSettings> {
    kept(context).await.map(|kept| kept.settings)
}

async fn push(context: &CoreContext, settings: &PlaybackSettings) -> Result<PlaybackSettings, Refusal> {
    let body = serde_json::to_value(settings).map_err(|_| Refusal("accounts_pref_invalid"))?;
    let intent = PlaybackPrefsIntent::PlaybackWrite { settings: body };
    Ok(handle_playback_prefs(context, intent).await?.view().settings)
}

/// Les réglages du compte, et s'ils viennent de la copie. Un geste en attente part d'abord : la lecture l'effacerait.
async fn settings(context: &CoreContext) -> Result<(PlaybackSettings, bool), Refusal> {
    let copy = kept(context).await;
    let told = match copy.as_ref().filter(|copy| copy.pending) {
        Some(copy) => push(context, &copy.settings).await,
        None => handle_playback_prefs(context, PlaybackPrefsIntent::PlaybackPrefs)
            .await
            .map(|answer| answer.view().settings),
    };
    match (told, copy) {
        (Ok(settings), copy) => {
            if copy.is_none_or(|copy| copy.pending || copy.settings != settings) {
                keep(context, &settings, false).await;
            }
            Ok((settings, false))
        }
        (Err(_), Some(copy)) => Ok((copy.settings, true)),
        (Err(refusal), None) => Err(refusal),
    }
}

async fn language(context: &CoreContext) -> Option<String> {
    let told = read_shaped_pref(context, &LANGUAGE).await.ok()?;
    told.get("language").and_then(Value::as_str).map(str::to_owned)
}

async fn view(context: &CoreContext, settings: PlaybackSettings, kept: bool) -> HandheldPlayback {
    let still = still_watching_settings(context).await;
    HandheldPlayback {
        intros: settings.intro.action,
        next_auto_play: settings.next.next_auto_play,
        still_watching: still.available.then(|| HandheldStillWatching {
            settings: still.settings,
            after: still_watching_after_choices().into(),
            countdown: still_watching_countdown_choices().into(),
        }),
        language: if kept { None } else { language(context).await },
        kept,
    }
}

pub async fn read(context: &CoreContext) -> Result<HandheldPlayback, Refusal> {
    let (settings, kept) = settings(context).await?;
    Ok(view(context, settings, kept).await)
}

pub async fn set(context: &CoreContext, change: HandheldPlaybackChange) -> Result<HandheldPlayback, Refusal> {
    use HandheldPlaybackChange as C;
    let (mut settings, _) = settings(context).await?;
    let mut pushed = true;
    match change {
        C::Intros(action) => {
            settings.intro.action = action;
            settings.recap.action = action;
            pushed = keep_and_push(context, &mut settings).await;
        }
        C::NextAutoPlay(on) => {
            settings.next.next_auto_play = on;
            pushed = keep_and_push(context, &mut settings).await;
        }
        C::StillWatching(on) => pushed = set_still_watching(context, &json!({ "enabled": on })).await.pushed,
        C::StillWatchingAfter(ms) => pushed = set_still_watching(context, &json!({ "afterMs": ms })).await.pushed,
        C::StillWatchingCountdown(ms) => {
            pushed = set_still_watching(context, &json!({ "countdownMs": ms })).await.pushed;
        }
        C::Language(language) => {
            // Ici d'abord : l'app parle déjà la nouvelle langue ; un compte injoignable ne la lui reprend pas.
            device::set(context, &device::DeviceSettingChange::Language(language.clone())).await?;
            pushed = write_shaped_pref(context, &LANGUAGE, &json!({ "language": language }))
                .await
                .is_ok();
        }
    }
    Ok(view(context, settings, !pushed).await)
}

/// Gardé d'abord, poussé ensuite ; vrai si le compte l'a pris.
async fn keep_and_push(context: &CoreContext, settings: &mut PlaybackSettings) -> bool {
    let body = serde_json::to_value(&*settings).unwrap_or(Value::Null);
    *settings = normalize_playback_settings(&body);
    keep(context, settings, true).await;
    let taken = push(context, settings).await.is_ok();
    if taken {
        keep(context, settings, false).await;
    }
    taken
}
