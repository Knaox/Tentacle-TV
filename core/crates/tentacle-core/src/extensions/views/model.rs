//! Les TYPES du contrat des vues (v1) — pendant exact de
//! `packages/shared/src/plugins/views/viewContract.ts` : mêmes champs, mêmes
//! noms, `null` écrit quand rien n'est posé (comme le lecteur TypeScript).
//! Les gestes et ce qui les porte ; les champs dans `model_fields`, les nœuds
//! dans `model_nodes`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model_fields::ViewField;

/// La version du contrat que lit ce moteur.
pub const VIEW_CONTRACT: u8 = 1;

/// Les paramètres que l'APP pose sur chaque requête de vue (`VIEW_RESERVED_PARAMS`).
pub const VIEW_RESERVED_PARAMS: &[&str] = &["lang", "client", "tz", "screen", "contract", "origin", "fresh"];

/// L'en-tête de toute requête d'une vue (la garde du serveur).
pub const VIEW_REQUEST_HEADER: &str = "X-Tentacle-View";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewTone")]
pub enum ViewTone {
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
    /// La couleur de la marque (un état « demandé ») ; une app d'avant le lit `neutral`.
    Brand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewActionTone")]
pub enum ViewActionTone {
    Primary,
    Secondary,
    Danger,
    Quiet,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewImage")]
pub struct ViewImage {
    /// Relative au serveur (`/api/plugins/<id>/…`, `auth`), ou `https://` d'un hôte déclaré.
    pub url: String,
    pub auth: bool,
    pub alt: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewBadge")]
pub struct ViewBadge {
    pub label: String,
    pub tone: ViewTone,
    /// L'icône devant le libellé (« ⏱ Demandé »), de la liste fermée.
    #[serde(default)]
    pub icon: Option<String>,
}

/// Un logo : son image, sinon ses initiales tirées de `label`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewLogo")]
pub struct ViewLogo {
    pub label: String,
    pub image: Option<ViewImage>,
}

/// Une progression ; avec `eta_sec` et `at`, l'app la fait avancer seule (jamais au-delà de 0,995).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewProgress")]
pub struct ViewProgress {
    pub value: Option<f64>,
    pub label: Option<String>,
    pub tone: ViewTone,
    pub eta_sec: Option<f64>,
    pub at: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "UPPERCASE")]
#[ts(export, rename = "ExtViewMethod")]
pub enum ViewMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewAfter")]
pub enum ViewAfter {
    Refresh,
    Close,
    Back,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewPresentation")]
pub enum ViewPresentation {
    Page,
    Sheet,
}

/// Une valeur posée (champ) ou envoyée (corps d'un geste) : scalaire, liste de textes, liste de nombres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export, rename = "ExtViewValue")]
pub enum ViewValue {
    Null,
    Bool(bool),
    Number(#[ts(type = "number")] serde_json::Number),
    Text(String),
    List(Vec<String>),
    Numbers(#[ts(type = "Array<number>")] Vec<serde_json::Number>),
}

/// Les gestes de l'APP sur un titre TMDB (ceux du cœur, jamais des routes de l'extension).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewTitleAct")]
pub enum ViewTitleAct {
    Open,
    Play,
    Trailer,
    Rate,
    Watchlist,
    Like,
}

/// Une destination de l'APP, jamais une adresse.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "ExtViewOpenTarget")]
pub enum ViewOpenTarget {
    Item {
        id: String,
    },
    Page {
        path: String,
        params: BTreeMap<String, String>,
    },
}

/// Ce qu'un geste fait. `Call` est la seule requête, vers une route de l'extension.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "ExtViewDo")]
pub enum ViewDo {
    Call {
        method: ViewMethod,
        path: String,
        params: BTreeMap<String, String>,
        body: BTreeMap<String, ViewValue>,
        after: ViewAfter,
    },
    View {
        path: String,
        params: BTreeMap<String, String>,
        #[serde(rename = "as")]
        presentation: ViewPresentation,
    },
    State {
        set: BTreeMap<String, String>,
    },
    Open {
        target: ViewOpenTarget,
    },
    Title {
        act: ViewTitleAct,
        title: String,
    },
    External {
        url: String,
    },
    Copy {
        text: String,
    },
    Refresh,
}

/// La confirmation d'un geste ; avec `fields`, une feuille dont les valeurs partent dans le corps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewConfirm")]
pub struct ViewConfirm {
    pub title: String,
    pub text: Option<String>,
    pub confirm: String,
    pub fields: Vec<ViewField>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewAction")]
pub struct ViewAction {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    pub tone: ViewActionTone,
    pub confirm: Option<ViewConfirm>,
    pub disabled: bool,
    /// L'état d'une BASCULE (« Ma liste », « J'aime ») : allumée, éteinte, ou rien (dessinée éteinte).
    #[serde(default)]
    pub pressed: Option<bool>,
    #[serde(rename = "do")]
    pub action: ViewDo,
}

/// Une vue à ouvrir : son chemin, ses paramètres, sa présentation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewOpen")]
pub struct ViewOpen {
    pub path: String,
    pub params: BTreeMap<String, String>,
    #[serde(rename = "as")]
    pub presentation: ViewPresentation,
}
