//! La TRANSITION DOUCE vers le titre suivant, décidée par le cœur quand l'hôte la lui laisse
//! (`setNext` › `crossfadeMs`) — `htmlAudioEngine.ts` › `planFade`, règle `pages/crossfade.rs` :
//! le réglage de l'appareil, plié aux deux titres (jamais dans un album écouté dans l'ordre,
//! jamais plus d'un tiers du plus court).

use serde_json::Value;

use crate::octave::pages::crossfade::{FadeTrack, planned_crossfade_ms, sanitize_crossfade_ms};
use crate::octave::queue::current_item;
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

/// Ce que la règle du fondu lit d'un titre : son album (`albumKeyOf`), sa place, sa durée la mieux connue.
fn fade_track(track: &TrackRef, duration_ms: Option<f64>) -> FadeTrack {
    let album = track.field("album").map(|album| {
        let text = |name: &str| album.get(name).and_then(Value::as_str);
        let first_artist = track
            .field("artists")
            .and_then(|artists| artists.get(0))
            .and_then(|artist| artist.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("");
        text("jellyfinId").or(text("mbid")).map_or_else(
            || format!("{}|{first_artist}", text("title").unwrap_or("")),
            str::to_owned,
        )
    });
    let number = |name: &str| track.field(name).and_then(Value::as_f64);
    FadeTrack {
        album,
        disc: number("discNumber"),
        number: number("trackNumber"),
        duration_ms: duration_ms.or(number("durationMs")),
    }
}

/// La transition douce vers ce suivant ; `None` : enchaînement ordinaire (réglage coupé, album écouté
/// dans l'ordre, titres trop courts, rien en cours).
pub(super) fn planned_fade(octave: &OctaveState, next: &TrackRef, source: &Value) -> Option<f64> {
    let setting = octave.player.crossfade_ms;
    if setting <= 0.0 {
        return None;
    }
    let current = current_item(&octave.queue)?;
    let current_ms = octave.player.position.duration_ms.as_ref().and_then(Value::as_f64);
    let next_ms = source.get("durationMs").and_then(Value::as_f64);
    let planned = planned_crossfade_ms(
        setting,
        &fade_track(&current.track, current_ms),
        &fade_track(next, next_ms),
    );
    (planned > 0.0).then_some(planned)
}

/// L'hôte donne le réglage de l'appareil : gardé assaini (0, ou 2 à 12 s).
pub fn set_crossfade(octave: &mut OctaveState, ms: f64) -> bool {
    let clean = sanitize_crossfade_ms(ms);
    let changed = octave.player.crossfade_ms != clean;
    octave.player.crossfade_ms = clean;
    changed
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::fade_track;
    use crate::octave::track::{Track, TrackRef};

    fn track(value: serde_json::Value) -> TrackRef {
        TrackRef::new(Track(value.as_object().cloned().unwrap_or_default()))
    }

    #[test]
    fn the_album_of_a_track_is_its_library_album_then_its_title_and_first_artist() {
        let library = track(
            json!({ "album": { "jellyfinId": "a1", "title": "Nuit" }, "discNumber": 2, "trackNumber": 3, "durationMs": 200_000 }),
        );
        let read = fade_track(&library, None);
        assert_eq!(
            (read.album.as_deref(), read.disc, read.number, read.duration_ms),
            (Some("a1"), Some(2.0), Some(3.0), Some(200_000.0))
        );
        let elsewhere =
            track(json!({ "album": { "jellyfinId": null, "title": "Nuit" }, "artists": [{ "name": "Air" }] }));
        assert_eq!(
            fade_track(&elsewhere, Some(90_000.0)).album.as_deref(),
            Some("Nuit|Air")
        );
        // La durée de la SOURCE passe avant celle du titre.
        assert_eq!(fade_track(&library, Some(180_000.0)).duration_ms, Some(180_000.0));
        assert_eq!(fade_track(&track(json!({ "album": null })), None).album, None);
    }
}
