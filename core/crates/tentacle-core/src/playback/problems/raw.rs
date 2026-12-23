//! Ce qu'on sait d'un échec, brut (`RawProblem` de `classifyProblem.ts`, `ProblemFacts` de
//! `problemDetails.ts`, `StreamProbe` de `diagnose.ts`) : ce que les adaptateurs rassemblent, ce que
//! les sondes ajoutent, et ce qui ira dans « Détails ». Les noms courts que `recovery` leur avait
//! laissés (`PlaybackRawProblem`, `PlaybackProblemFacts` n'en portent que la part du signalement).
//! Un champ absent est ABSENT, jamais `null`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::types::ProblemValue;
use crate::playback::device::PlaybackRefusal;
use crate::playback::recovery::{
    PlaybackFailureKind, PlaybackFailureMarker, PlaybackFailureTarget, PlaybackProblemFacts, PlaybackRawProblem,
};

/// `Reachability` : la sonde des serveurs au moment de l'échec — `backend` (le serveur Tentacle ne
/// répond pas), `jellyfin` (lui répond, pas Jellyfin derrière), `network` (l'appareil n'a pas de
/// réseau), `timeout` (rien n'arrive à temps).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ProblemReachability")]
pub enum Reachability {
    Ok,
    Backend,
    Jellyfin,
    Network,
    Timeout,
}

/// `RawProblem` : l'échec, son contexte de lecture et ce que les sondes en disent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct RawProblem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// `TypeError`, `AbortError`, `TimeoutError`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<PlaybackFailureKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marker: Option<PlaybackFailureMarker>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<PlaybackFailureTarget>,
    /// Le refus des droits de lecture du compte : il prime sur tout le reste.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<PlaybackRefusal>,
    /// `ErrorCode` de PlaybackInfo (« NoCompatibleStream », « NotAllowed », « RateLimitExceeded »).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jellyfin_error_code: Option<String>,
    /// L'appareil se sait sans réseau.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_offline: Option<bool>,
    /// La lecture avait affiché sa première image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started: Option<bool>,
    /// Le flux était converti par le serveur.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcoding: Option<bool>,
    /// Des sous-titres étaient incrustés par le serveur.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub burning_subtitles: Option<bool>,
    /// Lecture d'un fichier gardé sur l'appareil.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<bool>,
    /// Le compte peut-il faire convertir (`Policy.EnableVideoPlaybackTranscoding`) ?
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcode_allowed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reachability: Option<Reachability>,
    /// La sonde du flux a reçu une réponse 2xx : c'est sa LECTURE qui a échoué.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_answered: Option<bool>,
    /// La sonde du FICHIER source a reçu 404 : il n'est plus sur le disque du serveur.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_missing: Option<bool>,
}

impl From<PlaybackRawProblem> for RawProblem {
    fn from(raw: PlaybackRawProblem) -> Self {
        Self {
            status: raw.status,
            message: raw.message,
            name: raw.name,
            kind: raw.kind,
            marker: raw.marker,
            target: raw.target,
            refusal: raw.refusal,
            jellyfin_error_code: raw.jellyfin_error_code,
            ..Self::default()
        }
    }
}

/// La forme du flux (`stream` des faits).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ProblemStreamForm")]
pub enum StreamForm {
    Direct,
    Transcode,
    Local,
}

/// `ProblemFacts` : ce qu'on sait de l'échec quand il arrive — les lignes de « Détails ».
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct ProblemFacts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<f64>,
    /// La réponse de la sonde du fichier source (404 : plus sur le disque).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_status: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    /// Le code natif (« -1009 », « 2001 »), texte ou nombre.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<ProblemValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jellyfin_error_code: Option<String>,
    /// Ce qu'on demandait (« POST /Items/…/PlaybackInfo »), sans jeton.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<StreamForm>,
    /// L'application et sa version (« Tentacle desktop 1.50.0 »).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
}

impl From<PlaybackProblemFacts> for ProblemFacts {
    fn from(facts: PlaybackProblemFacts) -> Self {
        Self {
            status: facts.status,
            engine: facts.engine,
            code: facts.code.map(ProblemValue::Text),
            jellyfin_error_code: facts.jellyfin_error_code,
            request: facts.request,
            message: facts.message,
            ..Self::default()
        }
    }
}

/// `StreamProbe` : ce qu'un octet demandé au flux (ou au fichier source) a rapporté.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields, rename = "ProblemStreamProbe")]
pub struct StreamProbe {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<PlaybackFailureKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<PlaybackRefusal>,
}

/// Un drapeau facultatif lu comme JavaScript le lit (`if (raw.started)`).
pub(super) fn is(flag: Option<bool>) -> bool {
    flag == Some(true)
}
