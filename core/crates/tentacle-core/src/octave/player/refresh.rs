//! Une source FRAÎCHE pour un titre que le moteur audio tient déjà — le courant ou le suivant : demandée, puis basculée à chaud.

use serde_json::json;

use super::EngineCommand;
use super::shell::{act, engine};
use super::sources::get_source;
use crate::context::CoreContext;
use crate::octave::queue::current_item;
use crate::octave::state::OctaveState;
use crate::octave::track::TrackRef;

pub(super) async fn refresh_source(context: CoreContext, engine_key: String, uid: String, track: TrackRef) {
    let Some(source) = get_source(&context, &track, "play").await else {
        return;
    };
    // La source garde la clé que le MOTEUR connaît pour ce titre.
    let mut swapped = source.clone();
    swapped["trackKey"] = json!(engine_key);
    engine(
        &context,
        EngineCommand::SwapSource {
            track_key: engine_key,
            source: swapped,
        },
    );
    let from_device = source.get("kept").is_some_and(|kept| !kept.is_null());
    act(&context, |octave: &mut OctaveState, _, _, _| {
        if octave.player.next_uid.as_deref() == Some(uid.as_str()) {
            octave.player.next_from_device = from_device;
        }
        let is_current = current_item(&octave.queue).is_some_and(|item| item.uid == uid);
        if is_current && octave.player.snapshot.from_device != from_device {
            octave.player.snapshot.from_device = from_device;
            octave.player.touch();
        }
    });
}
