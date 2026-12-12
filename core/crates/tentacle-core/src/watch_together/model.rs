//! Les ÉTATS de Watch Together tels qu'ils traversent le réseau — le contrat
//! de `types/watchTogetherMessages.ts` (shared), recopié par le serveur.
//!
//! ⚠️ Les noms de champs traversent : ils ne se renomment jamais. Les valeurs
//! fermées côté TypeScript (`pauseReason`, `waitCause`, `cause`) restent ici
//! des TEXTES : un serveur plus récent qui en dirait une nouvelle ne doit pas
//! faire refuser l'état entier — le TypeScript ne le refuse pas non plus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Un membre de la salle.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtMember {
    pub user_id: String,
    pub username: String,
    #[serde(default)]
    pub has_avatar: bool,
    /// Le repère de sa photo (`PrimaryImageTag`) : l'adresse change avec la photo, sinon le cache garde
    /// l'ancienne. Absent d'un serveur d'avant : l'adresse sans repère, comme avant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_tag: Option<String>,
    #[serde(default)]
    pub online: bool,
    #[serde(default)]
    pub in_playback: bool,
    #[serde(default)]
    pub buffering: bool,
    #[serde(default)]
    pub playback_error: bool,
    #[serde(default)]
    pub is_host: bool,
    #[serde(default)]
    pub joined_at: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub protocol_version: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rtt_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub drift_ms: Option<f64>,
}

/// Saut de passage armé par le serveur — le même décompte pour tous.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtPendingSkip {
    pub segment_type: String,
    pub segment_start_ticks: f64,
    pub to_ticks: f64,
    pub skip_at_position_ticks: f64,
    pub by_user_id: Option<String>,
}

/// L'état complet d'une salle, rediffusé à chaque mutation (`epoch + 1`).
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtRoomState {
    pub group_id: String,
    pub host_user_id: String,
    pub epoch: f64,
    pub item_id: Option<String>,
    pub paused: bool,
    pub position_ticks: f64,
    pub state_at_server_time: f64,
    /// `"user"`, `"buffering"` ou rien.
    pub pause_reason: Option<String>,
    #[serde(default)]
    pub waiting_for_user_ids: Vec<String>,
    #[serde(default)]
    pub members: Vec<WtMember>,
    /// Les réglages de lecture de l'HÔTE (contrat de l'axe lecture) : relayés tels quels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "unknown")]
    pub host_playback_settings: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub barrier_id: Option<f64>,
    /// `"buffering"`, `"seek"`, `"skip"`, `"play"` — absent quand la salle n'attend pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub wait_cause: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pending_skip: Option<WtPendingSkip>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub all_ready: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub seek_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub arriving_user_ids: Option<Vec<String>>,
}

impl WtRoomState {
    pub fn member(&self, user_id: &str) -> Option<&WtMember> {
        self.members.iter().find(|member| member.user_id == user_id)
    }

    pub fn is_waiting_for(&self, user_id: &str) -> bool {
        self.waiting_for_user_ids.iter().any(|id| id == user_id)
    }

    pub fn pause_reason_is(&self, reason: &str) -> bool {
        self.pause_reason.as_deref() == Some(reason)
    }
}

/// Une invitation reçue.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtInvite {
    pub invite_id: String,
    pub group_id: String,
    pub from_user_id: String,
    pub from_username: String,
    pub item_id: Option<String>,
    pub item_name: Option<String>,
}

/// Un message du chat de groupe.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtChatMessage {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub text: String,
    pub at: f64,
    /// `"admin"` : un message de l'administration. Absent : un membre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub header: Option<String>,
}

/// L'auteur d'un message de l'administration : aucun compte ne s'appelle ainsi.
pub const WT_CHAT_ADMIN_ID: &str = "admin";

/// Ce message vient-il de l'administration (et non d'un membre) ?
pub fn is_admin_chat_message(message: &WtChatMessage) -> bool {
    message.from.as_deref() == Some("admin")
}

/// Ce qu'un appareil NON lié sait de la salle de son compte (`wt:elsewhere`).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtElsewhere {
    pub group_id: String,
    pub host_username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub host_user_id: Option<String>,
    pub item_id: Option<String>,
    pub member_count: f64,
    pub device_count: f64,
}

/// Refus de `POST /group/join-here` : rien à rejoindre depuis cet appareil.
pub const WT_NOT_ELSEWHERE: &str = "not_elsewhere";

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_room_state_round_trips_without_inventing_fields() {
        let wire = json!({
            "groupId": "g1", "hostUserId": "u1", "epoch": 7, "itemId": null, "paused": true,
            "positionTicks": 50000000, "stateAtServerTime": 1794000000000_i64, "pauseReason": "buffering",
            "waitingForUserIds": ["u2"],
            "members": [{
                "userId": "u1", "username": "Alice", "hasAvatar": true, "online": true, "inPlayback": true,
                "buffering": false, "playbackError": false, "isHost": true, "joinedAt": 1, "protocolVersion": 2
            }],
            "barrierId": 3, "waitCause": "seek"
        });
        let state: WtRoomState = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(state.barrier_id, Some(3.0));
        assert!(state.is_waiting_for("u2"));
        // Rien d'absent n'est écrit, rien d'entier ne prend de décimale.
        assert!(super::super::parity_eq(&serde_json::to_value(&state).unwrap(), &wire));
        assert!(
            super::super::js_num::to_wire_json(&state)
                .unwrap()
                .contains(r#""positionTicks":50000000,"#)
        );
    }

    #[test]
    fn an_unknown_reason_from_a_newer_server_does_not_refuse_the_state() {
        let state: WtRoomState = serde_json::from_value(json!({
            "groupId": "g", "hostUserId": "u", "epoch": 1, "itemId": "i", "paused": true, "positionTicks": 0,
            "stateAtServerTime": 0, "pauseReason": "maintenance", "futureField": { "x": 1 }
        }))
        .unwrap();
        assert_eq!(state.pause_reason.as_deref(), Some("maintenance"));
        assert!(state.members.is_empty());
    }
}
