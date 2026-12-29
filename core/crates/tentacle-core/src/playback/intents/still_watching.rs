//! Sur la porte : « Vous regardez encore ? » TENU par le cœur — le réglage du
//! compte (copie locale dans le stockage de l'app, écriture poussée au compte,
//! relecture), l'essai armé depuis les Réglages, et le battement du minuteur
//! qui joue l'un et l'autre.
//!
//! Dans les deux modes : avec un serveur Tentacle, sa route
//! `/api/preferences/still-watching` (et sa capacité `playback.stillWatching`,
//! sans laquelle la fonction se tait) ; en direct, le rangement du compte chez
//! Jellyfin. Hors ligne, la copie locale répond.
//!
//! La SESSION du minuteur reste au client, comme pour `stillWatchingStep`
//! (le pas pur, `recovery.rs`) : il la rend à chaque battement. Ce que le cœur
//! change de lui-même se dit par les évènements `stillWatchingSettings` et
//! `stillWatchingTrial`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::session;
use crate::playback::still_watching::{
    self, PlaybackStillWatchingBeat, PlaybackStillWatchingTrialView, PlaybackStillWatchingView,
    PlaybackStillWatchingWrite, StillWatchingSession,
};

/// Les choix des Réglages, chacun avec sa clé de libellé et son compte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StillWatchingChoices {
    pub after: Vec<still_watching::StillWatchingChoice>,
    pub countdown: Vec<still_watching::StillWatchingChoice>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackStillWatchingIntent {
    /// Les choix offerts, dits en mots (`stillWatchingChoices.ts`) : « Demander après » (1 h,
    /// 1 h 30, 2 h, 3 h) et « Temps pour répondre » (10 s, 30 s, 1 minute).
    #[serde(rename = "stillWatchingChoices")]
    StillWatchingChoices,
    /// Le réglage, tel que la copie locale le dit — sans réseau.
    #[serde(rename = "stillWatchingSettings")]
    StillWatchingSettings,
    /// Aligne la copie locale sur le compte (ce que fait un écran en se
    /// montant) : relue au plus une fois par demi-minute une fois prouvée,
    /// éteinte face à un serveur qui ne déclare pas la fonction. `force` : un
    /// autre appareil du compte vient de changer le réglage.
    #[serde(rename = "syncStillWatching")]
    SyncStillWatching {
        #[serde(default)]
        #[ts(optional = nullable)]
        force: Option<bool>,
    },
    /// Change le réglage : les champs de `patch` (`enabled`, `afterMs`,
    /// `countdownMs`) ; un champ illisible retombe sur son défaut.
    #[serde(rename = "setStillWatching")]
    SetStillWatching {
        #[ts(type = "unknown")]
        patch: Value,
    },
    /// La copie locale a pu changer ailleurs (Android TV : après
    /// l'hydratation du stockage natif) : la relire.
    #[serde(rename = "rehydrateStillWatching")]
    RehydrateStillWatching,
    /// Un essai attend-il la prochaine lecture ?
    #[serde(rename = "stillWatchingTrial")]
    StillWatchingTrial,
    /// « Essayer » : arme UN essai (réarmer repart de zéro). Armer est un
    /// geste : le client repart d'une session vierge.
    #[serde(rename = "armStillWatchingTrial")]
    ArmStillWatchingTrial,
    /// Renonce à l'essai.
    #[serde(rename = "cancelStillWatchingTrial")]
    CancelStillWatchingTrial,
    /// Un battement du minuteur (toutes les secondes, et à l'échéance de la
    /// question) : l'essai et le réglage sont ceux que le cœur tient, l'heure
    /// la sienne. `session` absente : une session vierge.
    #[serde(rename = "stillWatchingBeat")]
    StillWatchingBeat {
        #[serde(default)]
        #[ts(optional = nullable)]
        session: Option<StillWatchingSession>,
        playing: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackStillWatchingAnswer {
    #[serde(rename = "stillWatchingChoices")]
    StillWatchingChoices(StillWatchingChoices),
    #[serde(rename = "stillWatchingSettings")]
    StillWatchingSettings(PlaybackStillWatchingView),
    #[serde(rename = "syncStillWatching")]
    SyncStillWatching(PlaybackStillWatchingView),
    #[serde(rename = "setStillWatching")]
    SetStillWatching(PlaybackStillWatchingWrite),
    #[serde(rename = "rehydrateStillWatching")]
    RehydrateStillWatching(PlaybackStillWatchingView),
    #[serde(rename = "stillWatchingTrial")]
    StillWatchingTrial(PlaybackStillWatchingTrialView),
    #[serde(rename = "armStillWatchingTrial")]
    ArmStillWatchingTrial(PlaybackStillWatchingTrialView),
    #[serde(rename = "cancelStillWatchingTrial")]
    CancelStillWatchingTrial(PlaybackStillWatchingTrialView),
    #[serde(rename = "stillWatchingBeat")]
    StillWatchingBeat(PlaybackStillWatchingBeat),
}

pub async fn handle(
    context: &CoreContext,
    intent: PlaybackStillWatchingIntent,
) -> Result<PlaybackStillWatchingAnswer, Refusal> {
    use PlaybackStillWatchingAnswer as A;
    use PlaybackStillWatchingIntent as I;
    Ok(match intent {
        I::StillWatchingChoices => A::StillWatchingChoices(StillWatchingChoices {
            after: still_watching::still_watching_after_choices().to_vec(),
            countdown: still_watching::still_watching_countdown_choices().to_vec(),
        }),
        I::StillWatchingSettings => A::StillWatchingSettings(still_watching::still_watching_settings(context).await),
        I::SyncStillWatching { force } => {
            A::SyncStillWatching(still_watching::sync_still_watching(context, force == Some(true)).await)
        }
        I::SetStillWatching { patch } => A::SetStillWatching(still_watching::set_still_watching(context, &patch).await),
        I::RehydrateStillWatching => A::RehydrateStillWatching(still_watching::rehydrate_still_watching(context).await),
        I::StillWatchingTrial => A::StillWatchingTrial(still_watching::still_watching_trial(context)),
        I::ArmStillWatchingTrial => {
            // Armer est un geste : le compte d'un film qu'on vient de fermer ne doit pas avancer la question.
            session::forget_presence(context);
            A::ArmStillWatchingTrial(still_watching::arm_still_watching_trial_now(context))
        }
        I::CancelStillWatchingTrial => {
            A::CancelStillWatchingTrial(still_watching::cancel_still_watching_trial(context))
        }
        I::StillWatchingBeat { session, playing } => {
            A::StillWatchingBeat(still_watching::still_watching_beat(context, session, playing).await)
        }
    })
}
