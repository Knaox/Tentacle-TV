//! La RÉPÉTITION ET L'ALÉATOIRE RETENUS par l'appareil (M-17, vague 4M : « il faut que la répétition soit gardée en
//! mémoire si l'utilisateur l'active et qu'il quitte l'application »). Le bureau ne reprenait que ce que la file en
//! cours portait : l'app quittée, la répétition retombait à « coupée ». Ici, chaque changement s'écrit dans le
//! stockage de l'appareil — la même clé et la même forme que le web et le mobile —, et le lancement le repose sur
//! la file vide. L'aléatoire retenu PAR PLAYLIST (D-49, `shuffle_memory.rs`) garde la main au lancement d'une
//! playlist : ceci n'est que l'état de départ de l'appareil.

use serde::{Deserialize, Serialize};

use crate::octave::queue::{QueueState, RepeatMode};

/// `{"shuffle":bool,"repeat":"off"|"all"|"one"}` — une clé qui traverse : jamais renommée.
pub const PLAY_MODES_KEY: &str = "tentacle_octave_play_modes";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayModes {
    pub shuffle: bool,
    pub repeat: RepeatMode,
}

/// Les modes d'une file.
pub fn of(q: &QueueState) -> PlayModes {
    PlayModes {
        shuffle: q.shuffle,
        repeat: q.repeat,
    }
}

/// Le texte gardé (`None` : illisible, ou rien). Une valeur inconnue ne casse rien : la répétition coupée.
pub fn parse(raw: Option<&str>) -> Option<PlayModes> {
    let value: serde_json::Value = serde_json::from_str(raw?).ok()?;
    let shuffle = value
        .get("shuffle")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let repeat = match value.get("repeat").and_then(serde_json::Value::as_str) {
        Some("all") => RepeatMode::All,
        Some("one") => RepeatMode::One,
        _ => RepeatMode::Off,
    };
    Some(PlayModes { shuffle, repeat })
}

/// Le texte à garder.
pub fn to_text(modes: PlayModes) -> String {
    serde_json::to_string(&modes).unwrap_or_default()
}

/// Pose les modes retenus sur la file, seulement si rien n'est en cours (une file posée entre-temps les porte
/// déjà) ; vrai s'ils ont changé quelque chose. PUR.
pub fn restore_into(q: &mut QueueState, modes: PlayModes) -> bool {
    if q.cursor >= 0 || of(q) == modes {
        return false;
    }
    q.shuffle = modes.shuffle;
    q.repeat = modes.repeat;
    true
}
