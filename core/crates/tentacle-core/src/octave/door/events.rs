//! Ce qu'Octave dit de lui-même, sans qu'on le lui demande (`octave.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::octave::player::{EngineCommand, PlayerSnapshot};
use crate::octave::track::TrackRef;

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum OctaveEvent {
    /// La file en cours a changé : relire `liveQueue` si on la montre.
    QueueChanged { revision: u64 },
    /// La lisibilité de ces titres a changé : seules leurs rangées se redessinent.
    PlayabilityLearned { keys: Vec<String> },
    /// L'instantané du lecteur a changé (titre, état, volume).
    PlayerChanged { snapshot: PlayerSnapshot },
    /// Un ordre au moteur audio de l'hôte : à appliquer dans l'ordre reçu.
    Engine { command: EngineCommand },
    /// Le serveur a changé l'état d'Enrichir de cette playlist (`music:enrich`, M-18) : la relire si on la montre.
    EnrichChanged {
        #[serde(rename = "playlistId")]
        playlist_id: String,
    },
    /// Le lot de la rubrique « Suggestions pour la suite » de la page de cette playlist a changé (S1205) : la
    /// page le relit (`pageSuggestions`).
    PageSuggestionsChanged {
        #[serde(rename = "playlistId")]
        playlist_id: String,
    },
    /// Un ordre de la file d'envoi (`orderSend`) est arrivé au serveur : relire ce que sa cible nomme (« prefs:<liste> »,
    /// « order:<playlist> », « shelf:<rubrique> »).
    OrderSent { target: String },
    /// Un geste a visé un titre indisponible : l'application le dit dans son avis.
    TrackUnavailable {
        #[ts(type = "Record<string, unknown> | null")]
        track: Option<TrackRef>,
    },
}
