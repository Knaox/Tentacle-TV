//! Le SONDEUR de l'application — portage de `connectivityStore.ts` (web) :
//! hystérésis (la règle du hors ligne, `offline::rules::connectivity`), sondes
//! périodiques à deux cadences, confirmation rapprochée, anti-rafale, réveil
//! sur les requêtes en échec (`net.on_suspect`), mode hors ligne MANUEL
//! (bureau) gardé dans `tentacle_offline_manual`, et la base du serveur en
//! migration relevée toutes les 2 s tant qu'elle dure.

use super::cadence::{OnlinePace, ensure_timers};
use super::probe::{self, ProbeResult};
use super::quiet::ProbeQuiet;
use super::{ConnectivityEvent, START_DELAY_MS};
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::TaskHandle;
use crate::library::health::connectivity::next_connectivity_episode;
use crate::library::health::migration::{DB_MIGRATION_POLL_MS, MigrationView};
use crate::library::live::channel_use;
use crate::offline::rules::connectivity::{
    INITIAL_HYSTERESIS, LATENCY_HYSTERESIS, OfflineHysteresisConfig, OfflineHysteresisState, OfflineNetworkType,
    OfflineReason, SLOW_LINK_MS, apply_link_lost, apply_probe_result,
};

/// La clé du mode manuel — la MÊME que l'ancien web (même origine : rien à migrer).
pub const MANUAL_OFFLINE_KEY: &str = "tentacle_offline_manual";
const CONFIRM_PROBE_DELAY_MS: u64 = 3_000;
const MIN_PROBE_SPACING_MS: u64 = 2_000;
const HYSTERESIS: OfflineHysteresisConfig = OfflineHysteresisConfig {
    flip_threshold: 2.0,
    dwell_ms: 10_000.0,
};

#[derive(Default)]
pub struct Monitor {
    pub(super) started: bool,
    pub(super) hysteresis: Option<OfflineHysteresisState>,
    pub(super) latency: Option<OfflineHysteresisState>,
    pub(super) manual: bool,
    pub(super) reason: Option<OfflineReason>,
    /// La dernière cause dite : le serveur vient de répondre, son retour attend sa confirmation, et elle se dit jusque-là.
    pub(super) said: Option<OfflineReason>,
    /// Combien de fois l'app est passée hors ligne d'elle-même, et si elle y est : une bascule se dit une fois.
    pub(super) episode: i64,
    offline_auto: bool,
    pub(super) migration: Option<MigrationView>,
    /// La plateforme dit l'appareil sans réseau (le navigateur, le système).
    pub(super) device_offline: bool,
    /// Son réseau, quand il le dit (un téléphone).
    pub(super) network: Option<OfflineNetworkType>,
    pub(super) online: OnlinePace,
    /// Ce qui joue sur l'appareil : la sonde périodique se tait.
    pub(super) quiet: ProbeQuiet,
    /// Le son d'Octave avance (`cadence::set_music`).
    pub(super) music: bool,
    /// Le serveur que ces mesures décrivent : un autre, et elles repartent de zéro.
    target: Option<String>,
    probing: bool,
    last_probe_at: u64,
    /// La sonde périodique en place, et sa cadence.
    pub(super) interval: Option<(u64, TaskHandle)>,
    confirm: Option<TaskHandle>,
    migration_poll: Option<TaskHandle>,
    /// L'essai demandé par l'utilisateur (« Réessayer », `retry`) : en cours, ou son verdict.
    pub(super) retry: Option<super::retry::RetryPhase>,
    /// L'effacement programmé du verdict.
    pub(super) retry_clear: Option<TaskHandle>,
}

impl Monitor {
    pub(super) fn hysteresis(&self) -> OfflineHysteresisState {
        self.hysteresis.unwrap_or(INITIAL_HYSTERESIS)
    }

    pub(super) fn latency(&self) -> OfflineHysteresisState {
        self.latency.unwrap_or(INITIAL_HYSTERESIS)
    }
}

pub(super) fn say(context: &CoreContext) {
    follow_net(context);
    context.with_state(|monitor: &mut Monitor| {
        let auto = !monitor.manual && monitor.hysteresis().reachable == Some(false);
        let before = std::mem::replace(&mut monitor.offline_auto, auto);
        monitor.episode = next_connectivity_episode(monitor.episode, before, auto);
    });
    let view = super::current(context);
    context.events.emit(&Event::Connectivity(ConnectivityEvent::Changed {
        view: Box::new(view),
    }));
    // Les transferts d'un téléphone suivent : partir, attendre, reprendre.
    crate::offline::runtime::device::apply(context);
    super::data_saver::follow(context);
}

/// Démarre le sondeur (une fois) : le mode manuel relu, les cadences posées, une sonde au départ.
pub async fn start(context: &CoreContext, online: OnlinePace) {
    let first = context.with_state(|monitor: &mut Monitor| {
        monitor.online = online;
        !std::mem::replace(&mut monitor.started, true)
    });
    if !first {
        return;
    }
    let manual = matches!(context.services.store.get(MANUAL_OFFLINE_KEY).await, Ok(Some(value)) if value == "1");
    context.with_state(|monitor: &mut Monitor| monitor.manual = manual);
    super::data_saver::load(context).await;
    follow_net(context);
    if manual {
        super::suspend_transfers(context, true);
    }
    let task = context.clone();
    context.net.on_suspect(move || probe_now(&task, false));
    ensure_timers(context);
    let task = context.clone();
    let _ = context.timers.after(START_DELAY_MS, move || probe_now(&task, true));
}

/// Ce que le réseau du cœur sait du sondeur : hors ligne (les reprises s'arrêtent net), et le
/// SILENCE du mode manuel — plus rien ne part, sonde comprise (I-11, `net::silence`).
fn follow_net(context: &CoreContext) {
    let (offline, manual) = context.read_state(|monitor: &Monitor| {
        (
            monitor.manual || monitor.hysteresis().reachable == Some(false),
            monitor.manual,
        )
    });
    context.net.set_offline(offline);
    context.net.set_silenced(manual);
}

pub(super) fn spawn_probe(context: &CoreContext, latency_only: bool) {
    let task = context.clone();
    context.tasks.spawn(async move { run(&task, latency_only).await });
}

/// Une sonde COMPLÈTE tout de suite ; `force` passe l'anti-rafale.
pub fn probe_now(context: &CoreContext, force: bool) {
    let now = context.host.clock.monotonic_ms();
    let recent =
        context.read_state(|monitor: &Monitor| now.saturating_sub(monitor.last_probe_at) < MIN_PROBE_SPACING_MS);
    if force || !recent {
        spawn_probe(context, false);
    }
}

/// Un AUTRE serveur que celui des mesures : joignabilité, latence et cause repartent de zéro. Sans session, elles
/// restent : on revient le plus souvent chez le même.
fn follow_target(context: &CoreContext) {
    let Some(target) = context.session.current().map(|session| session.view().server_url) else {
        return;
    };
    context.with_state(|monitor: &mut Monitor| {
        let known = monitor.target.replace(target);
        if known.is_some() && known != monitor.target {
            monitor.hysteresis = None;
            monitor.latency = None;
            monitor.reason = None;
            monitor.said = None;
        }
    });
}

/// Mène une sonde et applique son résultat ; rien si une autre est en cours.
pub async fn run(context: &CoreContext, latency_only: bool) {
    run_with(context, latency_only, &HYSTERESIS).await;
}

/// La même, à l'hystérésis donnée (celle d'un essai demandé : `retry`). Rend ce que la sonde a dit
/// (`true` : le serveur a répondu) ; `None` : aucune sonde menée (une autre est en vol, ou le silence).
pub(super) async fn run_with(
    context: &CoreContext,
    latency_only: bool,
    hysteresis: &OfflineHysteresisConfig,
) -> Option<bool> {
    let (busy, device_offline) = context.with_state(|monitor: &mut Monitor| {
        let busy = std::mem::replace(&mut monitor.probing, true);
        if !busy {
            monitor.last_probe_at = context.host.clock.monotonic_ms();
        }
        (busy, monitor.device_offline)
    });
    // Le mode manuel se tait : une sonde n'y part pas (et ne compterait qu'un échec du silence).
    if busy || context.net.is_silenced() {
        if !busy {
            context.with_state(|monitor: &mut Monitor| monitor.probing = false);
        }
        return None;
    }
    follow_target(context);
    let result = probe::run(context, latency_only, device_offline).await;
    let now = context.now_ms() as f64;
    let (changed, want_confirm) = context.with_state(|monitor: &mut Monitor| {
        monitor.probing = false;
        apply(monitor, &result, now, hysteresis)
    });
    if changed {
        ensure_timers(context);
        say(context);
        if context.read_state(|monitor: &Monitor| monitor.hysteresis().reachable == Some(true)) {
            channel_use::server_is_back(context);
        }
    }
    if want_confirm {
        schedule_confirm(context);
    }
    follow_migration(context);
    Some(result.ok)
}

/// Le résultat d'une sonde : `(changé, confirmation voulue)`.
fn apply(monitor: &mut Monitor, result: &ProbeResult, now: f64, hysteresis: &OfflineHysteresisConfig) -> (bool, bool) {
    // Sans réseau sur l'appareil, la bascule est immédiate (le RETOUR garde sa confirmation).
    let outcome = if result.reason == Some(OfflineReason::Network) {
        apply_link_lost(&monitor.hysteresis(), now)
    } else {
        apply_probe_result(&monitor.hysteresis(), result.ok, now, hysteresis)
    };
    monitor.hysteresis = Some(outcome.next);
    let previous_reason = monitor.reason;
    monitor.reason = if result.ok { None } else { result.reason };
    monitor.said = monitor.reason.or(monitor.said);
    let mut quality_flipped = false;
    if let Some(latency) = result.latency_ms {
        let quality = apply_probe_result(&monitor.latency(), latency < SLOW_LINK_MS, now, &LATENCY_HYSTERESIS);
        monitor.latency = Some(quality.next);
        quality_flipped = quality.flipped;
    }
    let migration_changed = monitor.migration != result.migration;
    monitor.migration.clone_from(&result.migration);
    // Revenu en ligne (de lui-même ou par un essai) : un « toujours hors ligne » ne vaut plus.
    if outcome.flipped
        && outcome.next.reachable == Some(true)
        && monitor.retry.take().is_some()
        && let Some(pending) = monitor.retry_clear.take()
    {
        pending.cancel();
    }
    let changed = outcome.flipped || quality_flipped || monitor.reason != previous_reason || migration_changed;
    (changed, outcome.want_confirm)
}

fn schedule_confirm(context: &CoreContext) {
    if context.read_state(|monitor: &Monitor| monitor.confirm.is_some()) {
        return;
    }
    let task = context.clone();
    let handle = context.timers.after(CONFIRM_PROBE_DELAY_MS, move || {
        task.with_state(|monitor: &mut Monitor| monitor.confirm = None);
        spawn_probe(&task, false);
    });
    context.with_state(|monitor: &mut Monitor| monitor.confirm = Some(handle));
}

/// Une base en migration se relit toutes les 2 s, jusqu'à ce qu'elle soit prête.
fn follow_migration(context: &CoreContext) {
    let migrating = context.read_state(|monitor: &Monitor| monitor.migration.is_some());
    let polling = context.read_state(|monitor: &Monitor| monitor.migration_poll.is_some());
    if migrating && !polling {
        let task = context.clone();
        let handle = context
            .timers
            .every(DB_MIGRATION_POLL_MS, move || spawn_probe(&task, true));
        context.with_state(|monitor: &mut Monitor| monitor.migration_poll = Some(handle));
    } else if !migrating && polling {
        if let Some(handle) = context.with_state(|monitor: &mut Monitor| monitor.migration_poll.take()) {
            handle.cancel();
        }
        // La base est prête : les écrans relisent tout (le compte et son jeton ne bougent pas).
        channel_use::server_is_back(context);
        context
            .events
            .emit(&Event::Connectivity(ConnectivityEvent::MigrationEnded));
    }
}

/// Le mode hors ligne manuel (bureau) ; en sortir relance une sonde tout de suite.
pub async fn set_manual(context: &CoreContext, on: bool) {
    if context.with_state(|monitor: &mut Monitor| std::mem::replace(&mut monitor.manual, on)) == on {
        return;
    }
    // Le silence suit le geste AVANT tout : en sortir laisse partir la sonde qui suit.
    follow_net(context);
    // Le verdict d'un essai (« toujours hors ligne ») ne vaut plus : l'utilisateur a choisi.
    if let Some(pending) = context.with_state(|monitor: &mut Monitor| {
        monitor.retry = None;
        monitor.retry_clear.take()
    }) {
        pending.cancel();
    }
    let _ = if on {
        context.services.store.set(MANUAL_OFFLINE_KEY, "1").await
    } else {
        context.services.store.remove(MANUAL_OFFLINE_KEY).await
    };
    ensure_timers(context);
    say(context);
    if !on {
        probe_now(context, true);
    }
}

/// La plateforme dit que l'appareil a (ou n'a plus) de réseau : une sonde tout de suite.
pub fn device_online(context: &CoreContext, online: bool) {
    context.with_state(|monitor: &mut Monitor| monitor.device_offline = !online);
    probe_now(context, true);
}
