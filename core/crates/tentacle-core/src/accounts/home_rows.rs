//! L'ÉDITEUR DES RANGÉES DE L'ACCUEIL (Réglages › Accueil et découverte) —
//! `useHomeRowsEditorModel.ts` et `HomeRowsEditor` du web large, en deux gestes du moteur :
//! LIRE (la mise en page du compte réconciliée avec ses bibliothèques, réduite aux rangées
//! que CE serveur sait servir et offrir, chacune avec son titre) et ENREGISTRER une édition
//! de la partie visible (relue fraîche, les rangées cachées remises à leur place). Les règles
//! sont celles de l'accueil (`library::home::layout`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::pref_shapes::{account_pref_shape, read_shaped_pref};
use super::prefs::{account_pref_document, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::discovery::reco_view::reco_row_title;
use crate::door::Refusal;
use crate::library::home::layout::{
    HomeRowDescriptor, LibraryRef, merge_hidden_home_rows, reconcile_home_rows, visible_home_rows,
};
use crate::library::remote::fetch::Remote;
use crate::library::remote::libraries::libraries;

const DOCUMENT: &str = "home-layout";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum HomeRowsIntent {
    HomeRowsEditor,
    /// La partie visible éditée (ordre, rangées allumées).
    HomeRowsSave {
        visible: Vec<HomeRowDescriptor>,
    },
}

/// Une rangée de l'éditeur : son titre est une clé i18n (`ns:key`) et, au besoin, un paramètre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomeRowEntry {
    pub key: String,
    pub enabled: bool,
    pub label_key: String,
    pub param_name: Option<String>,
    pub param_value: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum HomeRowsAnswer {
    HomeRowsEditor(Vec<HomeRowEntry>),
    HomeRowsSave(Vec<HomeRowEntry>),
}

/// Le titre d'une rangée (`labelFor`) ; une clé inconnue se dit telle quelle.
pub fn label_of(key: &str, libraries: &[LibraryRef]) -> (String, Option<String>, Option<String>) {
    let plain = |label: &str| (label.to_owned(), None, None);
    match key {
        "resume" => plain("common:resumeWatching"),
        "nextUp" => plain("common:nextEpisodes"),
        "watchlist" => plain("common:myList"),
        "watched" => plain("common:alreadyWatched"),
        "favorites" => plain("common:myFavorites"),
        _ if key.starts_with("library:") => {
            let id = &key["library:".len()..];
            let name = libraries
                .iter()
                .find(|library| library.id == id)
                .map_or("?", |library| &library.name);
            (
                "common:latestAdditions".to_owned(),
                Some("name".to_owned()),
                Some(name.to_owned()),
            )
        }
        _ if key.starts_with("reco:") => {
            let title = reco_row_title(&key["reco:".len()..], None);
            (
                format!("reco:{}", title.key),
                title.param_name.map(str::to_owned),
                title.param_value,
            )
        }
        _ => (key.to_owned(), None, None),
    }
}

fn rows_of(value: Option<&Value>) -> Option<Vec<HomeRowDescriptor>> {
    value.and_then(|rows| serde_json::from_value(rows.clone()).ok())
}

/// La mise en page entière (réconciliée), son catalogue, et les bibliothèques.
async fn layout(
    context: &CoreContext,
) -> Result<
    (
        Value,
        Vec<HomeRowDescriptor>,
        Option<Vec<HomeRowDescriptor>>,
        Vec<LibraryRef>,
    ),
    Refusal,
> {
    let doc = match account_pref_shape(DOCUMENT) {
        Some(shape) => read_shaped_pref(context, shape).await?,
        None => {
            let document = account_pref_document(DOCUMENT).ok_or(Refusal("accounts_pref_document_unknown"))?;
            read_pref_document(context, document).await?.unwrap_or(Value::Null)
        }
    };
    let remote = Remote::open(context)?;
    let refs: Vec<LibraryRef> = libraries(&remote)
        .await
        .map_err(|error| Refusal(error.code()))?
        .into_iter()
        .map(|entry| LibraryRef {
            id: entry.view.id,
            name: entry.view.name,
        })
        .collect();
    let catalog = rows_of(doc.get("catalog"));
    // `{ stored, layout: { heroMode, rows, … }, catalog }` : les rangées sont DANS la mise en page.
    let stored = rows_of(doc.get("layout").unwrap_or(&doc).get("rows")).unwrap_or_default();
    let anchor = doc.get("stored") == Some(&Value::Bool(false));
    let full = reconcile_home_rows(&stored, &refs, anchor, catalog.as_deref());
    Ok((doc, full, catalog, refs))
}

fn entries(rows: &[HomeRowDescriptor], libraries: &[LibraryRef]) -> Vec<HomeRowEntry> {
    rows.iter()
        .map(|row| {
            let (label_key, param_name, param_value) = label_of(&row.key, libraries);
            HomeRowEntry {
                key: row.key.clone(),
                enabled: row.enabled,
                label_key,
                param_name,
                param_value,
            }
        })
        .collect()
}

pub async fn handle_home_rows(context: &CoreContext, intent: HomeRowsIntent) -> Result<HomeRowsAnswer, Refusal> {
    let capabilities: Vec<String> = context.capabilities.server().into_iter().map(str::to_owned).collect();
    let (doc, full, catalog, refs) = layout(context).await?;
    match intent {
        HomeRowsIntent::HomeRowsEditor => {
            let visible = visible_home_rows(&full, catalog.as_deref(), Some(&capabilities));
            Ok(HomeRowsAnswer::HomeRowsEditor(entries(&visible, &refs)))
        }
        HomeRowsIntent::HomeRowsSave { visible } => {
            let merged = merge_hidden_home_rows(&full, &visible, catalog.as_deref());
            // La route n'accepte que la mise en page elle-même (`layoutSchema`).
            let mut body = doc.get("layout").cloned().unwrap_or_else(|| doc.clone());
            if let Some(object) = body.as_object_mut() {
                object.remove("stored");
                object.remove("catalog");
            }
            body["rows"] = serde_json::to_value(&merged).map_err(|_| Refusal("accounts_pref_invalid"))?;
            let document = account_pref_document(DOCUMENT).ok_or(Refusal("accounts_pref_document_unknown"))?;
            write_pref_document(context, document, &body).await?;
            let shown = visible_home_rows(&merged, catalog.as_deref(), Some(&capabilities));
            Ok(HomeRowsAnswer::HomeRowsSave(entries(&shown, &refs)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_titres_des_rangees() {
        let libs = vec![LibraryRef {
            id: "l1".into(),
            name: "Films".into(),
        }];
        assert_eq!(label_of("resume", &libs).0, "common:resumeWatching");
        let (key, name, value) = label_of("library:l1", &libs);
        assert_eq!(
            (key.as_str(), name.as_deref(), value.as_deref()),
            ("common:latestAdditions", Some("name"), Some("Films"))
        );
        assert!(label_of("reco:forYou", &libs).0.starts_with("reco:"));
    }
}
