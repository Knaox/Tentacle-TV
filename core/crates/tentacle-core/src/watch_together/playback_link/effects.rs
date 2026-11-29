//! Ce que la coquille de lecture DIT à la salle (proposer un saut, refuser un
//! passage, refuser la suite), et ce que la salle lui dit en retour (le refus
//! d'un autre membre).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::WatchTogetherEvent;
use super::super::constants::TICKS_PER_MS;
use super::super::messages::{WtClientMessage, WtServerMessage};
use super::super::{direct, server};
use super::facts::{compute, room_and_server_now};
use crate::context::CoreContext;
use crate::door::Event;
use crate::playback::overlay::PlaybackOverlayEffect;
use crate::playback::segments::SegmentType;

/// Un effet de la coquille de lecture qui regarde la salle — la même forme que
/// les effets `skipPropose`, `segmentDismissNotify` et `nextDismissNotify` de
/// `PlaybackOverlayEffect` : le lecteur le passe tel quel.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum WtOverlayEffect {
    /// Ce lecteur entre dans un passage à sauter : le serveur arme UN décompte (ou l'ignore).
    SkipPropose {
        segment_type: SegmentType,
        is_episode: bool,
        segment_start_ms: f64,
        to_ms: f64,
    },
    /// La croix d'un passage : refusé pour toute la salle.
    SegmentDismissNotify { segment_type: SegmentType },
    /// La croix de la suite : refusée pour toute la salle.
    NextDismissNotify,
}

impl WtOverlayEffect {
    /// L'effet de la coquille, s'il regarde la salle (un saut ou la suite sont au lecteur).
    pub fn from_overlay(effect: &PlaybackOverlayEffect) -> Option<Self> {
        match *effect {
            PlaybackOverlayEffect::SkipPropose {
                segment_type,
                is_episode,
                segment_start_ms,
                to_ms,
            } => Some(Self::SkipPropose {
                segment_type,
                is_episode,
                segment_start_ms,
                to_ms,
            }),
            PlaybackOverlayEffect::SegmentDismissNotify { segment_type } => {
                Some(Self::SegmentDismissNotify { segment_type })
            }
            PlaybackOverlayEffect::NextDismissNotify => Some(Self::NextDismissNotify),
            _ => None,
        }
    }
}

/// Le refus d'un AUTRE membre (ou d'un autre appareil du compte) : il vaut ici aussi.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum WtRemoteDismissal {
    /// Un passage gardé : son décompte se tait (geste `remoteSegmentDismiss` de la coquille).
    Segment { segment_type: SegmentType },
    /// La suite refusée (geste `remoteNextDismiss`).
    Next,
}

/// Le refus que porte ce message du serveur, s'il en porte un. Sans type : un
/// client d'avant, qui ne savait sauter que l'intro.
pub fn remote_dismissal_of(message: &WtServerMessage) -> Option<WtRemoteDismissal> {
    match message {
        WtServerMessage::SkipIntroDismiss { segment_type, .. } => {
            let segment_type = match segment_type.as_deref() {
                Some(name) => SegmentType::parse(name)?,
                None => SegmentType::Intro,
            };
            Some(WtRemoteDismissal::Segment { segment_type })
        }
        WtServerMessage::AutonextDismiss { .. } => Some(WtRemoteDismissal::Next),
        _ => None,
    }
}

/// Écrit à la salle par le canal que le cœur tient (SyncPlay en direct, canal
/// du serveur) ; sinon le client porte le message sur sa propre socket.
pub fn send_to_group(context: &CoreContext, message: &WtClientMessage) -> bool {
    if direct::state::is_running(context) {
        direct::outbox::send(context, message);
        return true;
    }
    let Ok(wire) = serde_json::to_value(message) else {
        return false;
    };
    if server::runtime::is_running(context) {
        return server::runtime::send(context, &wire);
    }
    let event = WatchTogetherEvent::ChannelSend { message: wire };
    context.events.emit(&Event::WatchTogether(event));
    true
}

fn ticks(ms: f64) -> f64 {
    (ms * TICKS_PER_MS).round().max(0.0)
}

/// Porte un effet de la coquille à la salle. Faux : rien n'est parti (pas de
/// séance sur ce titre, canal fermé).
pub fn apply_effect(context: &CoreContext, item_id: &str, effect: WtOverlayEffect) -> bool {
    let (room, server_now) = room_and_server_now(context);
    let facts = compute(room.as_ref(), Some(item_id), None, server_now);
    if !facts.group_session {
        return false;
    }
    let message = match effect {
        // Une proposition ne vaut que pour le titre de la salle.
        WtOverlayEffect::SkipPropose { .. } if !facts.on_group_item => return false,
        WtOverlayEffect::SkipPropose {
            segment_type,
            is_episode,
            segment_start_ms,
            to_ms,
        } => WtClientMessage::SkipPropose {
            segment_type: segment_type.as_str().to_owned(),
            is_episode,
            segment_start_ticks: ticks(segment_start_ms),
            to_ticks: ticks(to_ms),
        },
        WtOverlayEffect::SegmentDismissNotify { segment_type } => WtClientMessage::SkipIntroDismiss {
            segment_type: Some(segment_type.as_str().to_owned()),
        },
        WtOverlayEffect::NextDismissNotify => WtClientMessage::AutonextDismiss,
    };
    send_to_group(context, &message)
}

/// Porte à la salle ceux des effets d'un pas de la coquille qui la regardent.
pub fn apply_overlay_effects(context: &CoreContext, item_id: &str, effects: &[PlaybackOverlayEffect]) {
    for effect in effects.iter().filter_map(WtOverlayEffect::from_overlay) {
        apply_effect(context, item_id, effect);
    }
}
