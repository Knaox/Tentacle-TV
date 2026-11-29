//! La PÉRIODE D'ESSAI d'une version fraîchement posée (`probation.json` du dossier
//! d'état), écrite par l'assistant pendant que l'app est fermée, puis par l'app. Écriture
//! atomique (fichier voisin puis `rename`). Ce que l'appareil retient par ailleurs
//! (« Plus tard », versions revenues en arrière) vit dans le moteur (`app_update::memory`).

use std::io::Write;
use std::path::Path;

use serde_json::{Map, Value, json};

pub const PROBATION_FILE: &str = "probation.json";

/// Période d'essai d'une version fraîchement installée (fichier à part : l'assistant de
/// remplacement l'écrit pendant que l'app est fermée).
/// Le FORMAT est celui de la coquille CEF (`src/update/state.cpp`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Probation {
    pub version: String,
    /// L'ancienne copie, gardée pour revenir en arrière.
    pub previous_path: String,
    pub app_path: String,
    /// Lancements sans « bonne santé ».
    pub launches: i64,
    pub healthy: bool,
    /// Version abandonnée par un retour arrière (à reporter).
    pub rolled_back: String,
}

const MAX_STATE_BYTES: u64 = 1 << 20;

fn load_object(path: &Path) -> Option<Map<String, Value>> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > MAX_STATE_BYTES {
        return None;
    }
    match serde_json::from_slice(&std::fs::read(path).ok()?).ok()? {
        Value::Object(object) => Some(object),
        _ => None,
    }
}

// Lectures typées : un fichier abîmé ou trafiqué rend la valeur par défaut.
fn text(object: &Map<String, Value>, key: &str) -> String {
    object.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn number(object: &Map<String, Value>, key: &str) -> i64 {
    object.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// Écrit `content` par un fichier voisin puis `rename` (atomique sur un volume).
pub fn write_file_atomic(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = std::path::PathBuf::from(temporary);
    {
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(content)?;
        file.sync_all()?;
    }
    std::fs::rename(&temporary, path)
}

fn save(path: &Path, value: &Value) -> std::io::Result<()> {
    let mut text = serde_json::to_string_pretty(value).map_err(std::io::Error::other)?;
    text.push('\n');
    write_file_atomic(path, text.as_bytes())
}

impl Probation {
    pub fn load(path: &Path) -> Option<Self> {
        let object = load_object(path)?;
        Some(Self {
            version: text(&object, "version"),
            previous_path: text(&object, "previousPath"),
            app_path: text(&object, "appPath"),
            launches: number(&object, "launches"),
            healthy: object.get("healthy").and_then(Value::as_bool).unwrap_or(false),
            rolled_back: text(&object, "rolledBack"),
        })
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        save(
            path,
            &json!({
                "version": self.version,
                "previousPath": self.previous_path,
                "appPath": self.app_path,
                "launches": self.launches,
                "healthy": self.healthy,
                "rolledBack": self.rolled_back,
            }),
        )
    }
}
