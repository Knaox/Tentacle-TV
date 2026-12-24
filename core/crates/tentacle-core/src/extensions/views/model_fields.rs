//! Les CHAMPS d'une vue, la réponse d'un geste et le bloc `views` du
//! manifeste — pendant de `viewContract.ts`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{ViewAction, ViewAfter, ViewImage, ViewOpen, ViewTone, ViewValue};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewFieldKind")]
pub enum ViewFieldKind {
    Text,
    Search,
    Url,
    Secret,
    Number,
    Slider,
    Range,
    Textarea,
    Toggle,
    Select,
    Multiselect,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewOption")]
pub struct ViewOption {
    pub value: String,
    pub label: String,
    pub hint: Option<String>,
    pub image: Option<ViewImage>,
    pub disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewField")]
pub struct ViewField {
    pub key: String,
    pub kind: ViewFieldKind,
    pub label: String,
    pub hint: Option<String>,
    pub placeholder: Option<String>,
    pub required: bool,
    pub value: ViewValue,
    pub secret_set: bool,
    pub options: Vec<ViewOption>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub debounce_ms: Option<u32>,
    pub change: Option<Box<ViewAction>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewMore")]
pub struct ViewMore {
    pub path: String,
    pub params: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewEmpty")]
pub struct ViewEmpty {
    pub icon: Option<String>,
    pub title: String,
    pub text: Option<String>,
    pub action: Option<ViewAction>,
}

/// Le mode sélection : ses gestes groupés reçoivent `ids` dans leur corps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewSelect")]
pub struct ViewSelect {
    pub actions: Vec<ViewAction>,
}

/// La réponse d'un `call`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewActionResult")]
pub struct ViewActionResult {
    pub ok: bool,
    pub message: Option<String>,
    pub tone: Option<ViewTone>,
    pub image: Option<ViewImage>,
    pub error: Option<String>,
    pub after: Option<ViewAfter>,
    pub open: Option<ViewOpen>,
}

/// Le bloc `views` du manifeste, lu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewsMeta")]
pub struct ViewsMeta {
    pub contract: u8,
    pub pages: Vec<ViewPageRef>,
    pub image_hosts: Vec<String>,
    pub generation: Option<String>,
    /// Ses emplacements hors de ses pages, un par lieu (additif, 24/12) ; aucun : absent du fil.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ViewSlot>>")]
    pub slots: Vec<ViewSlot>,
}

/// Un lieu de l'app où une extension peut poser une vue hors de ses pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewSlotPlace")]
pub enum ViewSlotPlace {
    /// L'accueil, avec ses rangées.
    Home,
    /// La fiche d'un titre (`title`, `item`).
    Title,
    /// Sous les résultats d'une recherche (`q`).
    Search,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewSlot")]
pub struct ViewSlot {
    pub place: ViewSlotPlace,
    pub view: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewPageRef")]
pub struct ViewPageRef {
    pub nav: String,
    pub view: String,
    /// La route du compteur de sa ligne de navigation (additif, 24/12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub badge: Option<String>,
}
