//! Les droits d'un compte par la PORTE : le contrat d'un bloc, un chemin, la
//! lecture d'un correctif et ses deux contrôles.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::checks::{LocalMoment, UserRightsOptions, patch_against_options, self_lockout_keys};
use super::contract::{
    ACCESS_SCHEDULE_DAYS, SYNC_PLAY_ACCESS, UNRATED_ITEM_TYPES, USER_RIGHTS_FIELDS, USER_RIGHTS_GROUPS,
    USER_RIGHTS_REFUSALS, UserRightsField, UserRightsRefusal,
};
use super::patch::{PatchParse, USER_RIGHTS_LIST_MAX, USER_RIGHTS_TAG_MAX, parse_user_rights_patch};
use super::routes::{USER_RIGHTS_ROUTES, UserRightsRoute, user_rights_path};
use crate::accounts::access::ZoneSpec;
use crate::door::Refusal;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum UserRightsIntent {
    /// Le contrat, d'un bloc : champs, groupes, valeurs, refus, limites, routes.
    UserRights,
    /// `userRightsPath` : le chemin d'une route, paramètres remplis.
    UserRightsPath {
        name: String,
        #[serde(default)]
        params: BTreeMap<String, String>,
    },
    /// `parseUserRightsPatch` : le correctif validé et mis en forme, ou les clés refusées.
    UserRightsParse {
        #[serde(default)]
        #[ts(type = "unknown")]
        body: Value,
    },
    /// `patchAgainstOptions` : les clés qui nomment ce que Jellyfin n'a pas.
    UserRightsAgainstOptions {
        #[ts(type = "Record<string, unknown>")]
        patch: Map<String, Value>,
        options: UserRightsOptions,
    },
    /// `selfLockoutKeys` : ce qu'un administrateur ne se fait pas à lui-même, à cet instant.
    UserRightsSelfLockout {
        #[ts(type = "Record<string, unknown>")]
        patch: Map<String, Value>,
        zone: ZoneSpec,
    },
}

/// Le contrat des droits, d'un bloc.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRightsCatalog {
    pub fields: Vec<UserRightsField>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub groups: Vec<&'static str>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub schedule_days: Vec<&'static str>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub unrated_item_types: Vec<&'static str>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub sync_play_access: Vec<&'static str>,
    pub refusals: Vec<UserRightsRefusal>,
    pub list_max: usize,
    pub tag_max: usize,
    pub routes: Vec<UserRightsRoute>,
}

pub fn user_rights_catalog() -> UserRightsCatalog {
    UserRightsCatalog {
        fields: USER_RIGHTS_FIELDS.to_vec(),
        groups: USER_RIGHTS_GROUPS.to_vec(),
        schedule_days: ACCESS_SCHEDULE_DAYS.to_vec(),
        unrated_item_types: UNRATED_ITEM_TYPES.to_vec(),
        sync_play_access: SYNC_PLAY_ACCESS.to_vec(),
        refusals: USER_RIGHTS_REFUSALS.to_vec(),
        list_max: USER_RIGHTS_LIST_MAX,
        tag_max: USER_RIGHTS_TAG_MAX,
        routes: USER_RIGHTS_ROUTES.to_vec(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum UserRightsAnswer {
    UserRights(Box<UserRightsCatalog>),
    UserRightsPath(String),
    UserRightsParse(PatchParse),
    /// Les clés refusées (vide : tout existe).
    UserRightsAgainstOptions(#[serde(deserialize_with = "crate::wire::fixed")] Vec<&'static str>),
    /// Les clés en cause (vide : rien à refuser).
    UserRightsSelfLockout(#[serde(deserialize_with = "crate::wire::fixed")] Vec<&'static str>),
}

pub fn handle_user_rights(intent: UserRightsIntent, now_ms: i64) -> Result<UserRightsAnswer, Refusal> {
    Ok(match intent {
        UserRightsIntent::UserRights => UserRightsAnswer::UserRights(Box::new(user_rights_catalog())),
        UserRightsIntent::UserRightsPath { name, params } => {
            UserRightsAnswer::UserRightsPath(user_rights_path(&name, &params)?)
        }
        UserRightsIntent::UserRightsParse { body } => UserRightsAnswer::UserRightsParse(parse_user_rights_patch(&body)),
        UserRightsIntent::UserRightsAgainstOptions { patch, options } => {
            UserRightsAnswer::UserRightsAgainstOptions(patch_against_options(&patch, &options))
        }
        UserRightsIntent::UserRightsSelfLockout { patch, zone } => {
            #[allow(clippy::cast_precision_loss)]
            let now = now_ms as f64;
            let moment = LocalMoment::at(now, zone.offset_at(now));
            UserRightsAnswer::UserRightsSelfLockout(self_lockout_keys(&patch, moment))
        }
    })
}
