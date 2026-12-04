//! UNE sonde : le serveur Tentacle (`/api/health`) puis Jellyfin
//! (`/System/Info/Public`), ou Jellyfin seul en direct — portage de
//! `runProbe` (`apps/web/src/offline/connectivityStore.ts`).

use serde_json::Value;

use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::jellyfin::JellyfinRequest;
use crate::library::health::migration::{MigrationView, is_migration_maintenance, maintenance_view, migration_of};
use crate::net::RetryPlan;
use crate::offline::rules::connectivity::OfflineReason;
use crate::session::SessionMode;

/// Au-delà, la sonde vaut un échec (« la connexion ne mène pas au serveur »).
pub const PROBE_TIMEOUT_MS: u64 = 5_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProbeResult {
    pub ok: bool,
    pub reason: Option<OfflineReason>,
    /// Latence de la première étape (ms) ; `None` : rien de mesurable.
    pub latency_ms: Option<f64>,
    /// Ce que le serveur dit de sa base, s'il est en migration.
    pub migration: Option<MigrationView>,
}

fn failed(reason: OfflineReason, latency_ms: Option<f64>) -> ProbeResult {
    ProbeResult {
        ok: false,
        reason: Some(reason),
        latency_ms,
        migration: None,
    }
}

/// La cause d'un échec : l'appareil sans réseau, le délai dépassé, sinon le côté serveur.
fn failure(device_offline: bool, timed_out: bool, server_side: OfflineReason) -> OfflineReason {
    if device_offline {
        OfflineReason::Network
    } else if timed_out {
        OfflineReason::Timeout
    } else {
        server_side
    }
}

/// La cause quand l'étape JELLYFIN échoue. Avec un serveur Tentacle, il vient de RÉPONDRE : même un
/// délai dépassé est celui de Jellyfin (« Jellyfin injoignable derrière un Tentacle qui répond »,
/// `connectivityCase`) — `runProbe` de CEF le disait « délai », donc « serveur Tentacle hors ligne ».
/// En direct, Jellyfin EST le serveur.
fn jellyfin_failure(direct: bool, device_offline: bool, timed_out: bool) -> OfflineReason {
    if direct {
        failure(device_offline, timed_out, OfflineReason::Backend)
    } else {
        failure(device_offline, false, OfflineReason::Jellyfin)
    }
}

/// `latency_only` : la première étape seulement (la latence qualifie le lien).
pub async fn run(context: &CoreContext, latency_only: bool, device_offline: bool) -> ProbeResult {
    let started = context.host.clock.monotonic_ms();
    let elapsed = || (context.host.clock.monotonic_ms().saturating_sub(started)) as f64;
    let direct = context.session.mode() == Some(SessionMode::Direct);
    if !direct {
        let Ok(tentacle) = context.tentacle() else {
            return ProbeResult {
                ok: true,
                ..ProbeResult::default()
            };
        };
        let request = tentacle.request(HttpMethod::Get, "/api/health", &[]);
        match context
            .timers
            .timeout(PROBE_TIMEOUT_MS, context.host.http.send(request))
            .await
        {
            Err(_) => return failed(failure(device_offline, true, OfflineReason::Backend), None),
            Ok(Err(_)) => return failed(failure(device_offline, false, OfflineReason::Backend), None),
            Ok(Ok(response)) if !response.is_success() => {
                // Un 503 du mode maintenance : le serveur RÉPOND, l'écran d'attente le dit.
                let body: Value = response.json().unwrap_or(Value::Null);
                if is_migration_maintenance(response.status, &body) {
                    let migration = maintenance_view(&body);
                    return ProbeResult {
                        ok: true,
                        reason: None,
                        latency_ms: Some(elapsed()),
                        migration,
                    };
                }
                return failed(OfflineReason::Backend, None);
            }
            Ok(Ok(response)) => {
                let latency = Some(elapsed());
                let body: Value = response.json().unwrap_or(Value::Null);
                // La base en migration : pas une panne, et le proxy de Jellyfin, fermé, n'est pas sondé.
                if let Some(migration) = migration_of(&body) {
                    return ProbeResult {
                        ok: true,
                        reason: None,
                        latency_ms: latency,
                        migration: Some(migration),
                    };
                }
                if latency_only {
                    return ProbeResult {
                        ok: true,
                        reason: None,
                        latency_ms: latency,
                        migration: None,
                    };
                }
            }
        }
    }
    // Avec serveur : Jellyfin PAR LE RELAIS, en une requête simple, sans l'échelle de reprises — comme
    // la référence (`fetch` de `/api/jellyfin/System/Info/Public`). L'échelle (6,5 s sur un 502)
    // dépassait le délai de la sonde : un Jellyfin arrêté se disait « serveur Tentacle hors ligne » (H-9).
    if !direct && let Ok(tentacle) = context.tentacle() {
        let latency = Some(elapsed());
        let request = tentacle.request(HttpMethod::Get, "/api/jellyfin/System/Info/Public", &[]);
        return match context
            .timers
            .timeout(PROBE_TIMEOUT_MS, context.host.http.send(request))
            .await
        {
            // Le serveur vient de répondre : même un délai dépassé est celui de Jellyfin (UNE règle).
            Err(_) => failed(jellyfin_failure(false, device_offline, true), latency),
            Ok(Err(_)) => failed(jellyfin_failure(false, device_offline, false), latency),
            // 503 : Jellyfin non configuré (assistant) — pas une panne.
            Ok(Ok(response)) if response.is_success() || response.status == 503 => ProbeResult {
                ok: true,
                reason: None,
                latency_ms: latency,
                migration: None,
            },
            Ok(Ok(_)) => failed(OfflineReason::Jellyfin, latency),
        };
    }
    let Ok(jellyfin) = context.jellyfin() else {
        return ProbeResult {
            ok: true,
            ..ProbeResult::default()
        };
    };
    let latency = (!direct).then(elapsed);
    // TOUJOURS le réseau : hors ligne, `send` sert le « Jellyfin local » (4I) — la sonde ne verrait jamais
    // Jellyfin revenir, et en direct l'app ne repassait plus en ligne, « Réessayer » compris (K-2). Une
    // tentative, sans l'échelle de reprises : le délai de la sonde borne l'attente.
    let once = RetryPlan {
        transport_retries: false,
        read_timeout_cap_ms: None,
    };
    let request = jellyfin.send_on(jellyfin.access(), JellyfinRequest::get("/System/Info/Public"), once);
    match context.timers.timeout(PROBE_TIMEOUT_MS, request).await {
        Err(_) => failed(jellyfin_failure(direct, device_offline, true), latency),
        Ok(Ok(_)) => ProbeResult {
            ok: true,
            reason: None,
            latency_ms: latency.or_else(|| Some(elapsed())),
            migration: None,
        },
        // 503 : Jellyfin non configuré (assistant) — pas une panne.
        Ok(Err(error)) if error.status() == Some(503) => ProbeResult {
            ok: true,
            reason: None,
            latency_ms: latency,
            migration: None,
        },
        Ok(Err(error)) if error.status().is_some() => failed(OfflineReason::Jellyfin, latency),
        Ok(Err(_)) => failed(jellyfin_failure(direct, device_offline, false), latency),
    }
}

#[cfg(test)]
mod tests {
    use super::{OfflineReason, jellyfin_failure};

    #[test]
    fn behind_a_server_that_answered_a_jellyfin_timeout_is_jellyfin() {
        // Banc O (29/11) : Jellyfin arrêté, `/api/health` répond, la 2e étape dépasse 5 s.
        assert_eq!(jellyfin_failure(false, false, true), OfflineReason::Jellyfin);
        assert_eq!(jellyfin_failure(false, false, false), OfflineReason::Jellyfin);
        // L'appareil sans réseau l'emporte toujours.
        assert_eq!(jellyfin_failure(false, true, true), OfflineReason::Network);
    }

    #[test]
    fn in_direct_jellyfin_is_the_server() {
        assert_eq!(jellyfin_failure(true, false, true), OfflineReason::Timeout);
        assert_eq!(jellyfin_failure(true, false, false), OfflineReason::Backend);
        assert_eq!(jellyfin_failure(true, true, false), OfflineReason::Network);
    }
}
