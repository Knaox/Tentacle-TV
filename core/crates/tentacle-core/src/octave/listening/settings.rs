//! LES RÉGLAGES DE L'APPAREIL que le lecteur prend de lui-même quand la musique est de toute l'app : la transition douce,
//! la répétition et l'aléatoire retenus. Au bureau, c'est l'écran qui les lui donne (`player/attach.rs` de sa crate).

use super::MusicScope;
use crate::context::CoreContext;
use crate::octave::continuation::run::restore_play_modes;
use crate::octave::pages::crossfade::{CROSSFADE_STORAGE_KEY, stored_crossfade_ms};
use crate::octave::player::fade::set_crossfade;
use crate::octave::player::shell::act;
use crate::octave::player::start::schedule_next;
use crate::octave::state::OctaveState;

/// À l'attache : ce que l'appareil a retenu.
pub(super) async fn restore(context: &CoreContext) {
    let stored = context.services.store.get(CROSSFADE_STORAGE_KEY).await.ok().flatten();
    apply_crossfade(context, stored_crossfade_ms(stored.as_deref()));
    restore_play_modes(context).await;
}

/// Le réglage vient de changer : le fondu suivant le prend, même pendant l'écoute.
pub(crate) fn crossfade_changed(context: &CoreContext, ms: f64) {
    if context.read_state(|octave: &OctaveState| octave.listening.scope == MusicScope::App) {
        apply_crossfade(context, ms);
    }
}

fn apply_crossfade(context: &CoreContext, ms: f64) {
    act(context, |octave, fx, now_ms, _| {
        if set_crossfade(octave, ms) && octave.player.snapshot.current.is_some() {
            schedule_next(octave, fx, now_ms);
        }
    });
}
