//! La SÉLECTION MULTIPLE de titres d'Octave, par la porte (`octave.selection`) : les règles de
//! `@tentacle-tv/shared/octave` › `selection/` (web, bureau, mobile), portées ici une fois pour toutes les
//! plateformes. Pures : l'état de la sélection vit chez le client, qui le passe et le reçoit. L'ajout groupé à une
//! playlist (`bulkAdd`, `pickAdd`) compte les doublons par la règle « même morceau » (`octave::twins`) ; le retrait
//! d'une playlist (`removal`, `restoreOrder`) sait remettre chaque titre à sa place (`removal.rs`).

mod actions;
mod removal;
mod rules;

#[cfg(test)]
mod parity_tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::twins::{AddPick, BulkAddPlan, TwinEntry, TwinPending, TwinTrack, bulk_add_plan, tracks_to_add};

pub use actions::{
    BulkLikeTrack, LikeHint, LikePlan, SelectionContext, bulk_like_plan, is_destructive_selection_action,
    selection_action_label, selection_actions,
};
pub use removal::{EntryRemoval, RemovalPending, RemovalPlan, RemovalRow, WaitRemoval, removal_plan, restore_order};
pub use rules::{
    ClickModifiers, SelectionState, apply_gesture, click_gesture, is_selecting, open_selection, ordered_keys,
    prune_selection, select_all,
};

/// Une question sur une sélection.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSelectionAsk")]
pub enum SelectionAsk {
    /// Ce que fait un clic sur une rangée : « toggle », « range » ou « play ».
    Click {
        #[serde(default)]
        modifiers: ClickModifiers,
        #[serde(default)]
        selecting: bool,
    },
    /// Un geste (« toggle », « range ») sur un titre de la liste `owner`.
    Apply {
        #[serde(default)]
        state: SelectionState,
        owner: String,
        order: Vec<String>,
        key: String,
        gesture: String,
    },
    /// « Sélectionner » : ouverte, vide.
    Open { owner: String },
    /// Tout choisir.
    SelectAll {
        owner: String,
        order: Vec<String>,
        #[serde(default)]
        open: bool,
    },
    /// La liste a changé : ce qui n'y est plus quitte la sélection.
    Prune {
        #[serde(default)]
        state: SelectionState,
        owner: String,
        order: Vec<String>,
    },
    /// Les clés choisies, dans l'ordre affiché.
    Ordered { order: Vec<String>, keys: Vec<String> },
    /// Les gestes de la barre, et le cœur groupé.
    Actions {
        context: SelectionContext,
        #[serde(default)]
        tracks: Vec<BulkLikeTrack>,
    },
    /// Ajouter ces titres à une playlist : les nouveaux, les doublons (entrées et ajouts en attente). `skip` : les
    /// clés que le geste ne sait pas faire entrer, laissées de côté.
    BulkAdd {
        tracks: Vec<TwinTrack>,
        #[serde(default)]
        entries: Vec<TwinEntry>,
        #[serde(default)]
        pending: Vec<TwinPending>,
        playlist_id: String,
        #[serde(default)]
        skip: Vec<String>,
    },
    /// Ce qui entre selon le choix devant les doublons (« all », « skip », « cancel »).
    PickAdd { plan: BulkAddPlan, choice: String },
    /// Retirer les rangées `keys` d'une playlist : quoi retirer, et de quoi les remettre.
    Removal {
        rows: Vec<RemovalRow>,
        keys: Vec<String>,
        #[serde(default)]
        pending: Vec<RemovalPending>,
    },
    /// « Annuler » : les entrées retirées, dans l'ordre qui rend à chacune sa place.
    RestoreOrder { entries: Vec<EntryRemoval> },
}

/// Un geste de la barre de sélection : son identifiant, sa clé i18n (espace `music`), s'il détruit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSelectionAction")]
pub struct SelectionActionView {
    pub id: String,
    pub label: String,
    pub destructive: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSelectionTold")]
pub struct SelectionTold {
    /// L'état après un geste.
    pub state: Option<SelectionState>,
    /// La liste du geste est-elle en sélection ?
    pub selecting: Option<bool>,
    /// `click` : « toggle », « range » ou « play ».
    pub gesture: Option<String>,
    /// `ordered` : les clés dans l'ordre affiché.
    pub keys: Option<Vec<String>>,
    /// `actions` : les gestes offerts, dans l'ordre.
    pub actions: Option<Vec<SelectionActionView>>,
    /// `actions` : le cœur groupé.
    pub like: Option<LikePlan>,
    /// `bulkAdd` : les nouveaux et les doublons.
    pub bulk_add: Option<BulkAddPlan>,
    /// `pickAdd` : ce qui entre, dans l'ordre (nouveaux, puis doublons) ; absent : « cancel », rien n'entre.
    pub to_add: Option<Vec<AddPick>>,
    /// `removal` : les entrées et les attentes à retirer.
    pub removal: Option<RemovalPlan>,
    /// `restoreOrder` : les entrées à remettre, dans l'ordre.
    pub restore: Option<Vec<EntryRemoval>>,
}

fn with_state(state: SelectionState, owner: &str) -> SelectionTold {
    SelectionTold {
        selecting: Some(is_selecting(&state, owner)),
        state: Some(state),
        ..SelectionTold::default()
    }
}

pub fn selection(ask: SelectionAsk) -> SelectionTold {
    match ask {
        SelectionAsk::Click { modifiers, selecting } => SelectionTold {
            gesture: Some(click_gesture(modifiers, selecting).to_owned()),
            ..SelectionTold::default()
        },
        SelectionAsk::Apply {
            state,
            owner,
            order,
            key,
            gesture,
        } => with_state(apply_gesture(&state, &owner, &order, &key, &gesture), &owner),
        SelectionAsk::Open { owner } => with_state(open_selection(&owner), &owner),
        SelectionAsk::SelectAll { owner, order, open } => with_state(select_all(&owner, &order, open), &owner),
        SelectionAsk::Prune { state, owner, order } => with_state(prune_selection(&state, &owner, &order), &owner),
        SelectionAsk::Ordered { order, keys } => SelectionTold {
            keys: Some(ordered_keys(&order, &keys)),
            ..SelectionTold::default()
        },
        SelectionAsk::Actions { context, tracks } => SelectionTold {
            actions: Some(
                selection_actions(&context)
                    .into_iter()
                    .map(|id| SelectionActionView {
                        id: id.to_owned(),
                        label: selection_action_label(id).unwrap_or_default().to_owned(),
                        destructive: is_destructive_selection_action(id),
                    })
                    .collect(),
            ),
            like: Some(bulk_like_plan(&tracks)),
            ..SelectionTold::default()
        },
        SelectionAsk::BulkAdd {
            tracks,
            entries,
            pending,
            playlist_id,
            skip,
        } => SelectionTold {
            bulk_add: Some(bulk_add_plan(&tracks, &entries, &pending, &playlist_id, &skip)),
            ..SelectionTold::default()
        },
        SelectionAsk::PickAdd { plan, choice } => SelectionTold {
            to_add: tracks_to_add(&plan, &choice),
            ..SelectionTold::default()
        },
        SelectionAsk::Removal { rows, keys, pending } => SelectionTold {
            removal: Some(removal_plan(&rows, &keys, &pending)),
            ..SelectionTold::default()
        },
        SelectionAsk::RestoreOrder { entries } => SelectionTold {
            restore: Some(restore_order(&entries)),
            ..SelectionTold::default()
        },
    }
}
