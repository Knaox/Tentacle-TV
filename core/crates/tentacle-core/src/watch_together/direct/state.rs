//! Ce que le domaine garde d'une séance en direct : l'adaptateur SyncPlay,
//! l'horloge du serveur, la socket, la file des appels à porter.

use std::collections::VecDeque;
use std::rc::Rc;

use super::super::clock_sync::ClockSync;
use super::super::engine::EngineProps;
use super::super::model::WtRoomState;
use super::super::syncplay::{SyncPlayAdapter, SyncPlayCall};
use crate::context::CoreContext;
use crate::host::{Socket, TaskHandle};

#[derive(Default)]
pub struct WtDirect {
    /// Change à chaque départ et à chaque arrêt : un canal d'avant s'éteint.
    pub(super) generation: u64,
    pub(super) running: bool,
    pub(super) adapter: Option<SyncPlayAdapter>,
    pub(super) clock: ClockSync,
    pub(super) socket: Option<Rc<dyn Socket>>,
    /// L'horloge du serveur relevée de loin en loin, tant que le canal tourne.
    pub(super) sampling: Option<TaskHandle>,
    /// Les appels à porter à Jellyfin, dans l'ordre ; une seule tâche les vide.
    pub(super) calls: VecDeque<SyncPlayCall>,
    pub(super) sending: bool,
    /// La dernière salle dite aux clients : ce qu'un nouvel état change se juge contre elle.
    pub(super) said: Option<WtRoomState>,
    /// Le titre que le lecteur de l'appareil regarde (sa dernière présence dite) ; rien : aucun lecteur.
    pub(super) watched: Option<String>,
    /// Le titre où la salle a mené l'appareil : l'ouvrir n'est pas le relancer pour tous (`launch`).
    pub(super) led_to: Option<String>,
    /// Le titre choisi en créant le groupe (« Regarder ensemble » d'une fiche), pas encore lancé.
    pub(super) program: Option<String>,
    /// Le dernier retour dans le groupe demandé après un refus (heure de l'appareil, ms).
    pub(super) restored_at: f64,
    /// Combien de messages la socket du canal a reçus : ce qui dit qu'elle vit (`witness`).
    pub(super) heard: u64,
    /// L'entrée demandée, tant que Jellyfin ne l'a pas dite par la socket (`witness`).
    pub(super) entering: Option<SyncPlayCall>,
    /// La dernière socket ouverte parce que la précédente se taisait (heure de l'appareil, ms).
    pub(super) reopened_at: f64,
}

/// Ce que le siège lit du canal en direct à l'instant d'un pas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectLink {
    pub socket_open: bool,
    pub clock_offset_ms: Option<f64>,
    pub clock_rtt_ms: Option<f64>,
}

pub fn is_running(context: &CoreContext) -> bool {
    context.read_state(|direct: &WtDirect| direct.running)
}

pub(super) fn is_current(context: &CoreContext, generation: u64) -> bool {
    context.read_state(|direct: &WtDirect| direct.running && direct.generation == generation)
}

/// Le canal en direct, s'il tourne : son état et son horloge à `now` (heure de l'appareil, ms).
pub fn link(context: &CoreContext, now: f64) -> Option<DirectLink> {
    context.read_state(|direct: &WtDirect| {
        direct.running.then(|| DirectLink {
            socket_open: direct.socket.is_some(),
            clock_offset_ms: direct.clock.offset_ms(now),
            clock_rtt_ms: direct.clock.rtt_ms(now),
        })
    })
}

/// La salle telle que l'adaptateur la connaît ; rien hors d'un groupe.
pub fn room(context: &CoreContext) -> Option<WtRoomState> {
    context.read_state(|direct: &WtDirect| direct.adapter.as_ref().and_then(SyncPlayAdapter::room))
}

/// Le titre au programme du groupe, tant que rien n'y est lancé.
pub fn program(context: &CoreContext) -> Option<String> {
    context.read_state(|direct: &WtDirect| direct.program.clone().filter(|_| direct.running))
}

/// Met un titre au programme du groupe que l'appareil vient de créer.
pub fn set_program(context: &CoreContext, item_id: String) {
    context.with_state(|direct: &mut WtDirect| direct.program = Some(item_id));
}

/// Le nom du groupe de l'appareil ; rien hors d'un groupe.
pub fn group_name(context: &CoreContext) -> Option<String> {
    context.read_state(|direct: &WtDirect| {
        direct
            .adapter
            .as_ref()
            .and_then(|adapter| adapter.group_name().map(str::to_owned))
    })
}

/// Les propriétés d'un rendu du moteur : en direct, la séance est celle du
/// cœur — la salle de l'adaptateur et le compte de la session —, pas celle
/// que le client aurait réduite lui-même.
pub fn effective_props(context: &CoreContext, props: EngineProps) -> EngineProps {
    if !is_running(context) {
        return props;
    }
    let room = room(context);
    EngineProps {
        is_in_group: room.is_some(),
        room,
        self_id: context.session.user_id(),
        ..props
    }
}
