//! Les types de la reprise des téléviseurs (`playbackRecovery.ts`, tv-core) :
//! ce que le crochet de l'app observe, et ce que la décision rend.
//! ⚠️ Les noms de champs et les valeurs d'union traversent la porte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::network_shortfall::NetworkShortfall;

/// `Health` : la joignabilité d'un serveur, telle que sondée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum RecoveryHealth {
    Ok,
    Down,
    Unknown,
}

/// `TroubleCause` — ce qui manque : Jellyfin (la source), Tentacle (proxy ou
/// service), le réseau sans plus de précision (source perdue), un réseau
/// MESURÉ trop lent, un arrêt sans coupable connu (`stall`), ou un
/// transcodage qui n'avance plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum RecoveryCause {
    Media,
    Tentacle,
    Network,
    Slow,
    Stall,
    Transcode,
}

/// `Culprit` : le serveur à terre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum RecoveryCulprit {
    Media,
    Tentacle,
}

impl From<RecoveryCulprit> for RecoveryCause {
    fn from(culprit: RecoveryCulprit) -> Self {
        match culprit {
            RecoveryCulprit::Media => Self::Media,
            RecoveryCulprit::Tentacle => Self::Tentacle,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export)]
pub enum RecoveryPhase {
    None,
    /// Un serveur ne répond plus, la lecture continue. `ahead` : secondes
    /// chargées ; `streamAffected` : le flux en dépend (chemin du flux à
    /// terre) — sinon, Tentacle seul, sous un flux direct qui n'en dépend pas.
    Degraded {
        cause: RecoveryCulprit,
        ahead: f64,
        since: f64,
        #[serde(rename = "streamAffected")]
        stream_affected: bool,
    },
    /// Le serveur transcode lentement : rien de bloquant, ni relance ni panneau.
    Transcoding {
        since: f64,
    },
    /// La lecture est arrêtée ; elle reprendra seule au retour du serveur.
    /// `network` (ici et plus bas) : la mesure, quand c'est le réseau qui ne
    /// suit pas (`slow`).
    Waiting {
        cause: RecoveryCause,
        since: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        network: Option<NetworkShortfall>,
    },
    /// Relance du flux en cours.
    Recovering {
        cause: RecoveryCause,
        since: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        network: Option<NetworkShortfall>,
    },
    /// Serveur joignable, relances vaines — ou un transcodage sans aucune
    /// progression depuis deux minutes : la main à l'utilisateur.
    Stuck {
        cause: RecoveryCause,
        since: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        network: Option<NetworkShortfall>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RecoveryInput {
    pub now: f64,
    /// Première image affichée. Avant, l'écran de chargement s'en charge.
    pub started: bool,
    pub paused: bool,
    pub ended: bool,
    /// Le lecteur n'avance plus faute de données, depuis.
    pub stalled_since: Option<f64>,
    /// Une erreur du lecteur prise en charge (source perdue), depuis.
    pub lost_since: Option<f64>,
    /// Un incident gardé ouvert par une relance (le rechargement voulu n'est
    /// pas un arrêt), jusqu'à ce que la lecture avance de nouveau, depuis.
    pub open_since: Option<f64>,
    /// Secondes chargées devant la tête de lecture.
    pub ahead: f64,
    /// Ce qui est chargé ne grossit plus alors que la lecture avance, depuis.
    pub starving_since: Option<f64>,
    /// Joignabilité CONFIRMÉE de Tentacle (sonde de l'application).
    pub tentacle: RecoveryHealth,
    /// Dernière sonde du chemin du flux : Jellyfin en direct, ou par le proxy.
    pub source: RecoveryHealth,
    /// Qui manque quand le chemin du flux est à terre.
    pub source_culprit: Option<RecoveryCulprit>,
    pub source_checked_at: Option<f64>,
    /// Une sonde est en vol.
    pub probing: bool,
    /// Le chemin du flux vu à terre pendant l'incident en cours : depuis, et qui.
    pub down_since: Option<f64>,
    pub down_what: Option<RecoveryCulprit>,
    /// Une relance en vol, ou dont le flux n'a pas encore avancé.
    pub restarting: bool,
    pub last_restart_at: Option<f64>,
    /// Relances vaines (ratées, ou suivies d'aucune progression) dans l'incident.
    pub vain_restarts: f64,
    /// Le flux est un TRANSCODAGE du serveur (ni lecture directe, ni PrismCore).
    pub transcoding: bool,
    /// Dernier signe de progression : la position qui avance, la mémoire qui grossit.
    pub last_progress_at: Option<f64>,
    /// Le réseau mesuré et ce que le flux demande, en b/s (`network_shortfall`).
    pub measured_bps: Option<f64>,
    pub needed_bps: Option<f64>,
    /// « Réessayer » demandé, pas encore servi : la relance part dès que le chemin répond.
    pub retry_asked: bool,
    /// Dernier rechargement de la MÊME session d'un transcodage (`reload`).
    pub last_reload_at: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RecoveryDecision {
    pub phase: RecoveryPhase,
    pub probe: bool,
    /// Une session NEUVE (le serveur repart de zéro).
    pub restart: bool,
    /// Recharger la MÊME session d'un transcodage — AVPlayer qui n'attend
    /// plus rien. Absent hors de ce cas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reload: Option<bool>,
}
