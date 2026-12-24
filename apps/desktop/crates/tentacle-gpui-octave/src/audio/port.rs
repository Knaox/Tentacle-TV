//! LE PORT AUDIO D'OCTAVE (repris de `tentacle-shell/src/octave/mod.rs`) — ce que chaque plateforme prête pour jouer la
//! musique sous l'interface : le web par un `<audio>` monté une fois
//! (`tentacle-web/src/octave/`), le bureau par une instance libmpv SANS vidéo
//! (`tentacle-desktop/src/octave/`). Ni `<video>` ni le `PlayerPort` du film :
//! la musique continue d'une page à l'autre, enchaîne et se précharge.
//!
//! Le contrat est celui du moteur Tentacle, à plat (`octave.engine` →
//! `octave.playerEngine`) :
//! 1. **Le port exécute, il ne décide rien.** Le moteur Tentacle dit quoi jouer,
//!    depuis où, quand passer au suivant ; le port applique ses ORDRES, dans
//!    l'ordre reçu (`AudioCommand` : le `OctaveEngineCommand` du moteur, tel
//!    quel) et lui RAPPORTE ce qu'il fait (`AudioNews` : son `EngineEvent`).
//! 2. **Tout se passe sur le fil de l'interface** : la plateforme relaie ce que
//!    dit son lecteur (fil de mpv, évènements du DOM) avant d'écrire le puits.
//! 3. **Une adresse est jouée telle quelle**, avec les en-têtes que le moteur a
//!    rendus pour elle (`AudioSource`) — jamais composée ici.

use std::rc::Rc;

use serde_json::Value;

/// Une source à jouer : l'adresse et ses en-têtes (jamais journalisés).
#[derive(Clone, Debug, PartialEq)]
pub struct AudioSource {
    pub url: String,
    pub headers: Vec<(String, String)>,
}

/// Un ordre du moteur Tentacle au moteur audio.
#[derive(Clone, Debug, PartialEq)]
pub enum AudioCommand {
    /// Jouer ce titre depuis `start_ms` (la lecture part d'elle-même).
    Play {
        track_key: String,
        source: AudioSource,
        start_ms: f64,
    },
    /// Le suivant à précharger (`None` : rien) — un enchaînement sans blanc s'il le sait.
    /// `crossfade_ms` : la « transition douce » vers lui, déjà décidée par le moteur Tentacle
    /// (0 : enchaînement ordinaire) — un vrai fondu enchaîné, les deux titres sonnent ensemble.
    SetNext {
        next: Option<(String, AudioSource)>,
        crossfade_ms: f64,
    },
    Pause,
    Resume,
    Stop,
    Seek {
        position_ms: f64,
    },
    SetVolume {
        volume: f64,
    },
    SetMuted {
        muted: bool,
    },
    /// Une source fraîche pour le titre en cours (expirée, refusée).
    SwapSource {
        track_key: String,
        source: AudioSource,
    },
}

/// Ce que le moteur audio dit de lui. `NeedSource` et `Remote` : la session média du système (pas
/// encore branchée dans GPUI) — le contrat du port reste entier.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub enum AudioNews {
    /// Son état : « idle », « loading », « playing », « paused », « buffering », « ended », « error ».
    State {
        status: &'static str,
        track_key: Option<String>,
        position_ms: f64,
        duration_ms: Option<f64>,
        volume: Option<f64>,
        muted: Option<bool>,
    },
    /// Il a enchaîné de lui-même sur le titre préchargé.
    Advanced {
        from_key: Option<String>,
        to_key: Option<String>,
    },
    /// La source du titre a expiré ou a été refusée : le moteur Tentacle en redemande une.
    NeedSource { track_key: String },
    /// Un contrôle du système (écran verrouillé, casque, touches média) : « play », « pause », « next »…
    Remote { command: &'static str },
}

impl AudioNews {
    /// Le `EngineEvent` du moteur Tentacle (`octave.playerEngine`).
    pub fn to_engine_event(&self) -> Value {
        match self {
            Self::State {
                status,
                track_key,
                position_ms,
                duration_ms,
                volume,
                muted,
            } => serde_json::json!({ "type": "state", "state": {
                "status": status, "trackKey": track_key, "positionMs": position_ms,
                "durationMs": duration_ms, "volume": volume, "muted": muted, "format": null } }),
            Self::Advanced { from_key, to_key } => {
                serde_json::json!({ "type": "advanced", "fromKey": from_key, "toKey": to_key })
            }
            Self::NeedSource { track_key } => serde_json::json!({ "type": "needSource", "trackKey": track_key }),
            Self::Remote { command } => serde_json::json!({ "type": "remote", "command": command }),
        }
    }
}

/// Le puits des nouvelles : la plateforme l'appelle sur le fil de l'interface.
pub type AudioSink = Rc<dyn Fn(AudioNews)>;

/// Le moteur audio d'une plateforme.
pub trait AudioPort {
    /// Exécute un ordre, sans bloquer (son effet se lit dans les nouvelles).
    fn command(&self, command: AudioCommand);
    /// Le volume et le muet à l'attache (le moteur Tentacle les reprend).
    fn initial(&self) -> (f64, bool);
    /// Le moteur ne résout pas un chemin ni ne joint un cookie (libmpv) : le moteur
    /// Tentacle lui donne des sources ABSOLUES avec leurs en-têtes.
    fn absolute_sources(&self) -> bool {
        false
    }
    /// Le niveau RMS du son QUI JOUE, en dBFS (-120 : silence) ; `None` hors lecture, ou si le moteur ne le
    /// mesure pas. Lu par la houle de l'écoute, cinq fois par seconde au plus.
    fn level(&self) -> Option<f64> {
        None
    }
}
