//! Ce que les règles du suivi LISENT d'un titre de Jellyfin — et rien d'autre.
//!
//! Le TypeScript reçoit des `MediaItem` entiers ; ici, seuls les champs lus
//! traversent (les autres sont ignorés à la lecture). ⚠️ Champs de Jellyfin :
//! ils ne se renomment pas. Un champ absent et un champ `null` disent la même
//! chose, comme pour `??` et `?.` dans les règles d'origine.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// L'état de lecture d'un titre pour le compte (`UserData`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct TrackingUserData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playback_position_ticks: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played_percentage: Option<f64>,
    /// Posée au DÉBUT d'une lecture, jamais à l'arrêt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_played_date: Option<String>,
}

/// Un titre (film, épisode, saison, série) vu par les règles du suivi.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct TrackingItem {
    /// Vide : pas d'identifiant (l'`undefined` du TypeScript).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_time_ticks: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index_number: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_index_number: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_data: Option<TrackingUserData>,
}

impl TrackingItem {
    /// L'identifiant, s'il y en a un.
    pub fn id_or_none(&self) -> Option<&str> {
        Some(self.id.as_str()).filter(|id| !id.is_empty())
    }

    /// `item.UserData?.Played === true`.
    pub fn is_played(&self) -> bool {
        self.user_data.as_ref().and_then(|data| data.played) == Some(true)
    }

    /// `item.UserData?.PlaybackPositionTicks ?? 0`.
    pub fn position_ticks(&self) -> f64 {
        self.user_data
            .as_ref()
            .and_then(|data| data.playback_position_ticks)
            .unwrap_or(0.0)
    }

    pub fn is_kind(&self, kind: &str) -> bool {
        self.kind.as_deref() == Some(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_fields_are_ignored_and_absent_ones_stay_absent() {
        let item: TrackingItem =
            serde_json::from_str(r#"{"Id":"e1","Name":"Pilote","UserData":{"Played":true,"PlayCount":2}}"#).unwrap();
        assert!(item.is_played());
        assert_eq!(item.position_ticks(), 0.0);
        assert_eq!(
            serde_json::to_string(&item).ok().as_deref(),
            Some(r#"{"Id":"e1","UserData":{"Played":true}}"#)
        );
    }
}
