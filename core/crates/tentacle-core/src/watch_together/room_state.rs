//! L'ÉTAT DE SALLE d'un appareil et ce qu'un nouvel état y change — pendant
//! de `watchTogether/roomState.ts` et `roomNotices.ts` (shared) : réducteur
//! (garde anti-périmé par epoch) et EFFETS d'un `wt:state` (messages à dire,
//! titre à suivre). Chaque plateforme les rend à sa façon, sans rien décider.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{WtInvite, WtRoomState};

/// La séance vue d'un appareil : sa salle, ses invitations reçues.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct WtState {
    pub room: Option<WtRoomState>,
    pub invites: Vec<WtInvite>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum WtAction {
    #[serde(rename = "set_room")]
    SetRoom { room: Option<WtRoomState> },
    #[serde(rename = "room_state")]
    RoomState { state: WtRoomState },
    #[serde(rename = "set_invites")]
    SetInvites { invites: Vec<WtInvite> },
    #[serde(rename = "add_invite")]
    AddInvite { invite: WtInvite },
    #[serde(rename = "remove_invite", rename_all = "camelCase")]
    RemoveInvite { invite_id: String },
}

/// Un état d'un même groupe qui n'avance pas l'epoch est périmé (réseau réordonné).
pub fn is_stale_room_state(prev: Option<&WtRoomState>, next: &WtRoomState) -> bool {
    prev.is_some_and(|prev| prev.group_id == next.group_id && next.epoch <= prev.epoch)
}

pub fn reduce(mut state: WtState, action: WtAction) -> WtState {
    match action {
        WtAction::SetRoom { room } => state.room = room,
        WtAction::RoomState { state: next } => {
            if !is_stale_room_state(state.room.as_ref(), &next) {
                state.room = Some(next);
            }
        }
        WtAction::SetInvites { invites } => state.invites = invites,
        WtAction::AddInvite { invite } => {
            if !state.invites.iter().any(|known| known.invite_id == invite.invite_id) {
                state.invites.push(invite);
            }
        }
        WtAction::RemoveInvite { invite_id } => state.invites.retain(|invite| invite.invite_id != invite_id),
    }
    state
}

/// Un message à dire (clé de l'espace i18n `watchTogether`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtToastEffect {
    /// `"success"`, `"error"`, `"info"`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub params: Option<BTreeMap<&'static str, String>>,
    /// Anti-rafale : deux messages de même clé de rafale à moins de
    /// `WT_TOAST_BURST_MS` — le second se tait.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub burst_key: Option<String>,
}

impl WtToastEffect {
    pub(super) fn info(key: &'static str) -> Self {
        Self {
            kind: "info",
            key,
            params: None,
            burst_key: None,
        }
    }

    pub(super) fn named(kind: &'static str, key: &'static str, name: &str) -> Self {
        Self {
            kind,
            key,
            params: Some(BTreeMap::from([("name", name.to_owned())])),
            burst_key: None,
        }
    }

    /// Un paramètre de plus pour le texte.
    pub(super) fn with(mut self, param: &'static str, value: &str) -> Self {
        self.params
            .get_or_insert_with(BTreeMap::new)
            .insert(param, value.to_owned());
        self
    }
}

/// Un titre vient d'être lancé pour la salle : à suivre, selon la plateforme.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtFollow {
    pub item_id: String,
    /// Le premier du groupe : tout le monde le suit.
    pub first_launch: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WtStateEffects {
    pub toasts: Vec<WtToastEffect>,
    pub follow: Option<WtFollow>,
}

fn name_of(state: Option<&WtRoomState>, user_id: Option<&str>) -> String {
    match (state, user_id.filter(|id| !id.is_empty())) {
        (Some(state), Some(user_id)) => state
            .member(user_id)
            .map(|member| member.username.clone())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Le nouvel état CONTINUE-t-il la séance que l'appareil voyait ? Sinon, il
/// sert de référence, sans aucun avis de changement : jamais entre deux
/// salles, jamais à MON entrée dans une salle, jamais d'après une séance où
/// je n'étais pas.
pub fn continues_session(
    prev: Option<&WtRoomState>,
    next: &WtRoomState,
    cause: &str,
    origin_user_id: Option<&str>,
    self_id: &str,
) -> bool {
    let Some(prev) = prev.filter(|prev| prev.group_id == next.group_id) else {
        return false;
    };
    if cause == "join" && origin_user_id == Some(self_id) {
        return false;
    }
    prev.member(self_id).is_some()
}

/// Ce qu'un nouvel état (déjà jugé frais) change à l'écran de `self_id`.
pub fn state_effects(
    prev: Option<&WtRoomState>,
    next: &WtRoomState,
    cause: &str,
    origin_user_id: Option<&str>,
    self_id: &str,
) -> WtStateEffects {
    let mut toasts: Vec<WtToastEffect> = Vec::new();
    let mut origin_name = name_of(Some(next), origin_user_id);
    if origin_name.is_empty() {
        origin_name = name_of(prev, origin_user_id);
    }

    if let Some(prev) = prev.filter(|_| continues_session(prev, next, cause, origin_user_id, self_id)) {
        for member in &next.members {
            if prev.member(&member.user_id).is_none() && member.user_id != self_id {
                toasts.push(WtToastEffect::named("info", "memberJoined", &member.username));
            }
        }
        for member in &prev.members {
            if next.member(&member.user_id).is_none() && member.user_id != self_id {
                let key = if cause == "kick" { "memberKicked" } else { "memberLeft" };
                toasts.push(WtToastEffect::named("info", key, &member.username));
            }
        }
        if next.host_user_id != prev.host_user_id {
            toasts.push(if next.host_user_id == self_id {
                WtToastEffect::info("youAreHost")
            } else {
                WtToastEffect::named(
                    "info",
                    "hostTransferred",
                    &name_of(Some(next), Some(&next.host_user_id)),
                )
            });
        }
        // Un membre que ses droits Jellyfin empêchent de lire : les autres l'apprennent.
        for member in &next.members {
            let failed_before = prev.member(&member.user_id).is_some_and(|before| before.playback_error);
            if member.playback_error && !failed_before && member.user_id != self_id {
                toasts.push(WtToastEffect::named("error", "memberCantPlay", &member.username));
            }
        }
        // Qui rejoint la lecture, n'y arrive pas, ou la quitte.
        toasts.extend(super::room_notices::playback_presence_toasts(
            prev, next, cause, self_id,
        ));
    }

    if origin_user_id != Some(self_id) {
        match cause {
            "pause" => toasts.push(WtToastEffect::named("info", "pausedBy", &origin_name)),
            "play" => toasts.push(WtToastEffect::named("info", "resumedBy", &origin_name)),
            "seek" => toasts.push(WtToastEffect {
                burst_key: Some(format!("seek:{}", origin_user_id.unwrap_or(""))),
                ..WtToastEffect::named("info", "seekedBy", &origin_name)
            }),
            // Saut exécuté par le serveur (décompte arrivé à terme) : personne à nommer.
            "skip" => toasts.push(WtToastEffect::info("skippedByGroup")),
            "setItem" => toasts.push(WtToastEffect::named("info", "itemStartedBy", &origin_name)),
            _ => {}
        }
    }

    // Le titre lancé pour le groupe (émetteur compris). Qui le suit, c'est la plateforme qui le sait.
    let follow = next
        .item_id
        .as_deref()
        .filter(|id| cause == "setItem" && !id.is_empty())
        .map(|item_id| WtFollow {
            item_id: item_id.to_owned(),
            first_launch: prev.is_none_or(|prev| prev.item_id.is_none()),
        });
    WtStateEffects { toasts, follow }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct EffectsInput {
        prev: Option<WtRoomState>,
        next: WtRoomState,
        cause: String,
        origin_user_id: Option<String>,
        self_id: String,
    }

    #[test]
    fn effects_match_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<EffectsInput, Value>("watch_together/room_effects.cases.json");
        assert!(cases.len() >= 30, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = case.input;
            let prev = input.prev.as_ref();
            let origin = input.origin_user_id.as_deref();
            let got = json!({
                "stale": is_stale_room_state(prev, &input.next),
                "continues": continues_session(prev, &input.next, &input.cause, origin, &input.self_id),
                "effects": state_effects(prev, &input.next, &input.cause, origin, &input.self_id),
            });
            assert!(
                super::super::parity_eq(&got, &case.expected),
                "{} : {got} ≠ {}",
                case.name,
                case.expected
            );
        }
    }

    #[derive(Deserialize)]
    struct ReduceInput {
        state: WtState,
        actions: Vec<WtAction>,
    }

    #[test]
    fn the_reducer_matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<ReduceInput, Value>("watch_together/room_reducer.cases.json");
        assert!(cases.len() >= 8, "le jeu de cas communs est trop mince");
        for case in cases {
            let state = case.input.actions.into_iter().fold(case.input.state, reduce);
            let got = serde_json::to_value(state).unwrap();
            assert!(
                super::super::parity_eq(&got, &case.expected),
                "{} : {got} ≠ {}",
                case.name,
                case.expected
            );
        }
    }
}
