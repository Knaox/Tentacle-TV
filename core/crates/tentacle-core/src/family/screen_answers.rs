//! Ce que la porte rend aux ÉCRANS de la Famille (`screen_door.rs`) : le contrôle parental tel
//! qu'on le règle, les délais, l'échelle des notes. ⚠️ Ces noms traversent la porte.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::parental::AccessScheduleDto;
use super::parental_model::{ParentalSummaryPart, RatingChoice};

/// Un niveau de l'échelle et son nom à l'écran (« 12/PG-13 », « 12/PG-13 +2 »).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalRatingRow {
    #[serde(flatten)]
    #[ts(flatten)]
    pub choice: RatingChoice,
    pub label: String,
}

/// L'échelle des notes, et le niveau posé (`null` : aucune limite).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalScale {
    pub choices: Vec<ParentalRatingRow>,
    pub current: Option<ParentalRatingRow>,
}

/// Un geste sur une liste d'étiquettes.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum ParentalTagGesture {
    Add { tag: String },
    Remove { tag: String },
}

/// La liste après le geste, la saisie telle qu'elle s'ajouterait, et les suggestions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalTags {
    pub list: Vec<String>,
    /// La saisie, espaces resserrés ; vide : rien à ajouter.
    pub typed: String,
    pub suggestions: Vec<String>,
}

/// Un geste sur les plages horaires.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum ParentalScheduleGesture {
    Add { schedule: AccessScheduleDto },
    Remove { index: usize },
}

/// Une plage et ses heures écrites (« 7:30 », « 0:00 »).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalScheduleRow {
    #[serde(flatten)]
    #[ts(flatten)]
    pub schedule: AccessScheduleDto,
    pub from: String,
    pub to: String,
}

/// Les plages après le geste, et ce que vaut la plage en cours de saisie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ParentalSchedules {
    pub rows: Vec<ParentalScheduleRow>,
    /// « Jamais » : la plage sentinelle, seule.
    pub never: bool,
    /// La plage saisie se tient (`false` aussi sans saisie).
    pub draft_valid: bool,
    /// Elle est déjà dans la liste.
    pub draft_known: bool,
}

/// Une heure proposée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalHour {
    pub hour: f64,
    pub label: String,
}

/// Les jours et les heures proposés pour une plage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalScheduleChoices {
    /// Dans l'ordre de Jellyfin.
    pub days: Vec<String>,
    /// À la demi-heure, de 0 à 24.
    pub hours: Vec<ParentalHour>,
}

/// Un fragment du résumé : une clé de l'espace `userRights` et ses valeurs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalSummaryLine {
    pub key: String,
    pub values: BTreeMap<String, String>,
}

impl From<ParentalSummaryPart> for ParentalSummaryLine {
    fn from(part: ParentalSummaryPart) -> Self {
        Self {
            key: part.key.to_owned(),
            values: part
                .values
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
        }
    }
}

/// Ce qui sera en vigueur, et si quelque chose est réglé.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalSummary {
    pub parts: Vec<ParentalSummaryLine>,
    /// Une note, un type non classé, une étiquette ou une plage est posé.
    pub set: bool,
}

/// Les délais des écrans de la Famille (millisecondes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyDelays {
    /// La recherche de comptes part autant après la dernière frappe.
    pub candidates_search_ms: u64,
    /// La réponse du serveur peut encore imposer « Qui regarde ? » pendant…
    pub launch_check_ms: i64,
    /// Le calme exigé avant de proposer un code PIN.
    pub pin_settle_ms: u64,
}
