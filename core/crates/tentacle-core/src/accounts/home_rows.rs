//! L'ÉDITEUR DES RANGÉES DE L'ACCUEIL (Réglages › Accueil et découverte) —
//! `useHomeRowsEditorModel.ts` et `HomeRowsEditor` du web large, en deux gestes du moteur :
//! LIRE (la mise en page du compte réconciliée avec ses bibliothèques, réduite aux rangées
//! que CE serveur sait servir et offrir, chacune avec son titre) et ENREGISTRER une édition
//! de la partie visible (relue fraîche, les rangées cachées remises à leur place). Les règles
//! sont celles de l'accueil (`library::home::layout`). Ce que les extensions posent sur l'accueil y
//! est une rangée comme les autres, sous le titre qu'ELLES donnent (`library::home::extension_rows`) ;
//! leur place est au compte, ou sur cet appareil face à un serveur qui ne sait pas la garder
//! (`extension_rows_kept`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::home_extension_titles::extension_titles;
use super::pref_shapes::{account_pref_shape, read_shaped_pref};
use super::prefs::{account_pref_document, read_pref_document, write_pref_document};
use super::prefs_lock::home_layout_turn;
use crate::context::CoreContext;
use crate::discovery::reco_view::reco_row_title;
use crate::door::Refusal;
use crate::library::home::extension_rows::{HomeExtensionRow, arranged, plugin_of, separated, unset_at, visible};
use crate::library::home::extension_rows_kept as kept_rows;
use crate::library::home::layout::{HomeRowDescriptor, LibraryRef, merge_hidden_home_rows, reconcile_home_rows};
use crate::library::remote::fetch::Remote;
use crate::library::remote::libraries::{futures_pair, libraries};

const DOCUMENT: &str = "home-layout";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum HomeRowsIntent {
    HomeRowsEditor {
        /// La langue des titres que les extensions donnent (« fr », « en »).
        #[serde(default)]
        lang: String,
    },
    /// La partie visible éditée (ordre, rangées allumées).
    HomeRowsSave {
        visible: Vec<HomeRowDescriptor>,
        #[serde(default)]
        lang: String,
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
    /// Le titre lui-même, déjà dans la langue : celui qu'une extension donne à sa rangée (`label_key` est alors vide).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    /// Sa place se garde sur CET APPAREIL : le serveur ne sait pas la garder au compte.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub on_device: bool,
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
pub(super) async fn layout(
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

fn entries(
    rows: &[HomeRowDescriptor],
    libraries: &[LibraryRef],
    titles: &BTreeMap<String, String>,
    at_account: bool,
) -> Vec<HomeRowEntry> {
    let entry = |row: &HomeRowDescriptor| {
        let title = titles.get(&row.key).cloned();
        let (label_key, param_name, param_value) = match title {
            Some(_) => Default::default(),
            None => label_of(&row.key, libraries),
        };
        HomeRowEntry {
            key: row.key.clone(),
            enabled: row.enabled,
            label_key,
            param_name,
            param_value,
            title,
            on_device: !at_account && plugin_of(&row.key).is_some(),
        }
    };
    rows.iter().map(entry).collect()
}

/// Écrit la mise en page au compte ; `placed` : les rangées d'extension, quand ce serveur sait les garder.
async fn write_layout(
    context: &CoreContext,
    doc: &Value,
    rows: &[HomeRowDescriptor],
    placed: Option<&[HomeExtensionRow]>,
) -> Result<(), Refusal> {
    // La route n'accepte que la mise en page elle-même (`layoutSchema`).
    let mut body = doc.get("layout").cloned().unwrap_or_else(|| doc.clone());
    if let Some(object) = body.as_object_mut() {
        for read_only in ["stored", "catalog", "extensionRows"] {
            object.remove(read_only);
        }
    }
    let invalid = |_| Refusal("accounts_pref_invalid");
    body["rows"] = serde_json::to_value(rows).map_err(invalid)?;
    if let Some(placed) = placed {
        body["extensionRows"] = serde_json::to_value(placed).map_err(invalid)?;
    }
    let document = account_pref_document(DOCUMENT).ok_or(Refusal("accounts_pref_document_unknown"))?;
    write_pref_document(context, document, &body).await?;
    Ok(())
}

pub async fn handle_home_rows(context: &CoreContext, intent: HomeRowsIntent) -> Result<HomeRowsAnswer, Refusal> {
    let capabilities: Vec<String> = context.capabilities.server().into_iter().map(str::to_owned).collect();
    let lang = match &intent {
        HomeRowsIntent::HomeRowsEditor { lang } | HomeRowsIntent::HomeRowsSave { lang, .. } => lang.clone(),
    };
    let _turn = match &intent {
        HomeRowsIntent::HomeRowsSave { .. } => Some(home_layout_turn(context).await),
        HomeRowsIntent::HomeRowsEditor { .. } => None,
    };
    let (read, titles) = futures_pair(layout(context), extension_titles(context, &lang)).await;
    let (doc, full, catalog, refs) = read?;
    let kept = kept_rows::kept(context, &doc).await;
    let at_account = kept_rows::at_account(context);
    // Ce que l'éditeur montre d'une mise en page : ce que le serveur sert, et les extensions là aujourd'hui.
    let shown = |rows: &[HomeRowDescriptor], placed: &[HomeExtensionRow]| {
        let mut rows = visible(&arranged(rows, placed), catalog.as_deref(), &capabilities);
        rows.retain(|row| plugin_of(&row.key).is_none() || titles.contains_key(&row.key));
        for key in titles.keys() {
            if !rows.iter().any(|row| &row.key == key) {
                let row = HomeRowDescriptor {
                    key: key.clone(),
                    enabled: true,
                };
                rows.insert(unset_at(&rows), row);
            }
        }
        entries(&rows, &refs, &titles, at_account)
    };
    match intent {
        HomeRowsIntent::HomeRowsEditor { .. } => Ok(HomeRowsAnswer::HomeRowsEditor(shown(&full, &kept))),
        HomeRowsIntent::HomeRowsSave { visible: edited, .. } => {
            let (rows, placed) = separated(&edited, &kept);
            let merged = merge_hidden_home_rows(&full, &rows, catalog.as_deref());
            // Seule la rangée d'une extension a bougé, et l'appareil la garde : le compte n'a rien à écrire.
            if at_account || merged != full {
                write_layout(context, &doc, &merged, at_account.then_some(placed.as_slice())).await?;
            }
            if at_account {
                // Le compte a tout : ce que l'appareil n'a pas pu oublier ne refuse pas un geste abouti.
                let _ = kept_rows::keep_on_device(context, &[]).await;
            } else {
                kept_rows::keep_on_device(context, &placed).await?;
            }
            Ok(HomeRowsAnswer::HomeRowsSave(shown(&merged, &placed)))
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
