//! Sur la porte : les règles que les écrans des extensions lisent en dessinant — le nom propre
//! d'une extension, une valeur de champ mise en texte, la feuille des saisons à demander.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::names::proper_name;
use super::pages::state_text;
use super::season_pick::{SeasonPick, season_pick};
use super::title_seasons::TitleSeasonsAnswer;
use super::views::ViewValue;

/// Une extension à nommer.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExtNameAsk {
    pub plugin_id: String,
    /// Le nom que dit l'extension installée (parfois réécrit en nom d'onglet).
    #[serde(default)]
    pub installed_name: String,
    /// Son nom au registre, s'il y est.
    #[serde(default)]
    pub catalog_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ExtScreenIntent {
    ExtensionNames {
        items: Vec<ExtNameAsk>,
    },
    /// Des valeurs de champ, telles que l'état d'une vue les porte.
    ViewStateTexts {
        values: Vec<ViewValue>,
    },
    /// La feuille « quelles saisons ? » : ses lignes, son message, ce qui partira.
    SeasonPick {
        /// Absente : les saisons se lisent encore.
        #[serde(default)]
        #[ts(optional = nullable)]
        answer: Option<TitleSeasonsAnswer>,
        #[serde(default)]
        failed: bool,
        #[serde(default)]
        checked: Vec<i64>,
        /// Les numéros que la bibliothèque a déjà.
        #[serde(default)]
        library: Vec<i64>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum ExtScreenAnswer {
    ExtensionNames(Vec<String>),
    ViewStateTexts(Vec<String>),
    SeasonPick(Box<SeasonPick>),
}

pub fn handle(intent: ExtScreenIntent) -> ExtScreenAnswer {
    use ExtScreenAnswer as A;
    use ExtScreenIntent as I;
    match intent {
        I::ExtensionNames { items } => A::ExtensionNames(
            items
                .iter()
                .map(|item| proper_name(&item.plugin_id, &item.installed_name, item.catalog_name.as_deref()))
                .collect(),
        ),
        I::ViewStateTexts { values } => A::ViewStateTexts(values.iter().map(state_text).collect()),
        I::SeasonPick {
            answer,
            failed,
            checked,
            library,
        } => A::SeasonPick(Box::new(season_pick(answer.as_ref(), failed, &checked, &library))),
    }
}
