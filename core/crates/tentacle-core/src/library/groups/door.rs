//! Ce que la porte rend des groupes (`library.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::library_groups::{
    GroupCandidate, LibraryGroup, LibraryGroupContext, library_group_candidates, library_groups_from_counts,
};
use super::list_groups::{GroupableItem, ItemGroup, group_items};
use super::model::{
    GroupLabel, GroupMode, decade_of, initial_of, letter_label, letter_range_of, rating_label, rating_step_of,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum GroupsIntent {
    /// Les rangées possibles d'une bibliothèque, avant leurs comptes.
    #[serde(rename = "libraryGroupCandidates")]
    LibraryGroupCandidates {
        mode: GroupMode,
        context: LibraryGroupContext,
    },
    /// Les rangées d'une bibliothèque une fois les comptes connus ; `null`
    /// tant qu'il en manque un (un compte inconnu se dit `null`).
    #[serde(rename = "libraryGroupsFromCounts")]
    LibraryGroupsFromCounts {
        mode: GroupMode,
        candidates: Vec<GroupCandidate>,
        counts: Vec<Option<u32>>,
    },
    /// Les rangées d'une liste en mémoire (Ma liste, Mes favoris).
    #[serde(rename = "groupItems")]
    GroupItems { items: Vec<GroupableItem>, mode: GroupMode },
    /// Où un titre se range : sa lettre, sa note, sa décennie.
    #[serde(rename = "groupTitle")]
    GroupTitle {
        title: String,
        #[ts(optional = nullable)]
        rating: Option<f64>,
        #[ts(optional = nullable)]
        year: Option<i32>,
    },
}

/// Où un titre se range.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GroupTitleFacts {
    /// Sa première lettre, sans accent ni signe ; vide s'il n'en a pas.
    pub initial: String,
    /// L'index de sa tranche de lettres (le dernier : « 0 – 9 »).
    pub letter_range: usize,
    pub letter_label: GroupLabel,
    /// Le palier de sa note ; -1 sans note.
    pub rating_step: i32,
    pub rating_label: GroupLabel,
    pub decade: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum GroupsAnswer {
    #[serde(rename = "libraryGroupCandidates")]
    LibraryGroupCandidates(Vec<GroupCandidate>),
    #[serde(rename = "libraryGroupsFromCounts")]
    LibraryGroupsFromCounts(Option<Vec<LibraryGroup>>),
    #[serde(rename = "groupItems")]
    GroupItems(Vec<ItemGroup>),
    #[serde(rename = "groupTitle")]
    GroupTitle(GroupTitleFacts),
}

pub fn handle(intent: GroupsIntent) -> GroupsAnswer {
    match intent {
        GroupsIntent::LibraryGroupCandidates { mode, context } => {
            GroupsAnswer::LibraryGroupCandidates(library_group_candidates(mode, &context))
        }
        GroupsIntent::LibraryGroupsFromCounts {
            mode,
            candidates,
            counts,
        } => GroupsAnswer::LibraryGroupsFromCounts(library_groups_from_counts(mode, &candidates, &counts)),
        GroupsIntent::GroupItems { items, mode } => GroupsAnswer::GroupItems(group_items(&items, mode)),
        GroupsIntent::GroupTitle { title, rating, year } => {
            let letter_range = letter_range_of(&title);
            let step = rating_step_of(rating);
            GroupsAnswer::GroupTitle(GroupTitleFacts {
                initial: initial_of(&title).map(String::from).unwrap_or_default(),
                letter_range,
                letter_label: letter_label(letter_range),
                rating_step: step.map_or(-1, |at| at as i32),
                rating_label: rating_label(step),
                decade: year.map(decade_of),
            })
        }
    }
}
