//! LA ROUTE VERS JELLYFIN — par où le cœur lui parle, pour la session en cours.
//!
//! Jellyfin est la source de vérité. Avec un serveur Tentacle, tout ce qui
//! peut partir chez Jellyfin part chez Jellyfin DEPUIS L'APPAREIL dès qu'il
//! est joignable d'ici (même réseau, ou par Internet) ; sinon, par le relais
//! du serveur (`<serveur>/api/jellyfin`), comme aujourd'hui. Les domaines n'en
//! savent rien : `context.jellyfin()?` rend le bon client.
//!
//! | Session | Route |
//! |---|---|
//! | directe (pas de serveur) | Jellyfin, toujours |
//! | serveur, mobile ou bureau, jeton Jellyfin du compte | Jellyfin si une adresse PUBLIÉE par le serveur répond (sonde), sinon le relais |
//! | serveur, web | le relais, toujours (il vit chez le serveur, cookie) |
//! | serveur, TV jumelée, session de profil, « voir en tant que » | le relais, toujours (jeton du serveur, aucun jeton Jellyfin) |
//! | compte que le serveur restreint au-delà de Jellyfin | le relais (`rules::restriction`) |
//!
//! La route se revoit : à chaque changement de session, à la configuration
//! du serveur (`/api/config` → `addresses`), quand l'app dit que le réseau a
//! changé (`session/networkChanged`), et après un échec du direct — repli
//! IMMÉDIAT sur le relais (la requête en cours y est rejouée), puis nouvelle
//! sonde après 30 s, 1, 2, puis 5 min : c'est le retour.
//!
//! Sur un appareil à batterie, la sonde a une fin (`rest`) : elle renonce après
//! quelques échecs et se tait tant que l'app est derrière ; le retour au
//! premier plan ou un changement de réseau la relancent.

mod probe;
mod rest;
mod rules;
mod state;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

pub use probe::{Outcome, PROBE_TIMEOUT_MS};
pub(crate) use rest::{app_active, app_is_behind};
pub use rules::{Restriction, candidates, eligibility, is_tentacle_token, restriction};
pub use state::RouteState;

use super::{SessionEvent, SessionMode};
use crate::context::CoreContext;
use crate::door::Event;

/// L'attente avant de revoir une route qui a échoué, selon le nombre d'échecs d'affilée.
const RETRY_DELAYS_MS: [u64; 4] = [30_000, 60_000, 120_000, 300_000];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum JellyfinRouteKind {
    /// Jellyfin lui-même : en-tête `Authorization: MediaBrowser … Token`.
    Direct,
    /// Le relais du serveur Tentacle : en-têtes `X-Emby-*`, cookie pour le web.
    Relay,
}

/// Pourquoi cette route — une liste FERMÉE (ces noms traversent la porte).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum JellyfinRouteReason {
    /// Session directe : il n'y a pas de serveur.
    DirectSession,
    /// Une adresse publiée par le serveur répond d'ici, au nom du compte.
    Reachable,
    /// Personne n'est connecté.
    NoSession,
    /// Le client web vit chez le serveur.
    Web,
    /// Un jeton du serveur (TV jumelée, profil, « voir en tant que ») : pas de jeton Jellyfin.
    DeviceToken,
    /// La session n'a pas de jeton.
    NoToken,
    /// Le serveur ne publie aucune adresse de Jellyfin (lecture directe coupée, serveur d'avant, muet).
    NoAddress,
    /// La route se décide (configuration du serveur ou sonde en cours).
    Probing,
    /// Aucune adresse publiée ne répond d'ici en Jellyfin de la session.
    Unreachable,
    /// Jellyfin refuse le jeton en direct.
    TokenRefused,
    /// Le compte porte une restriction que Jellyfin ne tient pas seul.
    RestrictedAccount,
    /// Le direct vient d'échouer : relais, et nouvelle sonde plus tard.
    DirectFailed,
}

/// Ce qu'un client lit de la route — JAMAIS le jeton.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct JellyfinRouteView {
    pub kind: JellyfinRouteKind,
    pub reason: JellyfinRouteReason,
    /// L'adresse à laquelle parler : Jellyfin (direct) ou le relais ; `null` sans session.
    pub base_url: Option<String>,
    /// Le relais du serveur, s'il y en a un : de quoi s'y replier.
    pub relay_url: Option<String>,
}

impl JellyfinRouteView {
    pub(crate) fn nobody() -> Self {
        Self {
            kind: JellyfinRouteKind::Relay,
            reason: JellyfinRouteReason::NoSession,
            base_url: None,
            relay_url: None,
        }
    }

    fn relay(relay_url: &str, reason: JellyfinRouteReason) -> Self {
        Self {
            kind: JellyfinRouteKind::Relay,
            reason,
            base_url: Some(relay_url.to_owned()),
            relay_url: Some(relay_url.to_owned()),
        }
    }
}

/// La route de la session en cours.
pub fn view(context: &CoreContext) -> JellyfinRouteView {
    context.session.route().view()
}

fn publish(context: &CoreContext, view: JellyfinRouteView) {
    if context.session.route().set_view(view.clone()) {
        context
            .events
            .emit(&Event::Session(SessionEvent::JellyfinRoute { route: view }));
    }
}

/// La session vient de changer : la route repart de ce qui est sûr.
pub(crate) fn session_changed(context: &CoreContext) {
    let route = context.session.route();
    route.next_generation();
    route.set_candidates(None);
    route.set_failures(0);
    let view = match context.session.current() {
        None => JellyfinRouteView::nobody(),
        Some(session) => match session.mode {
            SessionMode::Direct => JellyfinRouteView {
                kind: JellyfinRouteKind::Direct,
                reason: JellyfinRouteReason::DirectSession,
                base_url: Some(session.jellyfin.base_url.clone()),
                relay_url: None,
            },
            SessionMode::Server => JellyfinRouteView::relay(&session.jellyfin.base_url, JellyfinRouteReason::Probing),
        },
    };
    publish(context, view);
}

/// La configuration du serveur de la session vient d'être lue (`None` : elle
/// a échoué) : ses adresses de Jellyfin, puis la sonde.
pub(crate) fn config_read(context: &CoreContext, config: Option<&Value>) {
    super::server_info::config_read(context, config);
    if context.session.mode() != Some(SessionMode::Server) {
        return;
    }
    let route = context.session.route();
    route.set_candidates(Some(config.map(candidates).unwrap_or_default()));
    route.set_failures(0);
    start_probe(context, 0);
}

/// L'app dit que le réseau de l'appareil a changé : la route se revoit, en
/// passant par le relais le temps de la sonde (une adresse locale ne répond
/// plus hors de la maison).
pub(crate) fn network_changed(context: &CoreContext) {
    let route = context.session.route();
    let Some(session) = context.session.current() else {
        return;
    };
    if session.mode != SessionMode::Server || !route.configured() {
        return;
    }
    if route.direct_beside_server().is_some() {
        publish(
            context,
            JellyfinRouteView::relay(&session.jellyfin.base_url, JellyfinRouteReason::Probing),
        );
    }
    route.set_failures(0);
    start_probe(context, 0);
}

/// Une requête en direct n'a pas trouvé Jellyfin : le relais, tout de suite,
/// et une nouvelle sonde plus tard.
pub(crate) fn direct_failed(context: &CoreContext) {
    let route = context.session.route();
    let Some(session) = context.session.current() else {
        return;
    };
    if route.direct_beside_server().is_none() {
        return;
    }
    let failures = route.failures() + 1;
    route.set_failures(failures);
    publish(
        context,
        JellyfinRouteView::relay(&session.jellyfin.base_url, JellyfinRouteReason::DirectFailed),
    );
    start_probe(context, retry_delay(failures));
}

fn retry_delay(failures: u32) -> u64 {
    let index = (failures.max(1) - 1).min(RETRY_DELAYS_MS.len() as u32 - 1);
    RETRY_DELAYS_MS[index as usize]
}

/// Sonde (après `delay_ms`), publie, et recommence plus tard tant que
/// Jellyfin ne répond pas d'ici (`rest` dit jusqu'à quand). Une seule sonde à la fois.
fn start_probe(context: &CoreContext, delay_ms: u64) {
    let generation = context.session.route().next_generation();
    // L'app est derrière : rien ne part, la route se reverra au retour.
    if context.session.route().asleep() {
        return;
    }
    let background = context.clone();
    let route = context.session.route().clone();
    let task = context.tasks.spawn(async move {
        let mut delay_ms = delay_ms;
        loop {
            if delay_ms > 0 {
                background.timers.wait(delay_ms).await;
            }
            let Some(session) = background.session.current() else {
                return;
            };
            let outcome = probe::probe(&background, &session, &route.candidates()).await;
            if !route.is_current(generation) {
                return;
            }
            let relay = &session.jellyfin.base_url;
            match outcome {
                Outcome::Direct(base_url) => {
                    route.set_failures(0);
                    let view = JellyfinRouteView {
                        kind: JellyfinRouteKind::Direct,
                        reason: JellyfinRouteReason::Reachable,
                        base_url: Some(base_url),
                        relay_url: Some(relay.clone()),
                    };
                    return publish(&background, view);
                }
                Outcome::Relay(JellyfinRouteReason::Unreachable) => {
                    // Le relais en attendant ; Jellyfin sera peut-être joignable plus tard.
                    publish(
                        &background,
                        JellyfinRouteView::relay(relay, JellyfinRouteReason::Unreachable),
                    );
                    let failures = route.failures() + 1;
                    route.set_failures(failures);
                    if rest::gives_up(&background, failures).await {
                        return;
                    }
                    delay_ms = retry_delay(failures);
                }
                Outcome::Relay(reason) => return publish(&background, JellyfinRouteView::relay(relay, reason)),
            }
        }
    });
    context.session.route().set_probe(Some(task));
}

#[cfg(test)]
mod tests;
