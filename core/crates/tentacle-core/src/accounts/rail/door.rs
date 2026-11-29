//! Le rail par profil par la PORTE. Le cœur lit et écrit lui-même les trois
//! clés du rail (stockage de l'app) ; l'identité active est le compte de la
//! session en cours (`tentacle_user` : le compte jumelé, ou le profil ouvert).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::profiles::{
    ProfileRailEntry, RAIL_LIBRARIES_STORAGE_KEY, RAIL_PROFILES_STORAGE_KEY, RAIL_STORAGE_KEY, RailLayout,
};
use super::setup::{
    RailSetupChoice, RailSetupInput, RailSetupLatch, RailSetupProfile, RailSetupStatus, decide_rail_setup,
    is_rail_setup_pending, rail_layout_from_setup, rail_setup_target_ids, settle_rail_setup,
};
use super::store::{ActiveRail, RailStore, RailWrite};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HostError;

/// Un geste sur le rail de l'identité active, ou d'un profil nommé.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RailAction {
    /// Rien : lire seulement.
    Read,
    Toggle {
        entry_key: String,
    },
    ShowAll,
    SetOrder {
        order: Vec<String>,
    },
    ResetOrder,
    CompleteSetup {
        user_id: String,
        layout: RailLayout,
    },
    SkipSetup {
        user_id: String,
    },
    ReopenSetup {
        user_id: String,
    },
    ApplyLayoutTo {
        from_user_id: String,
        to_user_ids: Vec<String>,
    },
    NoteLibraryCount {
        user_id: String,
        #[ts(type = "number")]
        count: i64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RailIntent {
    /// Le magasin du rail : ce que l'identité active voit, après le geste demandé.
    Rail {
        /// Le geste (`{ kind: "read" }` : lire seulement).
        action: RailAction,
    },
    /// `decideRailSetup`, tenue par identité (`settleRailSetup`).
    RailSetup {
        #[serde(default)]
        previous: Option<RailSetupLatch>,
        input: RailSetupInput,
    },
    /// `railLayoutFromSetup` : la disposition qui découle du choix de la page.
    RailSetupLayout {
        current: RailLayout,
        catalog_keys: Vec<String>,
        choice: RailSetupChoice,
    },
    /// `railSetupTargetIds` : à qui le propriétaire peut appliquer sa disposition.
    RailSetupTargets {
        profiles: Option<Vec<RailSetupProfile>>,
        identity: Option<String>,
    },
}

/// L'entrée d'une identité dans le magasin.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RailProfile {
    pub user_id: String,
    #[serde(flatten)]
    #[ts(flatten)]
    pub entry: ProfileRailEntry,
}

/// Le rail après un geste.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RailReading {
    pub active: ActiveRail,
    /// Le geste a changé quelque chose (et le cœur l'a écrit).
    pub changed: bool,
    /// Toutes les entrées par identité.
    pub profiles: Vec<RailProfile>,
    /// Le dernier nombre de bibliothèques vu par l'identité active ; rien : jamais vu.
    #[ts(type = "number | null")]
    pub library_count: Option<i64>,
    /// Une préconfiguration reste-t-elle à proposer à l'identité active (`isRailSetupPending`) ?
    pub setup_pending: bool,
}

/// La décision de la préconfiguration.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RailSetupReading {
    pub status: RailSetupStatus,
    pub latch: RailSetupLatch,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum RailAnswer {
    Rail(Box<RailReading>),
    RailSetup(RailSetupReading),
    RailSetupLayout(RailLayout),
    RailSetupTargets(Vec<String>),
}

fn apply(store: &mut RailStore, identity: Option<&str>, action: RailAction) -> Option<RailWrite> {
    match action {
        RailAction::Read => None,
        RailAction::Toggle { entry_key } => store.toggle(identity, &entry_key),
        RailAction::ShowAll => store.show_all(identity),
        RailAction::SetOrder { order } => store.set_order(identity, &order),
        RailAction::ResetOrder => store.reset_order(identity),
        RailAction::CompleteSetup { user_id, layout } => store.complete_setup(&user_id, &layout),
        RailAction::SkipSetup { user_id } => store.skip_setup(&user_id),
        RailAction::ReopenSetup { user_id } => store.reopen_setup(&user_id),
        RailAction::ApplyLayoutTo {
            from_user_id,
            to_user_ids,
        } => store.apply_layout_to(&from_user_id, &to_user_ids),
        RailAction::NoteLibraryCount { user_id, count } => store.note_library_count(&user_id, count),
    }
}

pub async fn handle_rail(context: &CoreContext, intent: RailIntent) -> Result<RailAnswer, Refusal> {
    Ok(match intent {
        RailIntent::Rail { action } => {
            let kept = &context.services.store;
            let host = |error: HostError| Refusal(error.code());
            let (profiles, device) = (
                kept.get(RAIL_PROFILES_STORAGE_KEY).await.map_err(host)?,
                kept.get(RAIL_STORAGE_KEY).await.map_err(host)?,
            );
            let libraries = kept.get(RAIL_LIBRARIES_STORAGE_KEY).await.map_err(host)?;
            let identity = context.session.user_id();
            let mut store = RailStore::read(profiles.as_deref(), device.as_deref(), libraries.as_deref());
            let write = apply(&mut store, identity.as_deref(), action);
            if let Some(write) = write.as_ref() {
                kept.set(write.key, &write.value).await.map_err(host)?;
            }
            let active = store.active(identity.as_deref());
            let library_count = active
                .identity
                .as_deref()
                .and_then(|identity| store.library_count(identity));
            RailAnswer::Rail(Box::new(RailReading {
                setup_pending: active.identity.is_some() && is_rail_setup_pending(active.setup_done, library_count),
                active,
                changed: write.is_some(),
                profiles: store
                    .rails
                    .into_iter()
                    .map(|(user_id, entry)| RailProfile { user_id, entry })
                    .collect(),
                library_count,
            }))
        }
        RailIntent::RailSetup { previous, input } => {
            let latch = settle_rail_setup(previous.as_ref(), &input);
            RailAnswer::RailSetup(RailSetupReading {
                status: decide_rail_setup(&input),
                latch,
            })
        }
        RailIntent::RailSetupLayout {
            current,
            catalog_keys,
            choice,
        } => RailAnswer::RailSetupLayout(rail_layout_from_setup(&current, &catalog_keys, &choice)),
        RailIntent::RailSetupTargets { profiles, identity } => {
            RailAnswer::RailSetupTargets(rail_setup_target_ids(profiles.as_deref(), identity.as_deref()))
        }
    })
}
