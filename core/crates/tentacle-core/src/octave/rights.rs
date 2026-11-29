//! Les DROITS d'un compte face à l'extension de musique — `music/musicRights.ts`
//! (route `rights` du contrat `music`). C'est l'EXTENSION qui les règle et qui
//! les TIENT ; le client ne fait que cacher ce qui serait refusé.
//!
//! Extension d'avant (pas de route `rights`) : tout comme avant — l'ajout reste
//! proposé, aucune limite n'est dite, rien n'est gardé hors ligne hors
//! bibliothèque (`MusicRights::before`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::js;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct MusicRights {
    /// Peut faire entrer des titres dans la bibliothèque.
    pub acquire: bool,
    /// Ajouts permis par jour ; 0 = sans limite.
    pub daily_limit: i64,
    /// Ajouts qui restent aujourd'hui ; `null` = sans limite (ou pas le droit d'ajouter).
    pub remaining_today: Option<i64>,
    /// Peut garder hors ligne les titres HORS bibliothèque.
    pub keep_offline: bool,
    /// Prochaine remise à zéro du compteur (ms UTC) ; `null` sans limite.
    #[ts(type = "number | null")]
    pub resets_at: Option<Value>,
}

impl MusicRights {
    /// `MUSIC_RIGHTS_BEFORE` : ce que vaut une extension qui ne déclare pas `rights`.
    pub fn before() -> Self {
        Self {
            acquire: true,
            daily_limit: 0,
            remaining_today: None,
            keep_offline: false,
            resets_at: None,
        }
    }
}

fn count(value: Option<&Value>, max: i64) -> Option<i64> {
    js::integer(value).filter(|count| (0..=max).contains(count))
}

/// La réponse de `rights`, validée ; `None` si elle n'a pas la forme (le
/// client garde alors le comportement d'avant).
pub fn read_music_rights(raw: &Value) -> Option<MusicRights> {
    // Un objet ou une liste : les deux sont des « object » pour JavaScript, et
    // une liste n'a aucun des champs attendus.
    let fields = raw.as_object()?;
    let acquire = fields.get("acquire")?.as_bool()?;
    let keep_offline = fields.get("keepOffline")?.as_bool()?;
    let daily_limit = count(fields.get("dailyLimit"), 100_000)?;
    let remaining_today = match fields.get("remainingToday") {
        Some(Value::Null) => None,
        other => Some(count(other, 100_000)?),
    };
    let resets_at = fields
        .get("resetsAt")
        .filter(|value| value.as_f64().is_some_and(|at| at.is_finite() && at > 0.0))
        .cloned();
    Some(MusicRights {
        acquire,
        daily_limit,
        remaining_today,
        keep_offline,
        resets_at,
    })
}
