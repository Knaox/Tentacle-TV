//! Ce que la fiche d'un compte rend à l'écran : les droits relus, habillés, et ce qu'une écriture a donné.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::summary::SummaryPart;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminRightsGroupView")]
pub struct RightsGroupView {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub id: crate::wire::FixedStr,
    pub summary: Vec<SummaryPart>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminRatingChoice")]
pub struct RatingChoice {
    pub score: f64,
    pub sub_score: Option<f64>,
    /// Les noms du niveau, réunis par « / ».
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminNamedLibrary")]
pub struct NamedLibrary {
    pub id: String,
    pub name: String,
    /// Le type que Jellyfin lui donne (`music`, `movies`…) ; `null` : mixte.
    #[serde(default)]
    pub collection_type: Option<String>,
}

/// La fiche : les droits relus, ou le refus en mots.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUserSheet")]
pub struct UserSheetView {
    /// `UserRights` tels que le serveur les rend ; `null` : illisibles.
    #[ts(type = "Record<string, unknown> | null")]
    pub rights: Option<Value>,
    /// La clé (`userRights:`) du refus de la lecture ; `null` : lue.
    pub load_refusal: Option<String>,
    /// Ce que Jellyfin propose n'a pas pu être lu (les listes à cocher restent vides).
    pub options_failed: bool,
    pub groups: Vec<RightsGroupView>,
    pub libraries: Vec<NamedLibrary>,
    pub ratings: Vec<RatingChoice>,
    pub unrated_types: Vec<String>,
    /// Les étiquettes déjà posées sur des titres (proposées sous le champ).
    #[serde(default)]
    pub known_tags: Vec<String>,
    /// Les champs que la fiche n'offre pas : c'est le compte de la session.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub locked: Vec<&'static str>,
    pub is_self: bool,
    /// Le programme d'accès vaut « Jamais » (aucune plage permise).
    pub schedule_never: bool,
    /// Le serveur règle les droits (`admin.userRights`) ; sinon la fiche s'en tait
    /// (un serveur d'avant : ceux du hors-ligne restent dans « Téléchargements »).
    pub supported: bool,
    /// Le serveur garde les droits de la Famille d'un compte (`family.creationRights`) : la rubrique « Famille ».
    #[serde(default)]
    pub family_rights: bool,
    /// … et celui d'autoriser ses invités à demander des films (`family.guestRequestsAdmin`).
    #[serde(default)]
    pub guest_requests_admin: bool,
    /// Le serveur garde « Accès à Octave » (`octave.rights`) : la rubrique « Musique · Octave ».
    #[serde(default)]
    pub octave_rights: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminRightsRefusal")]
pub struct RightsRefusal {
    /// La clé de l'espace `userRights`.
    pub key: String,
    /// Les champs en cause (le refus se dit sous eux).
    pub fields: Vec<String>,
}

/// Ce qu'une écriture a donné.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminRightsWrite")]
pub struct RightsWrite {
    /// Le champ qui demande d'abord une confirmation (rien n'est écrit).
    pub confirm: Option<String>,
    pub refusal: Option<RightsRefusal>,
    /// La fiche relue après l'écriture.
    pub sheet: Option<UserSheetView>,
}
