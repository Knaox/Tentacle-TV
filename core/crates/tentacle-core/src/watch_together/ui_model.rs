//! Ce que montrent les écrans de la séance, en règles PURES — portage de
//! `watchTogether/ui/roomModel.ts` (ordre des membres, leur état en mots, qui
//! peut exclure, le voile d'attente du lecteur) et `ui/elsewhereLabel.ts`
//! (l'avis « groupe sur un autre appareil »), à l'identique.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::model::{WtElsewhere, WtMember, WtRoomState};
use super::presentation::{WtMemberStatus, member_status, member_status_label_key};

/// Une ligne de membre : l'état DIT EN MOTS (jamais la couleur seule).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtMemberRow {
    pub member: WtMember,
    pub is_self: bool,
    pub status: WtMemberStatus,
    /// La clé de l'espace `watchTogether`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label_key: crate::wire::FixedStr,
    pub can_kick: bool,
}

/// L'hôte d'abord, puis soi, puis les autres par ordre d'arrivée (rien ne saute sous le doigt).
pub fn room_member_rows(room: &WtRoomState, self_id: Option<&str>) -> Vec<WtMemberRow> {
    let self_is_host = self_id.is_some_and(|id| room.host_user_id == id);
    let rank = |member: &WtMember| -> u8 {
        if member.is_host {
            0
        } else if Some(member.user_id.as_str()) == self_id {
            1
        } else {
            2
        }
    };
    let mut members: Vec<&WtMember> = room.members.iter().collect();
    // Tri STABLE, comme `Array.prototype.sort` : à rang et arrivée égaux, l'ordre servi.
    members.sort_by(|a, b| rank(a).cmp(&rank(b)).then(a.joined_at.total_cmp(&b.joined_at)));
    members
        .into_iter()
        .map(|member| {
            let is_self = Some(member.user_id.as_str()) == self_id;
            WtMemberRow {
                member: member.clone(),
                is_self,
                status: member_status(member),
                label_key: member_status_label_key(member),
                can_kick: self_is_host && !is_self,
            }
        })
        .collect()
}

/// Une clé de l'espace `watchTogether` et ses paramètres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WtLabel {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "Record<string, string | number>")]
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub params: Option<BTreeMap<&'static str, Value>>,
}

impl WtLabel {
    fn bare(key: &'static str) -> Self {
        Self { key, params: None }
    }

    fn with(key: &'static str, name: &'static str, value: impl Into<Value>) -> Self {
        Self {
            key,
            params: Some(BTreeMap::from([(name, value.into())])),
        }
    }
}

/// Les AUTRES membres que la salle attend (mon chargement a déjà son indicateur).
fn waiting_others<'a>(room: &'a WtRoomState, self_id: Option<&str>) -> Vec<&'a WtMember> {
    room.waiting_for_user_ids
        .iter()
        .filter(|id| Some(id.as_str()) != self_id)
        .filter_map(|id| room.member(id))
        .collect()
}

/// Le voile d'attente du lecteur, ou rien.
pub fn waiting_notice(room: Option<&WtRoomState>, self_id: Option<&str>) -> Option<WtLabel> {
    let room = room.filter(|room| room.paused)?;
    let others = waiting_others(room, self_id);
    let only = match others.as_slice() {
        [] => return None,
        [only] => *only,
        _ if room.wait_cause.as_deref().is_some_and(|cause| cause != "buffering") => {
            return Some(WtLabel::bare("syncing"));
        }
        many => return Some(WtLabel::with("membersBuffering", "count", many.len())),
    };
    if room.wait_cause.as_deref().is_some_and(|cause| cause != "buffering") {
        return Some(WtLabel::bare("syncing"));
    }
    let arriving = room
        .arriving_user_ids
        .as_ref()
        .is_some_and(|ids| ids.contains(&only.user_id));
    let key = if arriving {
        "waitingForMember"
    } else {
        "memberBuffering"
    };
    Some(WtLabel::with(key, "name", only.username.clone()))
}

/// L'avis « groupe sur un autre appareil » : le mien, celui d'un autre nommé, ou la phrase neutre.
pub fn elsewhere_label(elsewhere: &WtElsewhere, self_id: Option<&str>) -> WtLabel {
    if self_id.is_some_and(|id| elsewhere.host_user_id.as_deref() == Some(id)) {
        return WtLabel::bare("elsewhereActiveOwn");
    }
    if !elsewhere.host_username.is_empty() {
        return WtLabel::with("elsewhereActiveWithHost", "name", elsewhere.host_username.clone());
    }
    WtLabel::bare("elsewhereActive")
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct RoomInput {
        room: WtRoomState,
        self_id: Option<String>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct ElsewhereInput {
        elsewhere: WtElsewhere,
        self_id: Option<String>,
    }

    #[test]
    fn matches_the_typescript_rules_on_the_shared_cases() {
        for case in parity::load::<RoomInput, Value>("watch_together/room_model.cases.json") {
            let self_id = case.input.self_id.as_deref();
            let got = json!({
                "rows": room_member_rows(&case.input.room, self_id),
                "waiting": waiting_notice(Some(&case.input.room), self_id),
            });
            parity::assert_same_json(&got, &case.expected, &case.name);
        }
        for case in parity::load::<ElsewhereInput, Value>("watch_together/elsewhere_label.cases.json") {
            let got = elsewhere_label(&case.input.elsewhere, case.input.self_id.as_deref());
            parity::assert_same_json(&got, &case.expected, &case.name);
        }
    }
}
