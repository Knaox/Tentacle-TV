//! CE QUE LE LECTEUR DIT : des faits, jamais une décision. Il les redonne quand ils changent — la position quatre fois
//! par seconde au plus, un bord (pause, attente, première image, fin) aussitôt.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::order::PlayerSubtitle;

/// Où en est le flux ouvert.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerPhase {
    /// Rien d'ouvert.
    #[default]
    Idle,
    /// Le flux s'ouvre.
    Loading,
    /// Ouvert, en lecture ou en pause.
    Ready,
    /// Arrivé au bout.
    Ended,
    /// Plus rien ne viendra de ce flux (`fault`).
    Failed,
}

/// Une position (temps du lecteur, secondes) et l'heure de l'appareil où elle était vraie (ms, celle de `Date.now()`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerSample {
    pub position_seconds: f64,
    pub at_ms: f64,
}

/// L'état du lecteur à cet instant. Les temps sont ceux du LECTEUR, en secondes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PlayerFacts {
    pub phase: PlayerPhase,
    /// Une première image a été montrée depuis l'ouverture.
    pub started: bool,
    pub paused: bool,
    /// Il attend des données.
    pub buffering: bool,
    /// Un saut est en vol.
    pub seeking: bool,
    /// `null` : pas encore connue — jamais 0 à sa place.
    pub position_seconds: Option<f64>,
    pub duration_seconds: Option<f64>,
    /// Où le dernier saut l'envoyait, quand il se déplace aussi sans ordre du moteur (la barre, les flèches du bureau).
    /// Il n'en juge pas : le moteur retient l'endroit jusqu'à ce que le film y avance (`aim`).
    #[ts(optional = nullable)]
    pub aimed_seconds: Option<f64>,
    /// La mesure la plus juste de sa position, avec son heure : ce qu'une salle « Regarder ensemble » compare. Absente :
    /// `positionSeconds`, à la réception.
    #[ts(optional = nullable)]
    pub sample: Option<PlayerSample>,
    /// Ce que le flux reçoit en ce moment, en bits/s ; 0 : sa réserve est pleine, ou il ne sait pas.
    pub input_bps: f64,
    /// Pourquoi il a échoué (`phase: failed`).
    #[ts(optional = nullable)]
    pub fault: Option<PlayerFault>,
}

impl Default for PlayerFacts {
    fn default() -> Self {
        Self {
            phase: PlayerPhase::Idle,
            started: false,
            paused: true,
            buffering: false,
            seeking: false,
            position_seconds: None,
            duration_seconds: None,
            aimed_seconds: None,
            sample: None,
            input_bps: 0.0,
            fault: None,
        }
    }
}

/// Le flux s'arrête-t-il loin de la fin du film ? mpv, comme le lecteur du système, dit « fin » d'une connexion perdue
/// pour de bon : ce qui était en réserve est lu, et rien ne vient plus. La marge laisse finir un fichier dont la durée est
/// mal écrite.
pub(super) fn cut_short(position: Option<f64>, duration: Option<f64>) -> bool {
    match (position, duration) {
        (Some(at), Some(end)) => end - at > 60.0 && at < end * 0.9,
        _ => false,
    }
}

impl PlayerFacts {
    /// La lecture avance vraiment.
    pub fn is_playing(&self) -> bool {
        self.phase == PlayerPhase::Ready && !self.paused && !self.buffering
    }
}

/// Un échec du lecteur, dans ses mots : le moteur les traduit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerFault {
    /// L'ouverture a été remplacée par une autre : rien à dire.
    Replaced,
    /// Le fichier d'un titre gardé n'est plus là.
    MissingFile,
    /// Le lecteur lui-même n'a pas pu naître.
    EngineFailed,
    /// Le flux s'est arrêté loin de la fin, sans erreur : la connexion s'est perdue.
    StreamLost,
    /// mpv : son code (`mpv_error`), ou son message.
    Mpv {
        #[serde(default)]
        #[ts(optional = nullable)]
        code: Option<i64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        message: Option<String>,
    },
    /// Le lecteur du système : l'objet d'erreur de react-native-video, tel quel.
    System {
        #[ts(type = "unknown")]
        error: Value,
    },
}

/// Une piste vue par le lecteur.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PlayerListedTrack {
    /// Son identifiant chez ce lecteur : il lui est rendu tel quel dans un ordre.
    pub id: String,
    pub language: Option<String>,
    pub title: Option<String>,
    pub codec: Option<String>,
    pub forced: bool,
    pub default: bool,
    /// Ajoutée depuis un fichier à part : sa clé (`files`).
    #[ts(optional = nullable)]
    pub file: Option<String>,
}

/// Les pistes du flux ouvert, dès que le lecteur les connaît, puis à chaque changement.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PlayerTracks {
    pub audio: Vec<PlayerListedTrack>,
    pub subtitles: Vec<PlayerListedTrack>,
    /// La piste qu'on entend.
    pub audio_on: Option<String>,
    pub subtitle_on: PlayerSubtitle,
    /// La largeur de l'image, en pixels.
    pub width: Option<f64>,
}

/// Un fait ponctuel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerNotice {
    FirstFrame,
    /// Un saut a atterri, à cet instant (temps du lecteur).
    SeekLanded {
        seconds: f64,
    },
    /// La lecture a repris ou s'est arrêtée, d'où que vienne le geste (touche média, casque débranché).
    PauseChanged,
    Ended,
    /// La réponse à `checkStream` : la réserve a atteint la fin du flux, et jusqu'où elle va.
    #[serde(rename_all = "camelCase")]
    StreamChecked {
        #[serde(default)]
        #[ts(optional = nullable)]
        ended: Option<bool>,
        #[serde(default)]
        #[ts(optional = nullable)]
        until_seconds: Option<f64>,
    },
}

/// Un rapport : ce qui a changé depuis le précédent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, optional_fields = nullable)]
pub struct PlayerReport {
    /// L'ouverture dont il parle (`PlayerLoad.load`).
    #[ts(optional = false)]
    pub load: u32,
    pub facts: Option<PlayerFacts>,
    pub tracks: Option<PlayerTracks>,
    #[ts(optional = false)]
    pub notices: Vec<PlayerNotice>,
}

#[cfg(test)]
mod tests {
    use super::cut_short;

    #[test]
    fn a_stream_that_stops_far_from_the_end_was_cut() {
        assert!(cut_short(Some(36.0), Some(240.0)));
        assert!(cut_short(Some(3_000.0), Some(7_200.0)));
        // La vraie fin, une durée un peu fausse, un générique coupé : le film est fini.
        assert!(!cut_short(Some(7_199.0), Some(7_200.0)));
        assert!(!cut_short(Some(6_900.0), Some(7_200.0)));
        // Court, ou inconnu : on ne devine pas.
        assert!(!cut_short(Some(20.0), Some(60.0)));
        assert!(!cut_short(None, Some(240.0)) && !cut_short(Some(36.0), None));
    }
}
