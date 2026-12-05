//! Domaine `octave` : la musique.

pub use tentacle_core::octave::door::{ModeLaunchAsk, ModeLaunchTold, PlayerAction};
pub use tentacle_core::octave::net::MusicCall;
pub use tentacle_core::octave::player::model::{EngineEvent, EngineState};
pub use tentacle_core::octave::queue::QueueGesture;
// Enrichir (M-18) : l'état rendu par le serveur et la place stable de ses suggestions — règles du moteur.
pub use tentacle_core::octave::continuation::enrich::{EnrichState, EnrichSuggestion, Placed, SUGGESTION_FIELD, place};
pub use tentacle_core::octave::{OctaveAnswer, OctaveEvent, OctaveIntent};
// La « Transition douce » d'Octave : la durée gardée et ses bornes sont celles du moteur (H-10).
pub use tentacle_core::octave::pages::crossfade::{
    CROSSFADE_DEFAULT_MS, CROSSFADE_MAX_S, CROSSFADE_MIN_S, CROSSFADE_STORAGE_KEY, stored_crossfade_ms,
};
