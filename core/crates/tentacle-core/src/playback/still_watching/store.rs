//! Le magasin du réglage « Vous regardez encore ? » — cache local D'ABORD,
//! serveur ensuite : le lecteur hors ligne lit la copie locale, la relecture
//! l'aligne sur le compte.
//!
//! Portage à l'identique de `playback/stillWatchingStore.ts` (shared). La
//! copie retient aussi si le SERVEUR connaît le réglage (`supported`) : la
//! fonction ne tourne que face à un serveur qui la déclare (capacité
//! `playback.stillWatching`) — un appareil à jour face à un serveur d'avant
//! n'en subit rien —, et hors ligne, la dernière réponse fait foi.
//!
//! Le stockage et le réseau sont à l'APPELANT : la fabrique du TypeScript
//! devient un état qui reçoit ce qui a été lu et rend ce qu'il faut écrire.
//! Chaque geste rend `Some(texte)` quand la copie a changé — à écrire sous
//! `STILL_WATCHING_CACHE_KEY`, et les abonnés sont à prévenir — et `None`
//! quand rien ne change. Une lecture de stockage qui échoue se donne `None`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};
use ts_rs::TS;

use super::settings::{DEFAULT_STILL_WATCHING_SETTINGS, StillWatchingSettings, normalize_still_watching_settings};
use crate::playback::js_number::js_number_string;

/// ⚠️ Une clé de stockage : elle ne se renomme jamais.
pub const STILL_WATCHING_CACHE_KEY: &str = "tentacle_still_watching";

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StillWatchingSnapshot {
    /// Le serveur du compte connaît le réglage : la fonction peut tourner.
    pub supported: bool,
    pub settings: StillWatchingSettings,
}

/// La copie locale relue. Illisible (absente, pas du JSON) : la fonction se
/// tait, réglage par défaut.
pub fn read_still_watching_cache(raw: Option<&str>) -> StillWatchingSnapshot {
    let Some(raw) = raw else {
        return StillWatchingSnapshot {
            supported: false,
            settings: normalize_still_watching_settings(&Value::Null),
        };
    };
    match serde_json::from_str::<Value>(raw) {
        Ok(parsed) => StillWatchingSnapshot {
            supported: parsed.get("supported") == Some(&Value::Bool(true)),
            settings: normalize_still_watching_settings(parsed.get("settings").unwrap_or(&Value::Null)),
        },
        Err(_) => StillWatchingSnapshot {
            supported: false,
            settings: DEFAULT_STILL_WATCHING_SETTINGS,
        },
    }
}

/// `JSON.stringify` d'un nombre : `null` pour ce qui n'est pas fini.
fn json_number(value: f64) -> String {
    if value.is_finite() {
        js_number_string(value)
    } else {
        "null".to_owned()
    }
}

/// `JSON.stringify(snapshot)` — le texte de la copie locale, clés dans
/// l'ordre de leur écriture. ⚠️ Ces clés vivent dans le stockage des
/// appareils : elles ne se renomment pas.
pub fn still_watching_cache_json(snapshot: &StillWatchingSnapshot) -> String {
    let settings = &snapshot.settings;
    format!(
        "{{\"supported\":{},\"settings\":{{\"enabled\":{},\"afterMs\":{},\"countdownMs\":{}}}}}",
        snapshot.supported,
        settings.enabled,
        json_number(settings.after_ms),
        json_number(settings.countdown_ms),
    )
}

/// Ce que la relecture du compte doit faire d'abord.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum StillWatchingResyncStep {
    /// Une écriture attend : la pousser (`PUT`), puis `resync_pushed`.
    Push { settings: StillWatchingSettings },
    /// Relire le compte (`GET`), puis `resync_read`.
    Read,
}

/// Ce que `set` demande : la copie à écrire (si elle a changé), et le réglage
/// à pousser au serveur — son issue se rend par `write_settled`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StillWatchingSetOutcome {
    pub write: Option<String>,
    pub push: StillWatchingSettings,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingStore {
    snapshot: StillWatchingSnapshot,
    pending_write: bool,
}

impl StillWatchingStore {
    /// `raw_cache` : ce que le stockage rend sous `STILL_WATCHING_CACHE_KEY`.
    pub fn new(raw_cache: Option<&str>) -> Self {
        Self {
            snapshot: read_still_watching_cache(raw_cache),
            pending_write: false,
        }
    }

    pub fn read_snapshot(&self) -> StillWatchingSnapshot {
        self.snapshot
    }

    /// Une écriture n'a pas encore atteint le serveur.
    pub fn pending_write(&self) -> bool {
        self.pending_write
    }

    fn apply(&mut self, next: StillWatchingSnapshot) -> Option<String> {
        let text = still_watching_cache_json(&next);
        if text == still_watching_cache_json(&self.snapshot) {
            return None;
        }
        self.snapshot = next;
        Some(text)
    }

    /// Écriture optimiste, à pousser au serveur (re-poussée à la prochaine
    /// relecture si elle échoue). `patch` : les champs à changer — un champ
    /// présent mais illisible retombe sur son défaut.
    pub fn set(&mut self, patch: &Value) -> StillWatchingSetOutcome {
        let current = self.snapshot.settings;
        let number = |value: f64| Number::from_f64(value).map_or(Value::Null, Value::Number);
        let mut merged = Map::new();
        merged.insert("enabled".to_owned(), Value::Bool(current.enabled));
        merged.insert("afterMs".to_owned(), number(current.after_ms));
        merged.insert("countdownMs".to_owned(), number(current.countdown_ms));
        if let Some(patch) = patch.as_object() {
            merged.extend(patch.iter().map(|(key, value)| (key.clone(), value.clone())));
        }
        let settings = normalize_still_watching_settings(&Value::Object(merged));
        let write = self.apply(StillWatchingSnapshot {
            supported: self.snapshot.supported,
            settings,
        });
        self.pending_write = true;
        StillWatchingSetOutcome { write, push: settings }
    }

    /// L'issue d'une écriture poussée par `set`.
    pub fn write_settled(&mut self, ok: bool) {
        self.pending_write = !ok;
    }

    /// Relit le compte — à n'appeler que face à un serveur qui déclare la capacité.
    pub fn resync_step(&self) -> StillWatchingResyncStep {
        if self.pending_write {
            StillWatchingResyncStep::Push {
                settings: self.snapshot.settings,
            }
        } else {
            StillWatchingResyncStep::Read
        }
    }

    /// L'écriture en attente a été poussée (ou non) : le serveur qui l'a
    /// prise connaît le réglage.
    pub fn resync_pushed(&mut self, ok: bool) -> Option<String> {
        self.pending_write = !ok;
        if self.snapshot.supported || self.pending_write {
            return None;
        }
        self.apply(StillWatchingSnapshot {
            supported: true,
            ..self.snapshot
        })
    }

    /// La réponse du compte (`{ stored, settings }`) ; `None` : hors ligne —
    /// la copie locale reste la vérité du moment. Une réponse méconnaissable
    /// ne touche à rien.
    pub fn resync_read(&mut self, raw: Option<&Value>) -> Option<String> {
        let settings = raw?.as_object()?.get("settings")?;
        // `typeof settings === "object"` : un objet, un tableau, ou `null`.
        if !matches!(settings, Value::Object(_) | Value::Array(_) | Value::Null) {
            return None;
        }
        self.apply(StillWatchingSnapshot {
            supported: true,
            settings: normalize_still_watching_settings(settings),
        })
    }

    /// Le serveur ne déclare PAS la capacité : la fonction se tait.
    pub fn mark_unsupported(&mut self) -> Option<String> {
        if !self.snapshot.supported {
            return None;
        }
        self.apply(StillWatchingSnapshot {
            supported: false,
            ..self.snapshot
        })
    }

    /// La copie locale a pu changer ailleurs : la relire.
    pub fn rehydrate(&mut self, raw_cache: Option<&str>) -> Option<String> {
        self.apply(read_still_watching_cache(raw_cache))
    }
}
