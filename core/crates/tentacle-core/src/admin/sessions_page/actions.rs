//! Les GESTES du tableau de bord (`useAdminSessionActions`) : pause, reprise,
//! arrêt d'une session ; un message à une session ou à une salle ; l'arrêt
//! d'une salle (qui la FERME si personne n'y lit, `sessions.groupChat`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::admin::call::{CallMethod, admin_call};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::text::encode_uri_component;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "AdminSessionAction")]
pub enum SessionAction {
    /// `Pause`, `Unpause` ou `Stop` envoyé à une session.
    Playstate {
        #[serde(rename = "sessionId")]
        session_id: String,
        command: String,
    },
    /// Un bandeau sur l'écran d'une session.
    Message {
        #[serde(rename = "sessionId")]
        session_id: String,
        header: String,
        text: String,
        #[serde(rename = "timeoutMs")]
        timeout_ms: Option<u32>,
    },
    /// Un message à une salle (son chat, ou un bandeau par lecteur).
    GroupMessage {
        #[serde(rename = "groupId")]
        group_id: String,
        header: String,
        text: String,
        #[serde(rename = "timeoutMs")]
        timeout_ms: Option<u32>,
    },
    /// Arrêter pour tous.
    GroupStop {
        #[serde(rename = "groupId")]
        group_id: String,
    },
}

/// Combien de lecteurs ont reçu un geste de salle (`AdminGroupActionResultDto`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminSessionActionResult")]
pub struct SessionActionResult {
    pub delivered: u32,
    pub total: u32,
    pub dissolved: bool,
    pub via_chat: bool,
}

fn message_body(header: &str, text: &str, timeout_ms: Option<u32>) -> Value {
    let mut body = json!({ "header": header, "text": text });
    if let Some(timeout) = timeout_ms {
        body["timeoutMs"] = json!(timeout);
    }
    body
}

/// `admin.sessionAction` — refusé tel quel (`commandRefused`) pour une commande inconnue.
pub async fn session_action(context: &CoreContext, action: &SessionAction) -> Result<SessionActionResult, Refusal> {
    let (path, body) = match action {
        SessionAction::Playstate { session_id, command } => {
            if !matches!(command.as_str(), "Pause" | "Unpause" | "Stop") {
                return Err(Refusal("command_refused"));
            }
            let path = format!("/api/admin/sessions/{}/playstate", encode_uri_component(session_id));
            (path, json!({ "command": command }))
        }
        SessionAction::Message {
            session_id,
            header,
            text,
            timeout_ms,
        } => (
            format!("/api/admin/sessions/{}/message", encode_uri_component(session_id)),
            message_body(header, text, *timeout_ms),
        ),
        SessionAction::GroupMessage {
            group_id,
            header,
            text,
            timeout_ms,
        } => (
            format!("/api/admin/watch-groups/{}/message", encode_uri_component(group_id)),
            message_body(header, text, *timeout_ms),
        ),
        SessionAction::GroupStop { group_id } => (
            format!("/api/admin/watch-groups/{}/stop", encode_uri_component(group_id)),
            Value::Null,
        ),
    };
    let body = (!body.is_null()).then_some(body);
    let answer = admin_call(context, CallMethod::Post, &path, body.as_ref()).await?;
    let count = |key: &str| answer.get(key).and_then(Value::as_u64).unwrap_or(0) as u32;
    let flag = |key: &str| answer.get(key).and_then(Value::as_bool).unwrap_or(false);
    Ok(SessionActionResult {
        delivered: count("delivered"),
        total: count("total"),
        dissolved: flag("dissolved"),
        via_chat: flag("viaChat"),
    })
}
