//! Ce que le lecteur DIT à l'extension de musique de la session, sans jamais
//! l'attendre : l'anticipation (`prefetchExternal`) et l'écoute menée au bout
//! d'un titre hors bibliothèque (`externalPlayed`) — `buildOctavePlayer.ts`.

use super::Effect;
use crate::context::CoreContext;
use crate::octave::extension::{music_extension, requests};
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

/// L'anticipation et l'écoute menée au bout, dites à l'extension de musique
/// de la session — pour SES titres seulement, jamais un titre de la
/// bibliothèque ni un titre gardé sur l'appareil (il se lit depuis le disque).
pub(super) async fn tell_extension(context: CoreContext, effect: Effect) {
    let Some(provider) = music_extension(&context).await else {
        return;
    };
    let external_id = |track: &TrackRef| {
        let external = track.field("external")?;
        let id = external["id"].as_str()?;
        provider.owns(external["pluginId"].as_str()).then(|| id.to_owned())
    };
    match effect {
        Effect::Prefetch { tracks, intent } => {
            let ids: Vec<String> = context.read_state(|octave: &OctaveState| {
                let wanted = |track: &&TrackRef| {
                    track.text("availability") != Some("library") && !octave.book.is_kept(track.key())
                };
                tracks.iter().filter(wanted).filter_map(external_id).collect()
            });
            requests::prefetch(&context, &provider, &ids, &intent).await;
        }
        Effect::ExternalPlayed(track) => {
            if let Some(id) = external_id(&track) {
                requests::report_played(&context, &provider, &id, true).await;
            }
        }
        _ => {}
    }
}
