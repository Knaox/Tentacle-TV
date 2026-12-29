//! LA SESSION VIT-ELLE ENCORE ? — portage de `sessionGuard.ts` (web, bureau).
//!
//! Le client ne décide JAMAIS seul qu'une session est morte : il demande un
//! verdict au serveur. Un refus explicite (401) est le seul motif de
//! déconnexion, et il doit être CONFIRMÉ — deux refus à cinq secondes
//! d'écart. Tout le reste (Jellyfin qui redémarre, réseau coupé, serveur
//! muet) garde la session.
//!
//! - mode serveur : `POST /api/auth/refresh` (le cookie pour le web, `{token}`
//!   pour les autres), qui tranche en interrogeant Jellyfin ;
//! - mode direct : `GET /Users/Me` avec le jeton du compte ;
//! - mobile : avant de fermer, une ré-authentification avec les identifiants
//!   gardés (`attemptReAuth`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::server::{Credentials, open, post_login};
use super::state::{Session, SessionMode};
use super::store::{self, KEY_CREDENTIALS, KEY_DEVICE_ID_JF};
use super::{SessionEvent, install};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::{HttpMethod, HttpRequest, Platform};
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::net::{RefusedResponse, Upstream, build_url};

/// Deux tentatives espacées de 5 s : un 401 isolé pendant un redémarrage de
/// Jellyfin ne suffit pas à fermer la session.
const CONFIRM_ATTEMPTS: u32 = 2;
const CONFIRM_DELAY_MS: u64 = 5_000;
/// Anti-rafale de la vérification au retour sur l'app (alt-tab répétés).
const FOCUS_THROTTLE_MS: u64 = 60_000;
/// La vérification de fond des apps laissées ouvertes : elle refait glisser
/// le cookie bien avant son échéance.
const PROACTIVE_INTERVAL_MS: u64 = 12 * 60 * 60 * 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SessionVerdict {
    /// La session vit.
    Ok,
    /// Fin de session CONFIRMÉE : elle vient d'être fermée ici.
    Expired,
    /// La session d'un PROFIL a pris fin (mobile) : celle du compte est revenue, et « Qui regarde ? »
    /// s'impose.
    ProfileEnded,
    /// Le serveur n'a pas tranché (panne, redémarrage) : la session est gardée.
    Unreachable,
    /// Rien n'a été demandé : une vérification vient d'avoir lieu, ou court encore.
    Skipped,
}

/// UNE question au serveur.
async fn ask(context: &CoreContext, session: &Session) -> SessionVerdict {
    match (&session.mode, &session.server) {
        (SessionMode::Server, Some(server)) => {
            let none: [(&str, &str); 0] = [];
            let mut request = HttpRequest::new(
                HttpMethod::Post,
                build_url(&server.server_url, "/api/auth/refresh", &none),
            )
            .credentials(server.with_credentials)
            .timeout(context.net.request_timeout_ms());
            // Le navigateur n'a rien à joindre : son cookie voyage seul. Les
            // autres soumettent leur jeton — sans lui, le serveur répond 401
            // dès sa première ligne.
            if let Some(token) = server.token.as_deref().filter(|_| !server.with_credentials) {
                request = request.json(&json!({ "token": token }));
            }
            match context.host.http.send(request).await {
                Ok(response) if response.status == 401 => SessionVerdict::Expired,
                // Un compte bloqué répond 403 : la session vit, sa page remplace l'app (`accounts/access/held.rs`).
                Ok(response) if response.status == 403 => {
                    context.net.report_refused(&RefusedResponse {
                        upstream: Upstream::Tentacle,
                        path: "/api/auth/refresh",
                        response: &response,
                    });
                    SessionVerdict::Unreachable
                }
                Ok(response) if response.is_success() => match response.json::<Value>() {
                    Some(body) if body.get("AccessToken").is_some() => SessionVerdict::Ok,
                    // Une page qui répond 200 sans être notre verdict.
                    _ => SessionVerdict::Unreachable,
                },
                _ => SessionVerdict::Unreachable,
            }
        }
        _ => match context.jellyfin() {
            Ok(jellyfin) => match jellyfin
                .fetch::<Value>(JellyfinRequest::get("/Users/Me").telemetry())
                .await
            {
                Ok(_) => SessionVerdict::Ok,
                Err(JellyfinError::Unauthorized) => SessionVerdict::Expired,
                Err(_) => SessionVerdict::Unreachable,
            },
            Err(_) => SessionVerdict::Unreachable,
        },
    }
}

/// `expiryConfirmed` : `Expired` seulement après deux refus explicites.
async fn confirmed(context: &CoreContext, session: &Session) -> SessionVerdict {
    for attempt in 0..CONFIRM_ATTEMPTS {
        if attempt > 0 {
            context.timers.wait(CONFIRM_DELAY_MS).await;
        }
        match ask(context, session).await {
            SessionVerdict::Expired => {}
            verdict => return verdict,
        }
    }
    SessionVerdict::Expired
}

/// Mobile : se reconnecter avec les identifiants gardés. `Ok` : la session
/// repart ; `Expired` : ils ne valent plus (et sont effacés) ; `Unreachable` :
/// panne, ou app derrière et identifiants sous clé (téléphone verrouillé) — ils restent pour un prochain essai.
async fn reauthenticate(context: &CoreContext, session: &Session) -> SessionVerdict {
    let store = &context.services.store;
    let kept = match store.get_json::<Credentials>(KEY_CREDENTIALS).await {
        Ok(kept) => kept,
        Err(_) if super::route::app_is_behind(context) => return SessionVerdict::Unreachable,
        // App ouverte, donc téléphone déverrouillé : ils ne se liront plus. Sans connexion neuve, la
        // session resterait morte à l'écran.
        Err(_) => None,
    };
    let (Some(server), Some(credentials)) = (&session.server, kept) else {
        return SessionVerdict::Expired;
    };
    match post_login(
        context,
        &server.server_url,
        &credentials.username,
        &credentials.password,
    )
    .await
    {
        Ok(login) => {
            if let Some(device_id) = login.device_id.as_deref().filter(|id| !id.is_empty()) {
                let _ = store.set(KEY_DEVICE_ID_JF, device_id).await;
            }
            match open(context, &server.server_url, login.auth).await {
                Ok(_) => SessionVerdict::Ok,
                Err(_) => SessionVerdict::Unreachable,
            }
        }
        Err(Refusal("invalid_credentials")) => {
            let _ = store.remove(KEY_CREDENTIALS).await;
            SessionVerdict::Expired
        }
        Err(_) => SessionVerdict::Unreachable,
    }
}

/// `session/validate` — demande un verdict, et ferme la session s'il est
/// confirmé qu'elle est morte. `throttled` : au retour sur l'app, pas plus
/// d'une vérification par minute.
pub async fn validate(context: &CoreContext, throttled: bool) -> Result<SessionVerdict, Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let now = context.host.clock.monotonic_ms();
    let recent = context
        .session
        .last_validation()
        .is_some_and(|last| now.saturating_sub(last) < FOCUS_THROTTLE_MS);
    if (throttled && recent) || !context.session.begin_validation(now) {
        return Ok(SessionVerdict::Skipped);
    }
    let verdict = settle(context, &session).await;
    context.session.end_validation();
    Ok(verdict)
}

async fn settle(context: &CoreContext, session: &Session) -> SessionVerdict {
    let verdict = confirmed(context, session).await;
    if verdict != SessionVerdict::Expired {
        return verdict;
    }
    let platform = match context.services.device().await {
        Ok(device) => device.platform,
        Err(_) => return SessionVerdict::Unreachable,
    };
    match (platform, session.mode) {
        // La TV jumelée a ses propres verdicts (appareil révoqué, profil
        // terminé) et son journal de déjumelage : pas encore portés. Le cœur
        // dit ce qu'il a vu, l'app décide comme aujourd'hui.
        (Platform::Tv, SessionMode::Server) => return SessionVerdict::Expired,
        (Platform::Mobile, SessionMode::Server) => {
            match super::profile::end_profile(context).await {
                Ok(true) => return SessionVerdict::ProfileEnded,
                Ok(false) => {}
                // Le stockage se refuse (téléphone verrouillé) : est-ce un profil ? On ne sait pas, et on
                // n'ouvre surtout pas le compte à sa place. La vérification suivante tranchera.
                Err(_) => return SessionVerdict::Unreachable,
            }
            let retried = reauthenticate(context, session).await;
            if retried != SessionVerdict::Expired {
                return retried;
            }
        }
        _ => {}
    }
    // Fin confirmée : la session est fermée ici, et les clients l'apprennent. En direct, le compte
    // quitte aussi l'appareil (sa tuile reste, « déconnecté ») : son jeton est mort (D-23).
    if session.mode == SessionMode::Direct {
        let _ = crate::accounts::direct::sign_out_active(context).await;
    }
    context.session.set_pending(None);
    let _ = store::clear(context).await;
    context.events.emit(&Event::Session(SessionEvent::Expired));
    install(context, None);
    SessionVerdict::Expired
}

/// L'app revient devant : sa session vit-elle encore ? Pas plus d'une vérification par minute, en tâche de fond.
pub(super) fn app_returned(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move {
        let _ = validate(&task, true).await;
    });
}

/// Branche le guet des 401 : au deuxième d'affilée, la session est vérifiée.
pub fn boot(context: &CoreContext) {
    let background = context.clone();
    context.session.watch().on_expired(move || {
        let context = background.clone();
        background.tasks.spawn(async move {
            // Le guet se rouvre à la fin de la vérification (`end_validation`).
            if validate(&context, false).await.is_err() {
                context.session.watch().settled();
            }
        });
    });
}

/// Web et bureau, session serveur : une vérification toutes les douze heures
/// tant que l'app reste ouverte. Elle ne ferme rien — elle fait glisser la
/// session.
pub async fn keep_alive(context: &CoreContext) {
    let wanted = match (context.session.current(), context.services.device().await) {
        (Some(session), Ok(device)) => {
            session.mode == SessionMode::Server && matches!(device.platform, Platform::Web | Platform::Desktop)
        }
        _ => false,
    };
    if !wanted {
        context.session.set_keep_alive(None);
        return;
    }
    let background = context.clone();
    let task = context.tasks.spawn(async move {
        loop {
            background.timers.wait(PROACTIVE_INTERVAL_MS).await;
            let Some(session) = background.session.current() else {
                return;
            };
            ask(&background, &session).await;
        }
    });
    context.session.set_keep_alive(Some(task));
}
