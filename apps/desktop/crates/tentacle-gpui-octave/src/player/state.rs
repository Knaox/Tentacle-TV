//! L'ÉTAT du lecteur d'Octave tel que l'écran le montre : l'instantané que le
//! moteur Tentacle rend (`OctavePlayerSnapshot`), la position (`PositionState`)
//! et la file (`QueueView` + ses entrées). Un contexte posé une fois par
//! `OctaveAudioHost` ; les composants lisent ses signaux, jamais un calcul.

use std::collections::HashMap;
use std::rc::Rc;

use serde_json::Value;

use crate::data::models::{AudioFormat, Track};

/// L'instantané du lecteur (champs que l'écran lit).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub current: Option<Track>,
    /// Le bouton Lecture/Pause le reflète AU CLIC.
    pub wants_play: bool,
    /// « idle », « starting », « playing », « paused », « stalled », « ended », « error ».
    pub phase: String,
    pub duration_ms: Option<f64>,
    pub volume: f64,
    pub muted: bool,
    /// Le format réellement décodé si le moteur l'a dit, sinon celui du titre.
    pub format: Option<AudioFormat>,
    /// La source en cours est la copie GARDÉE sur cet appareil.
    pub from_device: bool,
    /// « noSource » ou « engine ».
    pub error: Option<String>,
    /// « retrySoon » : « Lecture dans un instant… ».
    pub notice: Option<String>,
}

impl Snapshot {
    pub fn read(value: &Value) -> Self {
        let text = |name: &str| value.get(name).and_then(Value::as_str).unwrap_or_default().to_owned();
        Self {
            current: value.get("current").and_then(Track::from_value),
            wants_play: value.get("wantsPlay").and_then(Value::as_bool).unwrap_or(false),
            phase: text("phase"),
            duration_ms: value.get("durationMs").and_then(Value::as_f64),
            volume: value.get("volume").and_then(Value::as_f64).unwrap_or(1.0),
            muted: value.get("muted").and_then(Value::as_bool).unwrap_or(false),
            format: value
                .get("format")
                .and_then(|format| serde_json::from_value(format.clone()).ok()),
            from_device: value.get("fromDevice").and_then(Value::as_bool).unwrap_or(false),
            error: value.get("error").and_then(Value::as_str).map(str::to_owned),
            notice: value.get("notice").and_then(Value::as_str).map(str::to_owned),
        }
    }
}

/// La position : ce que le moteur dit, et quand il l'a dit (la barre glisse entre deux nouvelles).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Position {
    pub position_ms: f64,
    pub duration_ms: Option<f64>,
    pub running: bool,
}

impl Position {
    pub fn read(value: &Value) -> Self {
        Self {
            position_ms: value.get("positionMs").and_then(Value::as_f64).unwrap_or(0.0),
            duration_ms: value.get("durationMs").and_then(Value::as_f64),
            running: value.get("running").and_then(Value::as_bool).unwrap_or(false),
        }
    }
}

/// Une entrée de la file, par son `uid` (deux fois le même titre, deux entrées).
#[derive(Clone, Debug, PartialEq)]
pub struct QueueEntry {
    pub uid: String,
    pub track: Track,
    /// Un titre SUGGÉRÉ par la lecture continue (M-17) : marqué dans la file.
    pub suggested: bool,
}

/// La file, telle que l'écran la montre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueueShown {
    pub current: Option<QueueEntry>,
    pub user_queue: Rc<[QueueEntry]>,
    pub context_queue: Rc<[QueueEntry]>,
    /// Les titres que la lecture continue a mis au bout de la suite (M-17), dans leur ordre.
    pub suggestions: Rc<[QueueEntry]>,
    /// La clé i18n (espace `music`) du titre de la suite du contexte.
    pub context_title_key: String,
    pub shuffle: bool,
    /// « off », « all », « one ».
    pub repeat: String,
    /// D'où vient la file (`album:<id>`, `playlist:<id>`…).
    pub context_id: Option<String>,
}

impl QueueShown {
    /// Les prochains titres, dans l'ordre où ils joueront.
    pub fn coming(&self) -> impl Iterator<Item = &QueueEntry> {
        let next = self.user_queue.iter().chain(self.context_queue.iter());
        next.chain(self.suggestions.iter())
    }

    /// D'après la file VIVANTE du moteur (`octave.liveQueue` : la file, sa vue par `uid`).
    pub fn read(live: &Value) -> Self {
        let queue = live.get("queue").cloned().unwrap_or(Value::Null);
        let view = live.get("view").cloned().unwrap_or(Value::Null);
        let items: Vec<QueueEntry> = queue
            .get("items")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        let suggested = item.get("suggested").and_then(Value::as_bool).unwrap_or(false);
                        let mut track = Track::from_value(item.get("track")?)?;
                        // La marque de la rangée (`enrich::is_suggestion`) : jamais gardée hors ligne non plus.
                        if suggested {
                            track = track.suggested();
                        }
                        Some(QueueEntry {
                            uid: item.get("uid")?.as_str()?.to_owned(),
                            track,
                            suggested,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        // La suite d'une playlist de 1 500 titres : chercher chacun d'un bout à l'autre prenait dix millisecondes.
        let by_uid: HashMap<&str, &QueueEntry> = items.iter().rev().map(|item| (item.uid.as_str(), item)).collect();
        let entry = |uid: &Value| by_uid.get(uid.as_str()?).map(|item| QueueEntry::clone(item));
        let entries = |name: &str| -> Rc<[QueueEntry]> {
            view.get(name)
                .and_then(Value::as_array)
                .map(|uids| uids.iter().filter_map(entry).collect())
                .unwrap_or_default()
        };
        // La rubrique « Suggestions pour la suite » : le moteur dit lesquelles sont de la lecture continue
        // (`suggestedQueue`) ; une suggestion d'Enrichir reste dans la suite de sa playlist, sa pastille la dit.
        Self {
            current: view.get("currentUid").and_then(entry),
            user_queue: entries("userQueue"),
            context_queue: entries("contextQueue"),
            suggestions: entries("suggestedQueue"),
            context_title_key: view
                .get("contextTitleKey")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            shuffle: queue.get("shuffle").and_then(Value::as_bool).unwrap_or(false),
            repeat: queue.get("repeat").and_then(Value::as_str).unwrap_or("off").to_owned(),
            context_id: queue.get("contextId").and_then(Value::as_str).map(str::to_owned),
        }
    }
}
