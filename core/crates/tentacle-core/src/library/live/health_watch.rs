//! LA SANTÉ DE JELLYFIN, suivie pendant la veille : ce qui arrive à la socket du compte (`runtime`) avance la machine
//! (`health::machine`), la sonde dit quand il revient, et les clients l'apprennent — dite par le serveur Tentacle, elle prend
//! le même chemin.

use super::runtime::{LiveState, is_current};
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::HttpRequest;
use crate::jellyfin::auth_header;
use crate::library::LibraryEvent;
use crate::library::health::machine::{HealthAction, HealthInput, HealthMachine};
use crate::library::health::outage::{JellyfinHealthState, receive_jellyfin_health};
use crate::library::health::probe::{ProbeVerdict, classify_auth_probe, classify_probe};

const PROBE_TIMEOUT_MS: u32 = 3_000;

/// Applique ce qui arrive à la machine de santé ; dit aux clients l'état s'il
/// a changé ; rend ce qu'il faut faire ensuite.
fn step_health(context: &CoreContext, input: HealthInput) -> HealthAction {
    let now = context.now_ms();
    let (changed, action) = context.with_state(|live: &mut LiveState| {
        let machine = live.machine.get_or_insert_with(|| HealthMachine::new(now));
        let before = machine.state;
        let action = machine.apply(input, now);
        if machine.state == before {
            return (None, action);
        }
        let (state, since) = (machine.state, machine.since);
        if let Some(health) = receive_jellyfin_health(&live.health, state, since as f64, now as f64) {
            live.health = health;
        }
        (Some(live.health), action)
    });
    if let Some(health) = changed {
        context
            .events
            .emit(&Event::Library(LibraryEvent::JellyfinHealth { health }));
    }
    action
}

/// Ce qui arrive à la santé hors d'une sonde : lance (ou relance) la sonde s'il le faut.
pub(super) fn tell_health(context: &CoreContext, generation: u64, input: HealthInput) {
    let first_delay = match step_health(context, input) {
        HealthAction::Schedule { delay_ms } => delay_ms.max(0) as u64,
        HealthAction::ProbeNow => 0,
        HealthAction::None | HealthAction::Stop => return,
    };
    let task = context.clone();
    let probing = context
        .tasks
        .spawn(async move { probe_until_settled(task, generation, first_delay).await });
    if let Some(previous) = context.with_state(|live: &mut LiveState| live.probe.replace(probing)) {
        previous.cancel();
    }
}

/// La boucle de la sonde : attendre, sonder, écouter la machine — jusqu'à ce
/// qu'elle dise d'arrêter.
async fn probe_until_settled(context: CoreContext, generation: u64, first_delay: u64) {
    let mut delay = first_delay;
    loop {
        if delay > 0 {
            context.timers.wait(delay).await;
        }
        if !is_current(&context, generation) {
            return;
        }
        let verdict = probe(&context).await;
        match step_health(&context, HealthInput::Probe { verdict }) {
            HealthAction::Schedule { delay_ms } => delay = delay_ms.max(0) as u64,
            HealthAction::None | HealthAction::ProbeNow | HealthAction::Stop => return,
        }
    }
}

/// Jellyfin est-il là ? `/System/Info/Public` doit rendre son `Id` ; puis,
/// deuxième preuve, l'appel authentifié doit répondre (même par un refus).
/// Sans reprise ni guet de session : une sonde ne compte pas comme un usage.
async fn probe(context: &CoreContext) -> ProbeVerdict {
    let Ok(jellyfin) = context.jellyfin() else {
        return ProbeVerdict::Fail;
    };
    let none: [(&str, &str); 0] = [];
    let ask = |path: &str| HttpRequest::get(jellyfin.url(path, &none)).timeout(PROBE_TIMEOUT_MS);
    let Ok(public) = context.host.http.send(ask("/System/Info/Public")).await else {
        return ProbeVerdict::Fail;
    };
    let verdict = classify_probe(i32::from(public.status), &String::from_utf8_lossy(&public.body));
    let access = jellyfin.access();
    let (ProbeVerdict::Ok, Some(token)) = (verdict, access.token.as_deref()) else {
        return verdict;
    };
    let authenticated = ask("/System/Info").header("Authorization", auth_header(&access.identity, Some(token)));
    match context.host.http.send(authenticated).await {
        Ok(response) => classify_auth_probe(i32::from(response.status)),
        Err(_) => ProbeVerdict::Fail,
    }
}

/// La santé de Jellyfin DITE par le serveur Tentacle (`server:jellyfin`) : le
/// même état, le même évènement qu'en direct.
pub fn receive_server_health(context: &CoreContext, state: JellyfinHealthState, since: f64) {
    let now = context.now_ms() as f64;
    let changed = context.with_state(|live: &mut LiveState| {
        let next = receive_jellyfin_health(&live.health, state, since, now)?;
        live.health = next;
        Some(next)
    });
    if let Some(health) = changed {
        context
            .events
            .emit(&Event::Library(LibraryEvent::JellyfinHealth { health }));
        // Arrêté ou revenu : la connectivité se vérifie tout de suite (H-9, `erreurs`).
        if crate::library::health::outage::health_wants_connectivity_probe(health.state) {
            crate::connectivity::monitor::probe_now(context, true);
        }
    }
}
