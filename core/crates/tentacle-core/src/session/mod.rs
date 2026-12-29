//! LA SESSION — axe 1 (socle) : à quel serveur on parle, et au nom de qui.
//!
//! Jellyfin en DIRECT est le fournisseur toujours présent : le cœur lui parle
//! avec le jeton de l'UTILISATEUR, jamais une clé d'administration. Le serveur
//! Tentacle est un fournisseur de plus, facultatif, auquel le cœur parle
//! exactement comme les clients d'aujourd'hui.
//!
//! - `state` : la session en cours, telle que les domaines la lisent ;
//! - `store` : où elle dort entre deux lancements (les clés d'aujourd'hui) ;
//! - `direct`, `quick_connect` : se connecter à Jellyfin sans serveur ;
//! - `direct_gate` : la connexion directe existe-t-elle dans CE moteur (compilation, H-11) ? ;
//! - `server` : se connecter au serveur Tentacle, s'en déconnecter, en changer ;
//! - `validate` : la session vit-elle encore ? ;
//! - `verify` : est-ce un serveur Tentacle ? ;
//! - `account_card`, `profile` : le compte gardé, et la session d'un profil (mobile) ;
//! - `pairing` : jumeler une TV par un code (relais ou serveur) ;
//! - `messages` : ce qui traverse la porte ;
//! - `tentacle` : le client du serveur Tentacle ;
//! - `server_info` : qui est un Jellyfin, d'après son adresse ;
//! - `route` : par où parler à Jellyfin — en direct dès qu'il est joignable,
//!   sinon par le relais du serveur.

mod account_card;
mod address_label;
mod direct;
pub mod direct_gate;
#[cfg(test)]
mod direct_gate_tests;
pub mod discovery;
pub mod features;
pub mod impersonation;
pub mod launch_mirror;
mod messages;
mod pairing;
mod profile;
mod quick_connect;
pub mod rapid;
pub mod remote;
pub mod route;
mod server;
mod server_info;
mod state;
mod store;
mod tentacle;
pub mod tv;
mod validate;
mod verify;

pub(crate) use account_card::set_photo;
pub use account_card::{UserRefresh, merge_fresh_user};
pub use address_label::server_address_label;
pub use direct_gate::{BUILT_WITH_JELLYFIN_DIRECT, REFUSAL_JELLYFIN_DIRECT_OFF};
pub use features::FEATURES;
pub use messages::{QuickConnectCode, QuickConnectState, SessionAnswer, SessionEvent, SessionIntent};
pub use pairing::{PAIRING_RELAY_URL, PairingCode, PairingState, PairingVia};
pub(crate) use profile::end_profile;
pub use remote::{AdminMessage, RemoteGesture};
pub use route::{JellyfinRouteKind, JellyfinRouteReason, JellyfinRouteView};
pub use server_info::{PublicInfo, PublicInfoError, fetch_public_info};
pub use state::{Provider, Session, SessionMode, SessionSettings, SessionState, SessionUser, SessionView};
pub use store::{DirectRecord, device_seed, token_mark};
pub use tentacle::{TentacleAccess, TentacleClient, TentacleError};
pub use validate::{SessionVerdict, boot};
pub use verify::{ServerCheck, normalize_server_url, verify_server};

use crate::context::CoreContext;
use crate::door::{Event, Refusal};

/// Met la session en place (ou la retire, `None`) et le DIT : aux clients
/// (`session/changed`) et aux capacités, qui relisent ce que le serveur
/// déclare. Toute ouverture, reprise ou fermeture passe par ici.
pub(crate) fn install(context: &CoreContext, session: Option<Session>) -> Option<SessionView> {
    let view = session.as_ref().map(Session::view);
    let other = !same_voice(context.session.current().as_deref(), session.as_ref());
    // AVANT : la musique du compte qui s'en va s'arrête, et se dit encore en son nom.
    crate::octave::listening::account::session_changing(context, session.as_ref());
    crate::octave::listening::last::session_changing(context, session.as_ref());
    context.session.set(session);
    // « Qui regarde ? » sait d'où vient la session (relue, ou ouverte ici) avant que l'évènement ne parte.
    crate::family::who::session_seen(context, view.as_ref());
    context
        .events
        .emit(&Event::Session(SessionEvent::Changed { session: view.clone() }));
    route::session_changed(context);
    crate::capabilities::session_changed(context);
    if other {
        // Les canaux d'avant parlaient au nom d'un autre compte ou d'un autre serveur : fermés, puis
        // rouverts pour celui-ci. Restée ouverte, la séance d'un serveur Tentacle quitté cachait au
        // lecteur le groupe Jellyfin rejoint ensuite en direct (24/12).
        crate::watch_together::session_changed(context);
        crate::library::live::session_changed(context);
    }
    view
}

/// Ces deux sessions parlent-elles au nom du même compte, par le même serveur, avec le même jeton ?
fn same_voice(before: Option<&Session>, after: Option<&Session>) -> bool {
    match (before, after) {
        (None, None) => true,
        (Some(before), Some(after)) => {
            let server = |session: &Session| session.server.as_ref().map(|server| server.server_url.clone());
            let (one, two) = (&before.jellyfin, &after.jellyfin);
            before.mode == after.mode
                && before.user.id == after.user.id
                && server(before) == server(after)
                && (&one.base_url, &one.token, &one.identity.device_id)
                    == (&two.base_url, &two.token, &two.identity.device_id)
        }
        _ => false,
    }
}

pub async fn handle(context: &CoreContext, intent: SessionIntent) -> Result<SessionAnswer, Refusal> {
    match intent {
        SessionIntent::ServerInfo { base_url } => {
            let info = fetch_public_info(&context.host, &base_url)
                .await
                .map_err(|error| Refusal(error.code()))?;
            context.events.emit(&Event::Session(SessionEvent::ServerIdentified {
                base_url,
                server_id: info.id.clone(),
                ready: info.ready,
            }));
            Ok(SessionAnswer::ServerInfo(info))
        }
        SessionIntent::Configure {
            server_url,
            language,
            request_timeout_ms,
            offline,
        } => {
            if let Some(server_url) = server_url {
                let web_server_url =
                    Some(crate::net::normalize_base_url(&server_url).to_owned()).filter(|url| !url.is_empty());
                context.session.set_settings(SessionSettings { web_server_url });
            }
            if let Some(language) = language {
                context.net.set_language(Some(language));
            }
            if let Some(timeout_ms) = request_timeout_ms {
                context.net.set_request_timeout_ms(timeout_ms);
            }
            if let Some(offline) = offline {
                context.net.set_offline(offline);
            }
            Ok(SessionAnswer::Configure(()))
        }
        SessionIntent::Restore => {
            let view = restore(context).await?;
            validate::keep_alive(context).await;
            Ok(SessionAnswer::Restore(view))
        }
        SessionIntent::MirrorRead { slot } => {
            let body = match context.session.current() {
                Some(session) => {
                    let view = session.view();
                    let owner = launch_mirror::owner(&view.server_url, &view.user_id);
                    launch_mirror::read(&context.storage, &owner, &slot, context.now_ms())
                        .map_err(|error| Refusal(error.code()))?
                }
                None => None,
            };
            Ok(SessionAnswer::MirrorRead(body))
        }
        SessionIntent::MirrorWrite { slot, body } => {
            // Hors ligne, une réponse est celle de l'appareil (la musique gardée, le Jellyfin local) :
            // jamais le dernier contenu connu du SERVEUR (L-7).
            let kept = match context
                .session
                .current()
                .filter(|_| !crate::connectivity::offline_now(context))
            {
                Some(session) => {
                    let view = session.view();
                    let owner = launch_mirror::owner(&view.server_url, &view.user_id);
                    launch_mirror::write(&context.storage, &owner, &slot, &body, context.now_ms())
                        .map_err(|error| Refusal(error.code()))?
                }
                None => false,
            };
            Ok(SessionAnswer::MirrorWrite(kept))
        }
        SessionIntent::SetServer { server_url } => account_card::set_server(context, &server_url)
            .await
            .map(SessionAnswer::SetServer),
        SessionIntent::RefreshUser => account_card::refresh_user(context)
            .await
            .map(SessionAnswer::RefreshUser),
        SessionIntent::SetPhoto { image_tag } => account_card::set_photo(context, image_tag.as_deref())
            .await
            .map(SessionAnswer::SetPhoto),
        SessionIntent::OpenProfile { picked } => profile::open_profile(context, &picked)
            .await
            .map(SessionAnswer::OpenProfile),
        SessionIntent::ServerAddressLabels { urls } => Ok(SessionAnswer::ServerAddressLabels(
            urls.iter().map(|url| server_address_label(url)).collect(),
        )),
        SessionIntent::Current => Ok(SessionAnswer::Current(
            context.session.current().map(|session| session.view()),
        )),
        SessionIntent::LoginDirect {
            base_url,
            username,
            password,
        } => {
            direct_gate::require_jellyfin_direct()?;
            direct::login(context, &base_url, &username, &password)
                .await
                .map(SessionAnswer::LoginDirect)
        }
        SessionIntent::QuickConnectStart { base_url } => {
            direct_gate::require_jellyfin_direct()?;
            quick_connect::start(context, &base_url)
                .await
                .map(|code| SessionAnswer::QuickConnectStart(QuickConnectCode { code }))
        }
        SessionIntent::QuickConnectCancel => {
            quick_connect::cancel(context);
            Ok(SessionAnswer::QuickConnectCancel(()))
        }
        SessionIntent::Logout => {
            // La session qui se ferme dit où mène la déconnexion (H-13 : `connect/entry` › `start`).
            if let Some(session) = context.session.current() {
                // Ce qu'elle a montré au premier écran part avec elle (L-7).
                let view = session.view();
                let owner = launch_mirror::owner(&view.server_url, &view.user_id);
                let _ = launch_mirror::forget(&context.storage, &owner);
                let _ = crate::extensions::pages::kept::forget(&context.storage, &owner);
                let _ = crate::library::wall::kept::forget(&context.storage, &owner);
                crate::appearance::picture::memory::forget(context);
                store::remember_mode(context, session.mode)
                    .await
                    .map_err(|error| Refusal(error.code()))?;
            }
            let done = match context.session.current() {
                Some(session) if session.mode == SessionMode::Server => server::logout(context, &session).await,
                _ => {
                    // Le compte ouvert quitte l'appareil d'abord (sa tuile reste, « déconnecté ») : D-23.
                    let _ = crate::accounts::direct::sign_out_active(context).await;
                    direct::logout(context).await
                }
            };
            context.session.set_keep_alive(None);
            done.map(SessionAnswer::Logout)
        }
        SessionIntent::VerifyServer { url } => Ok(SessionAnswer::VerifyServer(verify_server(context, &url).await)),
        SessionIntent::LoginServer {
            server_url,
            username,
            password,
        } => {
            let view = server::login(context, server_url.as_deref(), &username, &password).await?;
            validate::keep_alive(context).await;
            Ok(SessionAnswer::LoginServer(view))
        }
        SessionIntent::Validate { throttled } => validate::validate(context, throttled)
            .await
            .map(SessionAnswer::Validate),
        SessionIntent::ChangeServer => {
            context.session.set_keep_alive(None);
            server::change_server(context).await.map(SessionAnswer::ChangeServer)
        }
        SessionIntent::PairStart {
            via,
            server_url,
            device_name,
        } => pairing::start(context, via, server_url.as_deref(), device_name.as_deref())
            .await
            .map(SessionAnswer::PairStart),
        SessionIntent::PairCancel => {
            context.session.set_pending(None);
            Ok(SessionAnswer::PairCancel(()))
        }
        SessionIntent::JellyfinRoute => Ok(SessionAnswer::JellyfinRoute(route::view(context))),
        SessionIntent::NetworkChanged => {
            route::network_changed(context);
            Ok(SessionAnswer::NetworkChanged(route::view(context)))
        }
        SessionIntent::AppActive { active } => {
            route::app_active(context, active);
            Ok(SessionAnswer::AppActive(route::view(context)))
        }
        SessionIntent::JellyfinRouteFailed => {
            route::direct_failed(context);
            Ok(SessionAnswer::JellyfinRouteFailed(route::view(context)))
        }
    }
}

/// Relit la session du stockage et la met en place. Les domaines apprennent
/// qu'elle est là par `session/changed`, comme pour une connexion.
async fn restore(context: &CoreContext) -> Result<Option<SessionView>, Refusal> {
    let session = store::load(context).await.map_err(|error| Refusal(error.code()))?;
    // Une session DIRECTE gardée ne se rouvre pas dans un moteur sans le direct (H-11) : elle
    // reste au stockage, intacte, pour un moteur qui l'a ; ici, l'écran de connexion de Tentacle.
    let session = session.filter(|session| session.mode != SessionMode::Direct || direct_gate::jellyfin_direct());
    // Une session directe que la mémoire de l'appareil ne tient pas se répare (F-24) ; au mieux.
    if let Some(session) = session.as_ref() {
        let _ = crate::accounts::direct::session_restored(context, session).await;
    }
    Ok(install(context, session))
}

#[cfg(test)]
mod tests;
