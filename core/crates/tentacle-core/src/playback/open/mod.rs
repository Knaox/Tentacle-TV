//! L'OUVERTURE d'une lecture : la négociation avec Jellyfin (`PlaybackInfo`),
//! l'adresse du flux, le verdict — dans les deux modes (direct, ou relais du
//! serveur : `context.jellyfin()` décide).
//!
//! - `negotiate.rs` : la requête et ce qu'on en tire ;
//! - `verdict.rs` : lecture directe, remux ou réencodage ;
//! - `built.rs` : un lecteur qui fabrique son adresse (Apple TV) ;
//! - `native.rs` : ce que le mobile demande de plus à l'adresse ;
//! - `types.rs` : l'entrée, la lecture ouverte, les échecs.

mod built;
#[cfg(test)]
mod built_tests;
mod native;
mod negotiate;
#[cfg(test)]
mod tests;
mod types;
mod verdict;

pub use built::{BuiltStream, BuiltStreamInput, open_built_stream};
pub use native::NativeStreamOptions;
pub use negotiate::open_playback;
pub use types::{PlaybackOpenFailure, PlaybackOpenInput, PlaybackOpenOutcome, PlaybackOpening, PlaybackTransport};
pub use verdict::{
    PlaybackMode, PlaybackVerdict, PlaybackVerdictInput, evaluate_playback, is_hdr_source, normalize_reasons,
};
