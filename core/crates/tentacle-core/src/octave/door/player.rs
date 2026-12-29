//! Le lecteur d'Octave, par la porte : les gestes de la barre et de la file
//! (`octave.player`), ce que le moteur de l'hôte rapporte (`octave.playerEngine`),
//! et l'état du lecteur (`octave.playerState`). Les ordres au moteur partent en
//! évènements (`octave.engine`), dans l'ordre.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::kept::playable_from;
use super::queue::{QueueView, queue_view};
use crate::context::CoreContext;
use crate::octave::continuation::page_run::play_suggestion;
use crate::octave::listening;
use crate::octave::player::actions::{play_list, play_shuffled, prefetch, queue_gesture, set_kept};
use crate::octave::player::engine::on_engine;
use crate::octave::player::fade::set_crossfade;
use crate::octave::player::shell::act;
use crate::octave::player::start::{schedule_next, stop};
use crate::octave::player::transport::{
    clear, next, pause, previous_track, resume, retry, seek, set_volume, toggle_mute, toggle_play,
};
use crate::octave::player::{Effect, EngineEvent, PlayerSnapshot, PositionState};
use crate::octave::queue::QueueGesture;
use crate::octave::shuffle_memory;
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

/// Un geste du lecteur.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "do", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePlayerAction")]
pub enum PlayerAction {
    /// Lit une liste à partir d'un titre ; la file d'attente passe avant sa suite.
    PlayList {
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
        index: i64,
        #[serde(default)]
        context_id: Option<String>,
    },
    /// Un titre touché dans la rubrique « Suggestions pour la suite » de la page d'une playlist (S1205) : la
    /// lecture y passe, la suite continue. `tracks` : la playlist, dans l'ordre affiché.
    PlaySuggestion {
        playlist_id: String,
        key: String,
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
    },
    /// « Aléatoire » d'une tête de liste : un titre au hasard ouvre la file.
    PlayShuffled {
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
        context_id: String,
    },
    Toggle,
    Pause,
    Resume,
    Next,
    Previous,
    Seek {
        position_ms: f64,
    },
    SetVolume {
        volume: f64,
    },
    ToggleMute,
    /// Arrête la lecture ; la file reste.
    Stop,
    /// « Arrêter » : la lecture s'arrête et la file se vide.
    Clear,
    /// « Réessayer » le titre en cours.
    Retry,
    /// Un geste sur la file (aléatoire, répétition, « Lire ensuite », retrait, saut…).
    Queue {
        gesture: Box<QueueGesture>,
    },
    /// Anticipation : « press », « next », « hover », « view ».
    Prefetch {
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
        intent: String,
    },
    /// Les copies gardées sur l'appareil, par clé de titre (leur `PlaybackSource`).
    Kept {
        #[ts(type = "Record<string, Record<string, unknown>>")]
        sources: HashMap<String, Value>,
    },
    /// Le réglage « Transition douce » de l'appareil, pour un hôte qui laisse le cœur décider du fondu
    /// (`setNext` › `crossfadeMs`) ; le suivant déjà remis au moteur l'est à nouveau, avec sa durée.
    SetCrossfade {
        ms: f64,
    },
    /// La page se cache pour de bon (`pagehide`) : l'écoute est dite arrêtée, sans rien arrêter — l'onglet peut
    /// revenir du cache du navigateur.
    ReportStopped,
}

/// L'état du lecteur après un geste.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePlayerTold")]
pub struct PlayerTold {
    pub snapshot: PlayerSnapshot,
    pub position: PositionState,
    /// La révision de la file : si elle a bougé, `liveQueue` la donne entière.
    pub queue_revision: u64,
    pub view: QueueView,
    /// Une session reprise en pause : où « Lecture » posera le titre.
    #[ts(type = "number | null")]
    pub restored_at_ms: Option<Value>,
    /// Combien d'entrées le geste a ajoutées à la file.
    pub added: usize,
}

fn told(octave: &OctaveState, added: usize) -> PlayerTold {
    PlayerTold {
        snapshot: octave.player.snapshot.clone(),
        position: octave.player.position.clone(),
        queue_revision: octave.revision,
        view: queue_view(&octave.queue, &octave.book),
        restored_at_ms: octave.restored_at_ms.clone(),
        added,
    }
}

/// Le contexte que ce geste LANCE (`Some(None)` : un lancement sans contexte), s'il en lance un.
fn launched_context(action: &PlayerAction) -> Option<Option<&str>> {
    match action {
        PlayerAction::PlayList { context_id, .. } => Some(context_id.as_deref()),
        PlayerAction::Queue { gesture } => shuffle_memory::launched_by(gesture),
        _ => None,
    }
}

/// Ce geste peut-il changer l'aléatoire ou le contexte de la file (la base de l'aléatoire suit) ?
fn may_change_shuffle(action: &PlayerAction) -> bool {
    match action {
        PlayerAction::PlayList { .. } | PlayerAction::PlayShuffled { .. } => true,
        PlayerAction::Queue { gesture } => shuffle_memory::moves_shuffle(gesture),
        _ => false,
    }
}

/// Sans réseau, une liste ne se lance qu'avec ses titres gardés ; `None` : aucun, rien ne part.
fn playable(context: &CoreContext, action: PlayerAction) -> Option<PlayerAction> {
    let offline = crate::connectivity::offline_now(context);
    let left = |tracks: Vec<TrackRef>, index| {
        let (tracks, index) = playable_from(context, tracks, index);
        (!offline || !tracks.is_empty()).then_some((tracks, index))
    };
    Some(match action {
        PlayerAction::PlayList {
            tracks,
            index,
            context_id,
        } => {
            let (tracks, index) = left(tracks, index)?;
            PlayerAction::PlayList {
                tracks,
                index,
                context_id,
            }
        }
        PlayerAction::PlayShuffled { tracks, context_id } => {
            let (tracks, _) = left(tracks, 0)?;
            PlayerAction::PlayShuffled { tracks, context_id }
        }
        other => other,
    })
}

pub fn player(context: &CoreContext, action: PlayerAction) -> PlayerTold {
    let Some(action) = playable(context, action) else {
        return player_state(context);
    };
    // D-49 : l'aléatoire retenu de la playlist qu'on lance, posé AVANT que la file ne se crée.
    let launch_shuffle =
        launched_context(&action).and_then(|launched| shuffle_memory::before_launch(context, launched));
    let follow = may_change_shuffle(&action);
    let (told, queue_context, shuffle) = act(context, |octave, fx, now_ms, draw| {
        // La file se recrée au lancement : elle prend l'aléatoire posé ici.
        if let Some(on) = launch_shuffle {
            octave.queue.shuffle = on;
        }
        let mut added = 0;
        match action {
            PlayerAction::PlayList {
                tracks,
                index,
                context_id,
            } => play_list(octave, fx, &tracks, index, context_id, draw, now_ms),
            PlayerAction::PlayShuffled { tracks, context_id } => {
                play_shuffled(octave, fx, &tracks, context_id, draw, now_ms)
            }
            PlayerAction::PlaySuggestion {
                playlist_id,
                key,
                tracks,
            } => play_suggestion(octave, fx, (&playlist_id, &key), &tracks, draw, now_ms),
            PlayerAction::Toggle => toggle_play(octave, fx, now_ms),
            PlayerAction::Pause => pause(octave, fx),
            PlayerAction::Resume => resume(octave, fx, now_ms),
            PlayerAction::Next => next(octave, fx, now_ms),
            PlayerAction::Previous => previous_track(octave, fx, now_ms),
            PlayerAction::Seek { position_ms } => seek(octave, fx, position_ms),
            PlayerAction::SetVolume { volume } => set_volume(octave, fx, volume),
            PlayerAction::ToggleMute => toggle_mute(octave, fx),
            PlayerAction::Stop => stop(octave, fx),
            PlayerAction::Clear => clear(octave, fx),
            PlayerAction::Retry => retry(octave, fx, now_ms),
            PlayerAction::Queue { gesture } => added = queue_gesture(octave, fx, &gesture, draw, now_ms),
            PlayerAction::Prefetch { tracks, intent } => prefetch(octave, fx, &tracks, &intent),
            PlayerAction::Kept { sources } => set_kept(octave, fx, sources),
            PlayerAction::ReportStopped => report_stopped(octave, fx),
            PlayerAction::SetCrossfade { ms } => {
                // Le suivant déjà remis au moteur l'est à nouveau, avec sa nouvelle durée de fondu.
                if set_crossfade(octave, ms) {
                    schedule_next(octave, fx, now_ms);
                }
            }
        }
        (
            told(octave, added),
            octave.queue.context_id.clone(),
            octave.queue.shuffle,
        )
    });
    if follow {
        shuffle_memory::after_gesture(context, queue_context.as_deref(), shuffle);
    }
    told
}

/// Le rapport « arrêté » de l'écoute en cours, seul.
fn report_stopped(octave: &mut OctaveState, fx: &mut Vec<Effect>) {
    octave.player.stops_listening(fx);
}

/// Ce que le moteur de l'hôte rapporte : son état, un enchaînement, une source à rafraîchir.
pub fn player_engine(context: &CoreContext, event: &EngineEvent) -> PlayerTold {
    player_news(context, event);
    player_state(context)
}

/// Le même rapport, sans rien en retour : un moteur audio le dit quatre fois par seconde, et la vue d'une file de
/// mille titres ne se rend pas pour rien.
pub fn player_news(context: &CoreContext, event: &EngineEvent) {
    if let EngineEvent::Attach { scope, .. } = event {
        listening::attach(context, *scope);
    }
    listening::notes_app_behind(context);
    act(context, |octave, fx, now_ms, _| on_engine(octave, fx, event, now_ms));
}

pub fn player_state(context: &CoreContext) -> PlayerTold {
    context.read_state(|octave: &OctaveState| told(octave, 0))
}
