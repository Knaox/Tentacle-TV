//! L'ÉCHELLE DE REPRISES — portage à l'identique de `fetchWithRetry.ts`
//! (api-client) : un serveur qui redémarre (5 à 15 s d'ordinaire) ne doit pas
//! se voir.
//!
//! - 502, 503, 504 et les pannes réseau réveillent la sonde de connectivité et se rejouent, après 300, 700,
//!   1 500 puis 4 000 ms pour une lecture ; UNE fois, après 400 ms, pour une écriture (jamais de doublon) ;
//! - un 401 ne se rejoue JAMAIS (il masquerait une vraie fin de session) ;
//! - une app qui se sait hors ligne arrête l'échelle ;
//! - chaque tentative a son délai, relu à chaque fois.
//!
//! Une seule variante (`RetryPlan::first_leg`) : le PREMIER essai d'un
//! Jellyfin joint en direct alors qu'un relais existe (session avec serveur
//! Tentacle) — une panne de transport rend la main aussitôt, sans dérouler
//! l'échelle ni crier à la panne : c'est le relais qui prend la suite.

use crate::context::CoreContext;
use crate::host::{HttpRequest, HttpResponse, TransportError};
use crate::net::policy::{RefusedResponse, Upstream};
use crate::net::{admitted, replays};

const READ_RETRY_DELAYS_MS: [u64; 4] = [300, 700, 1_500, 4_000];
const WRITE_RETRY_DELAYS_MS: [u64; 1] = [400];

/// Les réponses d'un serveur qui redémarre.
fn is_restarting(status: u16) -> bool {
    matches!(status, 502..=504)
}

/// Le premier essai en direct d'une lecture n'attend pas plus : au-delà, le
/// relais est plus sûr (une adresse privée injoignable hors de la maison ne
/// répond jamais, elle ne refuse pas).
const FIRST_LEG_READ_TIMEOUT_MS: u32 = 12_000;

/// Comment dérouler l'échelle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryPlan {
    /// Une panne de transport se rejoue (et se signale aux guets).
    pub transport_retries: bool,
    /// Plafond du délai d'une tentative de lecture ; `None` : celui de la politique.
    pub read_timeout_cap_ms: Option<u32>,
}

impl RetryPlan {
    /// L'échelle de `fetchWithRetry`, telle quelle.
    pub const FULL: Self = Self {
        transport_retries: true,
        read_timeout_cap_ms: None,
    };

    /// Le premier essai en direct, quand un relais attend derrière : une
    /// panne de transport rend la main aussitôt ; un serveur qui redémarre
    /// (502–504) se rejoue comme d'ordinaire — le relais n'y ferait pas mieux.
    pub const fn first_leg() -> Self {
        Self {
            transport_retries: false,
            read_timeout_cap_ms: Some(FIRST_LEG_READ_TIMEOUT_MS),
        }
    }
}

/// Envoie `request`, en la rejouant selon l'échelle. Rend la dernière réponse
/// (succès ou non), ou la dernière panne. `path` : le chemin demandé, pour
/// les guets — jamais l'adresse entière.
pub async fn send_with_retry(
    context: &CoreContext,
    request: HttpRequest,
    upstream: Upstream,
    path: &str,
) -> Result<HttpResponse, TransportError> {
    send_with_plan(context, request, upstream, path, RetryPlan::FULL).await
}

/// `send_with_retry`, selon un plan donné.
pub async fn send_with_plan(
    context: &CoreContext,
    request: HttpRequest,
    upstream: Upstream,
    path: &str,
    plan: RetryPlan,
) -> Result<HttpResponse, TransportError> {
    let is_read = request.method.is_read();
    let delays: &[u64] = if is_read {
        &READ_RETRY_DELAYS_MS
    } else {
        &WRITE_RETRY_DELAYS_MS
    };
    let mut attempt = 0;
    let mut waited = false;
    loop {
        // Le serveur a demandé d'attendre (429) : attendre un peu, ou ne rien envoyer (`throttle.rs`).
        if upstream == Upstream::Tentacle
            && let Some(refused) = admitted(context).await
        {
            return Ok(refused);
        }
        let mut try_request = request.clone();
        try_request.timeout_ms = match plan.read_timeout_cap_ms {
            Some(cap) if is_read => context.net.request_timeout_ms().min(cap),
            _ => context.net.request_timeout_ms(),
        };
        let can_retry = attempt < delays.len();
        let coalescer = context.net.coalescer();
        match coalescer
            .send(try_request, |request| context.host.http.send(request))
            .await
        {
            Ok(response) => {
                if !is_restarting(response.status) {
                    if upstream == Upstream::Tentacle && !waited && replays(context, &response).await {
                        waited = true;
                        continue;
                    }
                    return Ok(response);
                }
                context.net.report_suspect();
                // Un état que le serveur DIT (sa base migre) : inutile de dérouler l'échelle.
                let recognized = upstream == Upstream::Tentacle
                    && context.net.report_refused(&RefusedResponse {
                        upstream,
                        path,
                        response: &response,
                    });
                if recognized || !can_retry {
                    return Ok(response);
                }
            }
            Err(error) => {
                // Le premier essai en direct : le relais prend la suite, rien
                // ne dit encore que le réseau manque.
                if !plan.transport_retries {
                    return Err(error);
                }
                // Dès la première tentative en échec : la sonde de
                // connectivité tranche pendant que l'échelle continue.
                context.net.report_suspect();
                if !can_retry || context.net.is_offline() {
                    return Err(error);
                }
            }
        }
        context.timers.wait(delays[attempt]).await;
        attempt += 1;
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;
    use crate::host::HttpMethod;
    use crate::host::testing::TestHost;

    fn send(host: &TestHost, request: HttpRequest, upstream: Upstream) -> Result<u16, TransportError> {
        let context = host.context();
        host.block_on(send_with_retry(&context, request, upstream, "/ping"))
            .map(|response| response.status)
    }

    #[test]
    fn a_restarting_server_is_retried_on_the_reading_ladder() {
        let host = TestHost::new();
        for status in [503, 502, 504, 503] {
            host.http.json(HttpMethod::Get, "/ping", status, "{}");
        }
        host.http.json(HttpMethod::Get, "/ping", 200, "{}");
        assert_eq!(
            send(&host, HttpRequest::get("http://s.test/ping"), Upstream::Jellyfin),
            Ok(200)
        );
        assert_eq!(host.http.count(HttpMethod::Get, "/ping"), 5);
        assert_eq!(host.elapsed_ms(), 300 + 700 + 1_500 + 4_000);
    }

    #[test]
    fn the_ladder_ends_on_the_last_answer_and_a_write_is_retried_once() {
        let host = TestHost::new();
        host.http.json(HttpMethod::Get, "/ping", 503, "{}");
        assert_eq!(
            send(&host, HttpRequest::get("http://s.test/ping"), Upstream::Jellyfin),
            Ok(503)
        );
        assert_eq!(host.http.count(HttpMethod::Get, "/ping"), 5);

        let host = TestHost::new();
        host.http.json(HttpMethod::Post, "/ping", 503, "{}");
        assert_eq!(
            send(&host, HttpRequest::post("http://s.test/ping"), Upstream::Jellyfin),
            Ok(503)
        );
        assert_eq!(host.http.count(HttpMethod::Post, "/ping"), 2);
        assert_eq!(host.elapsed_ms(), 400);
    }

    #[test]
    fn an_unauthorized_or_missing_answer_is_never_retried() {
        let host = TestHost::new();
        host.http.json(HttpMethod::Get, "/ping", 401, "{}");
        assert_eq!(
            send(&host, HttpRequest::get("http://s.test/ping"), Upstream::Jellyfin),
            Ok(401)
        );
        assert_eq!(host.http.count(HttpMethod::Get, "/ping"), 1);
        assert_eq!(host.elapsed_ms(), 0);
    }

    #[test]
    fn a_network_failure_is_reported_at_once_and_retried_unless_offline() {
        let host = TestHost::new();
        let suspects = Rc::new(Cell::new(0));
        let counter = suspects.clone();
        host.context().net.on_suspect(move || counter.set(counter.get() + 1));
        let lost = send(&host, HttpRequest::get("http://absent.test/ping"), Upstream::Jellyfin);
        assert_eq!(lost, Err(TransportError::Unreachable));
        assert_eq!(suspects.get(), 5, "chaque tentative en échec se signale");

        // L'app se sait hors ligne : l'échec est immédiat.
        let host = TestHost::new();
        host.context().net.set_offline(true);
        assert_eq!(
            send(&host, HttpRequest::get("http://absent.test/ping"), Upstream::Jellyfin),
            Err(TransportError::Unreachable)
        );
        assert_eq!(host.http.requests().len(), 1);
        assert_eq!(host.elapsed_ms(), 0);
    }

    #[test]
    fn a_state_the_tentacle_server_declares_stops_the_ladder() {
        let host = TestHost::new();
        host.http
            .json(HttpMethod::Get, "/ping", 503, r#"{"state":"migrating"}"#);
        host.context()
            .net
            .on_refused(|refused| refused.response.body.starts_with(br#"{"state":"migrating""#));
        assert_eq!(
            send(&host, HttpRequest::get("http://s.test/ping"), Upstream::Tentacle),
            Ok(503)
        );
        assert_eq!(
            host.http.count(HttpMethod::Get, "/ping"),
            1,
            "l'écran d'attente prend le relais"
        );
        // Un Jellyfin joint en direct ne dépose jamais ce signal : l'échelle se déroule.
        assert_eq!(
            send(&host, HttpRequest::get("http://s.test/ping"), Upstream::Jellyfin),
            Ok(503)
        );
        assert_eq!(host.http.count(HttpMethod::Get, "/ping"), 6);
    }

    #[test]
    fn a_first_leg_gives_up_at_once_on_a_transport_failure_but_not_on_a_restart() {
        let host = TestHost::new();
        let suspects = Rc::new(Cell::new(0));
        let counter = suspects.clone();
        host.context().net.on_suspect(move || counter.set(counter.get() + 1));
        let context = host.context();
        let lost = host.block_on(send_with_plan(
            &context,
            HttpRequest::get("http://absent.test/ping"),
            Upstream::Jellyfin,
            "/ping",
            RetryPlan::first_leg(),
        ));
        assert_eq!(lost.map(|response| response.status), Err(TransportError::Unreachable));
        assert_eq!(
            (host.http.requests().len(), suspects.get(), host.elapsed_ms()),
            (1, 0, 0)
        );
        assert_eq!(
            host.http.last().unwrap().timeout_ms,
            12_000,
            "une lecture n'attend pas 30 s"
        );

        host.http.json(HttpMethod::Get, "/ping", 503, "{}");
        host.http.json(HttpMethod::Get, "/ping", 200, "{}");
        let restarted = host.block_on(send_with_plan(
            &context,
            HttpRequest::get("http://s.test/ping"),
            Upstream::Jellyfin,
            "/ping",
            RetryPlan::first_leg(),
        ));
        assert_eq!(restarted.map(|response| response.status), Ok(200));
        let posted = host.block_on(send_with_plan(
            &context,
            HttpRequest::post("http://absent.test/w"),
            Upstream::Jellyfin,
            "/w",
            RetryPlan::first_leg(),
        ));
        assert!(posted.is_err());
        assert_eq!(
            host.http.last().unwrap().timeout_ms,
            30_000,
            "une écriture garde son délai"
        );
    }

    #[test]
    fn each_attempt_reads_the_timeout_again() {
        let host = TestHost::new();
        host.http.json(HttpMethod::Get, "/ping", 200, "{}");
        host.context().net.set_request_timeout_ms(12_000);
        send(&host, HttpRequest::get("http://s.test/ping"), Upstream::Jellyfin).unwrap();
        assert_eq!(host.http.last().map(|request| request.timeout_ms), Some(12_000));
    }
}
