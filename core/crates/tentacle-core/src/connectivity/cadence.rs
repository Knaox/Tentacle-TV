//! LA CADENCE du sondeur : une sonde toutes les tant de millisecondes, selon qu'on est en ligne ou non, et ce qui la fait
//! taire (`quiet`) ou la relance.

use super::monitor::{Monitor, probe_now, spawn_probe};
use super::quiet::{ProbeQuiet, periodic_probe_due};
use crate::context::CoreContext;
use crate::library::live::channel_use;
use crate::session::route::app_is_behind;

const OFFLINE_PROBE_INTERVAL_MS: u64 = 15_000;

/// La sonde en ligne, telle que la plateforme la veut (`connectivity/start`).
#[derive(Clone, Copy, Debug, Default)]
pub struct OnlinePace {
    /// La cadence (web 5 min, bureau et mobile 90 s).
    pub interval_ms: u64,
    /// Jusqu'à Jellyfin, ou la latence du serveur seulement.
    pub full: bool,
}

/// La cadence voulue : 15 s hors ligne, celle de la plateforme en ligne (sonde légère) — et AUCUNE
/// sonde en mode manuel : rien ne part tant que l'utilisateur n'en sort pas (`set_manual`). Avant `start`, aucune non
/// plus : la cadence en ligne n'est pas dite, elle vaut zéro, et le serveur recevait une sonde par milliseconde dès
/// qu'un autre domaine en demandait une.
pub(super) fn ensure_timers(context: &CoreContext) {
    if !context.read_state(|monitor: &Monitor| monitor.started) {
        return;
    }
    if context.read_state(|monitor: &Monitor| monitor.manual) {
        if let Some((_, previous)) = context.with_state(|monitor: &mut Monitor| monitor.interval.take()) {
            previous.cancel();
        }
        return;
    }
    let (online, light, wanted, current) = context.read_state(|monitor: &Monitor| {
        let online = monitor.hysteresis().reachable == Some(true) && !monitor.manual;
        let wanted = if online {
            monitor.online.interval_ms
        } else {
            OFFLINE_PROBE_INTERVAL_MS
        };
        (
            online,
            online && !monitor.online.full,
            wanted,
            monitor.interval.as_ref().map(|(period, _)| *period),
        )
    });
    if current == Some(wanted) {
        return;
    }
    let task = context.clone();
    let handle = context.timers.every(wanted, move || {
        let (quiet, music) = task.read_state(|monitor: &Monitor| (monitor.quiet, monitor.music));
        if periodic_probe_due(quiet, music, app_is_behind(&task), online) {
            spawn_probe(&task, light);
        }
    });
    if let Some((_, previous)) = context.with_state(|monitor: &mut Monitor| monitor.interval.replace((wanted, handle)))
    {
        previous.cancel();
    }
}

/// Ce qui joue a changé. La lecture qui s'arrête sonde aussitôt : la périodique a pu se taire longtemps.
pub fn set_quiet(context: &CoreContext, playing: ProbeQuiet) {
    let previous = context.with_state(|monitor: &mut Monitor| std::mem::replace(&mut monitor.quiet, playing));
    if previous.kept_video && !playing.kept_video {
        probe_now(context, false);
    }
}

/// La musique avance, ou non : dit par Octave quand le moteur tient sa lecture (`octave/listening`).
pub(crate) fn set_music(context: &CoreContext, music: bool) {
    let before = context.with_state(|monitor: &mut Monitor| std::mem::replace(&mut monitor.music, music));
    if music && !before {
        channel_use::music_started(context);
    }
}

pub(crate) fn music_plays(context: &CoreContext) -> bool {
    context.read_state(|monitor: &Monitor| monitor.music)
}

/// L'app revient devant : ce que la sonde n'a pas vu derrière se regarde maintenant.
pub(crate) fn app_returned(context: &CoreContext) {
    if context.read_state(|monitor: &Monitor| monitor.started) {
        probe_now(context, false);
    }
}
