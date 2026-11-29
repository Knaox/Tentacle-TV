//! Les types de l'échec d'une lecture (`problems/playbackDiagnosis.ts`,
//! `classifyProblem.ts`, `engineErrors.ts`, `problemDetails.ts` — shared) : ce
//! que `collect_playback_failure` lit et écrit, et rien de plus. Le reste de
//! `problems/` n'est pas porté : ces types sont préfixés pour lui laisser ses
//! noms (`RawProblem`, `ProblemFacts`…) le jour où il le sera.
//! ⚠️ Les noms de champs et les valeurs d'union traversent la porte.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

// Le refus des droits de lecture du compte (le `code` d'un 403 du serveur, ou
// le verdict du lecteur avant de rien demander) : celui du sujet de l'appareil.
use crate::playback::device::PlaybackRefusal;

/// `FailureKind` : ce qu'un adaptateur sait dire de l'échec, sans HTTP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackFailureKind {
    Network,
    Timeout,
    Tls,
    Cleartext,
    Decode,
    NotFound,
    Engine,
    Aborted,
}

/// `FailureMarker` : ce que l'app pose elle-même sur un échec qu'elle a constaté.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackFailureMarker {
    StartTimeout,
    /// Un saut pendant une conversion n'a rien ramené dans le délai.
    SeekTimeout,
    EngineFailed,
    SubtitleBurn,
    Bandwidth,
    NoMediaSource,
}

/// `FailureTarget` — ce qu'on joignait : le sens d'un 404 ou d'un 502 en dépend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum PlaybackFailureTarget {
    /// Une route du serveur Tentacle (`/api/…`).
    Tentacle,
    /// `/api/health` : l'adresse saisie est-elle un serveur Tentacle ?
    Health,
    /// Jellyfin, en direct ou par le relais du serveur (fiche, PlaybackInfo).
    Jellyfin,
    /// Le flux vidéo lui-même.
    Stream,
    /// La page d'une extension.
    Extension,
    /// Jellyfin joint PAR LE RELAIS du serveur Tentacle : une réponse vient
    /// de Jellyfin, une panne de transport accuse le serveur.
    Relayed,
}

/// `EngineFailure` : l'erreur d'un moteur, traduite par son adaptateur.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaybackEngineFailure {
    #[serde(default)]
    #[ts(optional = nullable)]
    pub status: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub kind: Option<PlaybackFailureKind>,
    /// Le nom du moteur, pour « Détails ».
    pub engine: String,
    /// Le code natif, tel quel.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub code: Option<String>,
    /// Le message brut.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub message: Option<String>,
}

/// Un échec signalé au lecteur : le moteur, une requête, ou un constat de l'app.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "from", rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackFailure {
    Engine {
        failure: PlaybackEngineFailure,
    },
    /// `error` : l'erreur de la requête telle qu'elle se sérialise (une
    /// chaîne, ou un objet qui porte `status`, `message`, `name`).
    Request {
        #[serde(default)]
        #[ts(type = "unknown")]
        error: Value,
        target: PlaybackFailureTarget,
        #[serde(default)]
        #[ts(optional = nullable)]
        request: Option<String>,
    },
    Marker {
        marker: PlaybackFailureMarker,
        #[serde(default, rename = "jellyfinErrorCode")]
        #[ts(optional = nullable)]
        jellyfin_error_code: Option<String>,
    },
    /// Les droits de lecture du compte refusent (le lecteur l'a jugé, ou le
    /// serveur l'a dit).
    Refusal {
        refusal: PlaybackRefusal,
    },
    /// Le fichier gardé sur l'appareil n'y est plus.
    MissingFile,
}

/// `RawProblem`, pour ce que `collect_playback_failure` en écrit : le
/// contexte de lecture (démarrée, convertie, hors ligne…) s'ajoute ensuite,
/// côté diagnostic. Un champ que la règle n'écrit pas est ABSENT.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields)]
pub struct PlaybackRawProblem {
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<PlaybackRefusal>,
    /// `ErrorCode` de PlaybackInfo (« NoCompatibleStream », « NotAllowed »…).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jellyfin_error_code: Option<String>,
}

/// `ProblemFacts`, pour ce que `collect_playback_failure` en écrit : ce qui
/// ira dans « Détails ».
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields)]
pub struct PlaybackProblemFacts {
    /// Le statut HTTP de la réponse en échec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<f64>,
    /// Le moteur de lecture (« mpv », « AVPlayer », « ExoPlayer », « hls.js », « HTML5 »).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    /// Le code natif (« -1009 », « 2001 », « MEDIA_ERR_DECODE »).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Le `ErrorCode` de PlaybackInfo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jellyfin_error_code: Option<String>,
    /// Ce qu'on demandait (« POST /Items/…/PlaybackInfo »), sans jeton.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    /// Le message brut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// `CollectedFailure`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaybackCollectedFailure {
    pub raw: PlaybackRawProblem,
    pub facts: PlaybackProblemFacts,
}

/// Une version du titre (`MediaSource`) : seul son identifiant est lu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields)]
pub struct PlaybackVersionSource {
    pub id: Option<String>,
}

/// Un palier de qualité : sa clé, et le débit qu'il impose (`null` : la
/// lecture directe).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiagnosisQualityPreset {
    pub key: String,
    pub bitrate: Option<f64>,
}
