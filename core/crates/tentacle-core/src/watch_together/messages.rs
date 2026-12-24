//! Les MESSAGES `wt:*` — ce qu'un lecteur dit au serveur Tentacle, et ce que
//! le serveur lui dit. Contrat de `types/watchTogetherMessages.ts` (shared).
//!
//! ⚠️ GELÉ : ni un nom de message, ni un nom de champ ne change. Un champ
//! absent ne s'écrit pas (comme `undefined` sous `JSON.stringify`). Un message
//! inconnu (serveur plus récent, affinité) se lit `Other` et s'ignore, comme
//! le fait le TypeScript.

use serde::{Deserialize, Serialize};

use super::model::{WtChatMessage, WtElsewhere, WtInvite, WtRoomState};

/// Lecteur → serveur.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum WtClientMessage {
    #[serde(rename = "wt:play", rename_all = "camelCase")]
    Play {
        position_ticks: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        force: Option<bool>,
    },
    #[serde(rename = "wt:pause", rename_all = "camelCase")]
    Pause { position_ticks: f64 },
    #[serde(rename = "wt:seek", rename_all = "camelCase")]
    Seek {
        position_ticks: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seek_token: Option<String>,
    },
    #[serde(rename = "wt:setItem", rename_all = "camelCase")]
    SetItem {
        item_id: String,
        from_item_id: Option<String>,
        /// `"manual"`, `"nextEp"`, `"prevEp"`, `"autonext"`.
        reason: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_position_ticks: Option<f64>,
    },
    #[serde(rename = "wt:buffering", rename_all = "camelCase")]
    Buffering {
        buffering: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rtt_ms: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        position_ticks: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        barrier_id: Option<f64>,
    },
    #[serde(rename = "wt:presence", rename_all = "camelCase")]
    Presence {
        in_playback: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        item_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        protocol_version: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rtt_ms: Option<f64>,
    },
    #[serde(rename = "wt:tick", rename_all = "camelCase")]
    Tick {
        position_ticks: f64,
        paused: bool,
        at_server_time: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rtt_ms: Option<f64>,
    },
    #[serde(rename = "wt:skipPropose", rename_all = "camelCase")]
    SkipPropose {
        segment_type: String,
        is_episode: bool,
        segment_start_ticks: f64,
        to_ticks: f64,
    },
    #[serde(rename = "wt:playbackError", rename_all = "camelCase")]
    PlaybackError { item_id: String },
    #[serde(rename = "wt:autonextDismiss")]
    AutonextDismiss,
    #[serde(rename = "wt:skipIntroDismiss", rename_all = "camelCase")]
    SkipIntroDismiss {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        segment_type: Option<String>,
    },
    #[serde(rename = "wt:goodbye")]
    Goodbye,
    #[serde(rename = "wt:syncRequest")]
    SyncRequest,
    #[serde(rename = "wt:chat")]
    Chat { text: String },
    #[serde(rename = "wt:reaction")]
    Reaction { emoji: String },
    #[serde(rename = "wt:gif")]
    Gif {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        w: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        h: Option<f64>,
    },
    #[serde(rename = "wt:typing")]
    Typing { typing: bool },
}

/// Serveur → lecteurs.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum WtServerMessage {
    #[serde(rename = "wt:state", rename_all = "camelCase")]
    State {
        state: Box<WtRoomState>,
        origin_user_id: Option<String>,
        cause: String,
    },
    #[serde(rename = "wt:autonextDismiss", rename_all = "camelCase")]
    AutonextDismiss { origin_user_id: String },
    #[serde(rename = "wt:skipIntroDismiss", rename_all = "camelCase")]
    SkipIntroDismiss {
        origin_user_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        segment_type: Option<String>,
    },
    #[serde(rename = "wt:invite")]
    Invite { invite: WtInvite },
    #[serde(rename = "wt:inviteGone", rename_all = "camelCase")]
    InviteGone { invite_id: String },
    #[serde(rename = "wt:inviteResult", rename_all = "camelCase")]
    InviteResult {
        invite_id: String,
        to_user_id: String,
        to_username: String,
        accepted: bool,
    },
    #[serde(rename = "wt:dissolved", rename_all = "camelCase")]
    Dissolved {
        group_id: String,
        /// `"kicked"`, `"expired"`, `"dissolved"`, `"access_revoked"`.
        reason: String,
    },
    #[serde(rename = "wt:error")]
    Error {
        /// `"not_in_group"`, `"not_host"`, `"invalid"`, `"stale_item"`.
        code: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message: Option<String>,
    },
    #[serde(rename = "wt:chat")]
    Chat { message: WtChatMessage },
    #[serde(rename = "wt:reaction", rename_all = "camelCase")]
    Reaction {
        user_id: String,
        username: String,
        emoji: String,
        at: f64,
    },
    #[serde(rename = "wt:gif", rename_all = "camelCase")]
    Gif {
        user_id: String,
        username: String,
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        w: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        h: Option<f64>,
        at: f64,
    },
    #[serde(rename = "wt:typing", rename_all = "camelCase")]
    Typing {
        user_id: String,
        username: String,
        typing: bool,
    },
    /// Le titre qui attend dans la salle, selon les droits de CE compte ; `waits` sans titre : il n'y a pas accès.
    #[serde(rename = "wt:program", rename_all = "camelCase")]
    Program {
        #[serde(default)]
        item_id: Option<String>,
        #[serde(default)]
        waits: bool,
    },
    #[serde(rename = "wt:chatHistory", rename_all = "camelCase")]
    ChatHistory {
        group_id: String,
        messages: Vec<WtChatMessage>,
    },
    #[serde(rename = "wt:elsewhere")]
    Elsewhere { elsewhere: Option<WtElsewhere> },
    /// Tout autre message (affinité, serveur plus récent, autre domaine) : ignoré ici.
    #[serde(other)]
    Other,
}

impl WtServerMessage {
    /// Lit un message du socket ; ce qui n'est pas lisible vaut `Other`, jamais une erreur.
    pub fn parse(value: &serde_json::Value) -> Self {
        Self::deserialize(value).unwrap_or(Self::Other)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Le texte qui part sur le réseau, relu : ce que le serveur reçoit.
    fn wire(message: &WtClientMessage) -> serde_json::Value {
        let text = super::super::js_num::to_wire_json(message).unwrap();
        assert!(!text.contains(".0"), "un entier a pris une décimale : {text}");
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn client_messages_are_written_as_the_typescript_writes_them() {
        assert_eq!(
            wire(&WtClientMessage::Play {
                position_ticks: 120_000_000.0,
                force: None
            }),
            json!({ "type": "wt:play", "positionTicks": 120000000 })
        );
        assert_eq!(
            wire(&WtClientMessage::Seek {
                position_ticks: 0.0,
                seek_token: Some("ab12:3".into())
            }),
            json!({ "type": "wt:seek", "positionTicks": 0, "seekToken": "ab12:3" })
        );
        assert_eq!(
            wire(&WtClientMessage::Buffering {
                buffering: false,
                rtt_ms: Some(38.0),
                position_ticks: Some(5.0),
                barrier_id: Some(4.0)
            }),
            json!({ "type": "wt:buffering", "buffering": false, "rttMs": 38, "positionTicks": 5, "barrierId": 4 })
        );
        assert_eq!(
            wire(&WtClientMessage::Presence {
                in_playback: false,
                item_id: None,
                protocol_version: None,
                rtt_ms: None
            }),
            json!({ "type": "wt:presence", "inPlayback": false })
        );
        assert_eq!(
            wire(&WtClientMessage::SetItem {
                item_id: "b".into(),
                from_item_id: None,
                reason: "manual".into(),
                start_position_ticks: Some(0.0)
            }),
            json!({ "type": "wt:setItem", "itemId": "b", "fromItemId": null, "reason": "manual", "startPositionTicks": 0 })
        );
        assert_eq!(wire(&WtClientMessage::Goodbye), json!({ "type": "wt:goodbye" }));
        assert_eq!(
            wire(&WtClientMessage::SkipIntroDismiss { segment_type: None }),
            json!({ "type": "wt:skipIntroDismiss" })
        );
    }

    #[test]
    fn an_unknown_server_message_is_ignored_not_refused() {
        assert_eq!(
            WtServerMessage::parse(&json!({ "type": "wt:affinity:state", "x": 1 })),
            WtServerMessage::Other
        );
        assert_eq!(
            WtServerMessage::parse(&json!({ "type": "reco:update" })),
            WtServerMessage::Other
        );
        assert_eq!(WtServerMessage::parse(&json!("pas un objet")), WtServerMessage::Other);
        // Un état mal formé ne passe pas pour un état.
        assert_eq!(
            WtServerMessage::parse(&json!({ "type": "wt:state", "state": 3 })),
            WtServerMessage::Other
        );
    }

    #[test]
    fn a_state_message_is_read_with_its_cause_and_origin() {
        let message = WtServerMessage::parse(&json!({
            "type": "wt:state", "originUserId": null, "cause": "schedule",
            "state": { "groupId": "g", "hostUserId": "u", "epoch": 2, "itemId": "i", "paused": false,
                       "positionTicks": 10, "stateAtServerTime": 99, "pauseReason": null }
        }));
        match message {
            WtServerMessage::State {
                state,
                origin_user_id,
                cause,
            } => {
                assert_eq!((state.epoch, origin_user_id, cause.as_str()), (2.0, None, "schedule"));
            }
            other => panic!("état attendu, lu {other:?}"),
        }
    }
}
