//! Ce que la porte rend de la suppression en bibliothèque (`library.*`).

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::FEATURE;
use super::index::{DeletableIndex, ids_index, library_index};
use super::rights::{DeletionRights, allowed_in, allowed_somewhere, read_rights};
use super::run::{Summary, run, stop};
use super::selection::{Gesture, Preview, Selection, apply, confirmation_preview};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::catalog::browse::BrowseState;
use crate::library::catalog::query::CatalogFilters;
use crate::library::remote::browse_cards::browse_filters;
use crate::library::remote::fetch::Remote;

/// Ce qu'un relevé couvre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "DeletionScope")]
pub enum Scope {
    /// Toute une bibliothèque, avec les filtres et le tri de sa grille.
    Library {
        library_id: String,
        #[serde(default)]
        filters: Box<CatalogFilters>,
    },
    /// Ces titres-là (recherche, fiche).
    Ids { ids: Vec<String> },
    /// Toute une bibliothèque, d'après l'état de sa barre (l'écran Dioxus : la
    /// requête du catalogue est celle de sa grille, `browseCards`).
    Browse {
        library_id: String,
        state: Box<BrowseState>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DeletionIntent {
    /// Où ce compte peut supprimer ; avec `libraryId`, s'il le peut dans celle-ci.
    #[serde(rename = "deletionRights")]
    Rights {
        #[ts(optional = nullable)]
        library_id: Option<String>,
    },
    /// Relève ce que ce compte peut supprimer (il devient le relevé de la sélection).
    #[serde(rename = "deletionIndex")]
    Index { scope: Scope },
    /// Un geste sur la sélection en cours.
    #[serde(rename = "deletionSelect")]
    Select { gesture: Gesture },
    /// Les noms à montrer dans la confirmation (cinq par défaut).
    #[serde(rename = "deletionPreview")]
    Preview {
        #[ts(optional = nullable)]
        shown: Option<usize>,
    },
    /// Supprime la sélection en cours (ou ces titres-là), lot après lot.
    #[serde(rename = "deletionRun")]
    Run {
        #[ts(optional = nullable)]
        ids: Option<Vec<String>>,
    },
    /// Arrête la suppression en cours avant son prochain lot.
    #[serde(rename = "deletionStop")]
    Stop {},
}

/// Où ce compte peut supprimer, et ce que l'écran en tire.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeletionRightsView {
    pub rights: DeletionRights,
    /// Dans la bibliothèque demandée ; `null` sans `libraryId`.
    pub allowed_here: Option<bool>,
    pub allowed_somewhere: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum DeletionAnswer {
    #[serde(rename = "deletionRights")]
    Rights(DeletionRightsView),
    #[serde(rename = "deletionIndex")]
    Index(DeletableIndex),
    #[serde(rename = "deletionSelect")]
    Select(Selection),
    #[serde(rename = "deletionPreview")]
    Preview(Preview),
    #[serde(rename = "deletionRun")]
    Run(Summary),
    /// `true` : une suppression était en cours, elle s'arrêtera.
    #[serde(rename = "deletionStop")]
    Stop(bool),
}

/// Le relevé et la sélection en cours (un seul mode de suppression à l'écran).
#[derive(Default)]
struct DeletionSession {
    index: DeletableIndex,
    selection: Selection,
}

pub async fn handle(context: &CoreContext, intent: DeletionIntent) -> Result<DeletionAnswer, Refusal> {
    Ok(match intent {
        DeletionIntent::Rights { library_id } => {
            let rights = read_rights(context, &FEATURE).await?;
            DeletionAnswer::Rights(DeletionRightsView {
                allowed_here: library_id.as_deref().map(|id| allowed_in(&rights, id)),
                allowed_somewhere: allowed_somewhere(&rights),
                rights,
            })
        }
        DeletionIntent::Index { scope } => {
            let remote = Remote::open(context)?;
            let index = match &scope {
                Scope::Library { library_id, filters } => library_index(&remote, library_id, filters).await?,
                Scope::Ids { ids } => ids_index(&remote, ids).await?,
                Scope::Browse { library_id, state } => {
                    let filters = browse_filters(context, &remote, library_id, state).await;
                    library_index(&remote, library_id, &filters).await?
                }
            };
            context.with_state(|session: &mut DeletionSession| {
                // Ce qui n'est plus là, ou plus supprimable, quitte la sélection.
                let present: Vec<String> = index.entries.iter().map(|entry| entry.id.clone()).collect();
                session.selection = apply(&session.selection, &Gesture::Prune { present }, &index);
                session.index = index.clone();
            });
            DeletionAnswer::Index(index)
        }
        DeletionIntent::Select { gesture } => {
            DeletionAnswer::Select(context.with_state(|session: &mut DeletionSession| {
                session.selection = apply(&session.selection, &gesture, &session.index);
                session.selection.clone()
            }))
        }
        DeletionIntent::Preview { shown } => {
            DeletionAnswer::Preview(context.read_state(|session: &DeletionSession| {
                let names_by_id: HashMap<&str, &str> = session
                    .index
                    .entries
                    .iter()
                    .map(|entry| (entry.id.as_str(), entry.name.as_str()))
                    .collect();
                let names: Vec<String> = session
                    .selection
                    .selected
                    .iter()
                    .filter_map(|id| names_by_id.get(id.as_str()).map(|name| (*name).to_owned()))
                    .collect();
                confirmation_preview(&names, shown.unwrap_or(5))
            }))
        }
        DeletionIntent::Run { ids } => {
            let ids = ids
                .unwrap_or_else(|| context.read_state(|session: &DeletionSession| session.selection.selected.clone()));
            let provider = context.capabilities.provider_of(&FEATURE, context);
            let summary = run(context, provider, &ids).await?;
            // Les titres partis quittent le relevé et la sélection.
            context.with_state(|session: &mut DeletionSession| {
                let removed: HashSet<&str> = summary.removed.iter().map(String::as_str).collect();
                session
                    .index
                    .entries
                    .retain(|entry| !removed.contains(entry.id.as_str()));
                let present: Vec<String> = session.index.entries.iter().map(|entry| entry.id.clone()).collect();
                session.selection = apply(&session.selection, &Gesture::Prune { present }, &session.index);
            });
            DeletionAnswer::Run(summary)
        }
        DeletionIntent::Stop {} => DeletionAnswer::Stop(stop(context)),
    })
}
