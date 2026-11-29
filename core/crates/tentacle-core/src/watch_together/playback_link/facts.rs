//! Les FAITS de la séance pour un lecteur : ce titre est-il celui de la salle,
//! les sauts sont-ils retenus, un décompte commun court-il ?

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::constants::TICKS_PER_SECOND;
use super::super::drive::seat;
use super::super::model::WtRoomState;
use super::super::position::position_ticks_at;
use super::super::ready_gate::{player_aligned, skip_held};
use super::super::session_rules::{is_group_session_active, join_start_seconds};
use super::super::{direct, server};
use crate::context::CoreContext;
use crate::playback::overlay::{PlaybackOverlayFacts, PlaybackOverlayGroupSkip};
use crate::playback::segments::SegmentType;

/// Le décompte de saut de la SALLE, tel que ce lecteur l'affiche : armé par le
/// serveur en position de média, lu sur la position extrapolée de la salle —
/// le même chiffre chez tous, figé pendant une pause.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtGroupSkip {
    pub segment_type: SegmentType,
    pub countdown_seconds: f64,
}

/// Ce que la coquille de lecture lit de la séance, pour UN titre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtPlaybackFacts {
    /// Une séance est active pour ce lecteur (une salle existe, un titre joue).
    pub group_session: bool,
    /// Ce titre est celui de la salle : la synchronisation tourne.
    pub on_group_item: bool,
    /// Le décompte commun, s'il y en a un.
    #[ts(optional = nullable)]
    pub group_skip: Option<WtGroupSkip>,
    /// Aucun saut de passage : la salle n'est pas « tous prêts », ce lecteur
    /// n'est pas là où elle est, ou elle n'est pas encore sur ce titre.
    pub group_skip_held: bool,
    /// Le lecteur propose ses sauts à la salle (le serveur arme UN décompte).
    pub proposes_skip: bool,
    /// Où OUVRIR un lecteur qui rejoint le titre de la salle (secondes film) : la position de sa
    /// pause, ou celle où elle en est si elle joue — jamais la reprise personnelle du membre
    /// (`wtJoinStartSeconds`). Absent hors du titre de la salle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub join_start_seconds: Option<f64>,
    /// La salle est en pause ou attend (chargement, barrière, arrivée) : le lecteur qui la rejoint
    /// s'ouvre EN PAUSE — il repartira avec elle.
    #[serde(default)]
    pub join_paused: bool,
}

/// La règle, sur l'état seul. `position_seconds` : la position du lecteur
/// (secondes FILM) ; absente, l'alignement n'est pas jugé.
pub fn compute(
    room: Option<&WtRoomState>,
    item_id: Option<&str>,
    position_seconds: Option<f64>,
    server_now: f64,
) -> WtPlaybackFacts {
    let group_session = is_group_session_active(room.is_some(), room, item_id);
    let Some(room) = room.filter(|_| group_session) else {
        return WtPlaybackFacts::default();
    };
    let on_group_item = room.item_id.as_deref() == item_id;
    let group_skip = room
        .pending_skip
        .as_ref()
        .filter(|_| on_group_item)
        .and_then(|pending| {
            let remaining = pending.skip_at_position_ticks - position_ticks_at(&room.into(), server_now);
            Some(WtGroupSkip {
                segment_type: SegmentType::parse(&pending.segment_type)?,
                countdown_seconds: (remaining / TICKS_PER_SECOND).ceil().max(1.0),
            })
        });
    let misaligned = position_seconds.is_some_and(|player| !player_aligned(&room.into(), server_now, player));
    let held = on_group_item && (skip_held(Some(room), item_id) || misaligned);
    WtPlaybackFacts {
        group_session,
        on_group_item,
        group_skip,
        group_skip_held: !on_group_item || held,
        proposes_skip: true,
        join_start_seconds: on_group_item.then(|| join_start_seconds(&room.into(), server_now, None)),
        join_paused: on_group_item && (room.paused || !room.waiting_for_user_ids.is_empty()),
    }
}

/// La salle que le cœur tient pour cet appareil, et l'heure du serveur vue d'ici.
pub(super) fn room_and_server_now(context: &CoreContext) -> (Option<WtRoomState>, f64) {
    let now = context.now_ms() as f64;
    if let Some(link) = direct::state::link(context, now) {
        return (direct::state::room(context), now + link.clock_offset_ms.unwrap_or(0.0));
    }
    if server::runtime::is_running(context) {
        // L'horloge est celle du siège (ses `pong`) ; sans siège monté, celle de l'appareil.
        let offset = seat::clock_offset_ms(context, now).unwrap_or(0.0);
        return (server::runtime::room(context), now + offset);
    }
    (None, now)
}

/// Les faits de la séance pour ce titre, à cet instant.
pub fn playback_facts(context: &CoreContext, item_id: &str, position_seconds: Option<f64>) -> WtPlaybackFacts {
    let (room, server_now) = room_and_server_now(context);
    compute(room.as_ref(), Some(item_id), position_seconds, server_now)
}

/// Pose les faits de la séance dans ceux de la coquille — seulement si le
/// lecteur n'a rien dit de la séance (un client qui tient encore sa propre
/// socket remplit ces champs lui-même). Vrai : le cœur les a posés, les effets
/// de ce pas sont à lui (`apply_overlay_effects`).
pub fn fill_overlay_facts(context: &CoreContext, facts: &mut PlaybackOverlayFacts) -> bool {
    if facts.group_session.is_some() {
        return false;
    }
    let Some(item_id) = facts.item_id.clone() else {
        return false;
    };
    let read = playback_facts(context, &item_id, facts.position_seconds);
    if !read.group_session {
        return false;
    }
    facts.group_session = Some(true);
    facts.group_skip = read.group_skip.map(|skip| PlaybackOverlayGroupSkip {
        segment_type: skip.segment_type,
        countdown_seconds: skip.countdown_seconds,
    });
    facts.group_skip_held = Some(read.group_skip_held);
    facts.proposes_skip = read.proposes_skip;
    true
}
