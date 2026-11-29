//! QUICK CONNECT — se connecter à Jellyfin sans taper de mot de passe :
//! l'appareil affiche un code, le compte l'approuve depuis un appareil déjà
//! connecté. C'est par lui qu'une TV se connecte sans serveur Tentacle.
//!
//! 1. `GET  /QuickConnect/Enabled`              → le serveur l'autorise-t-il ?
//! 2. `POST /QuickConnect/Initiate`             → `{ Secret, Code }`
//! 3. `GET  /QuickConnect/Connect?secret=…`     → `{ Authenticated }`, relu toutes les 5 s
//! 4. `POST /Users/AuthenticateWithQuickConnect { Secret }` → le jeton du compte
//!
//! ⚠️ Le secret part dans l'adresse de l'étape 3 : c'est l'API de Jellyfin,
//! on n'y peut rien. Il ne vit que dix minutes et ne se journalise jamais.

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::direct::{AuthResult, direct_access, jellyfin_base_url, open};
use super::{QuickConnectState, SessionEvent, store};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::jellyfin::{AuthWatch, JellyfinClient, JellyfinError, JellyfinRequest};

/// Le rythme de relecture (celui du client web de Jellyfin).
const POLL_INTERVAL_MS: u64 = 5_000;
/// Un code vit dix minutes chez Jellyfin ; au-delà, on arrête de demander.
const CODE_LIFETIME_MS: u64 = 10 * 60 * 1_000;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Initiated {
    secret: String,
    code: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ConnectState {
    #[serde(default)]
    authenticated: bool,
}

/// `session/quickConnectStart` — rend le code à afficher ; la suite arrive
/// par les évènements `session/quickConnect` puis `session/changed`.
pub async fn start(context: &CoreContext, base_url: &str) -> Result<String, Refusal> {
    let base_url = jellyfin_base_url(base_url)?;
    let seed = store::device_seed(context)
        .await
        .map_err(|error| Refusal(error.code()))?;
    // Une identité PROPRE à cette tentative : on ne sait pas encore quel
    // compte approuvera, et il ne doit révoquer le jeton d'aucun autre.
    let device_id = format!("{seed}-qc{}", context.random.hex(4));
    let access = direct_access(context, base_url, device_id).await?;
    // Sans jeton, les 401 de ce client ne disent rien d'une session.
    let client = JellyfinClient::new(context, access.clone(), AuthWatch::default());

    let enabled = client.get::<bool>("/QuickConnect/Enabled", &[]).await;
    if matches!(enabled, Ok(false)) {
        return Err(Refusal("quick_connect_disabled"));
    }
    let initiated = match client
        .fetch::<Initiated>(JellyfinRequest::post("/QuickConnect/Initiate"))
        .await
    {
        Ok(initiated) => initiated,
        // Jellyfin répond 401 quand Quick Connect est coupé.
        Err(JellyfinError::Unauthorized | JellyfinError::Forbidden) => return Err(Refusal("quick_connect_disabled")),
        Err(error) => return Err(error.into()),
    };

    let code = initiated.code.clone();
    let background = context.clone();
    let task = context.tasks.spawn(async move {
        let state = wait_for_approval(&background, &client, &initiated.secret).await;
        if state == QuickConnectState::Authorized {
            let exchange = JellyfinRequest::post("/Users/AuthenticateWithQuickConnect")
                .json(&json!({ "Secret": initiated.secret }));
            let opened = match client.fetch::<AuthResult>(exchange).await {
                Ok(result) => open(&background, access, result).await.is_ok(),
                Err(_) => false,
            };
            emit(
                &background,
                if opened {
                    QuickConnectState::Authorized
                } else {
                    QuickConnectState::Failed
                },
            );
        } else {
            emit(&background, state);
        }
    });
    context.session.set_pending(Some(task));
    Ok(code)
}

/// Relit l'état du code jusqu'à ce qu'un compte l'approuve, qu'il expire, ou
/// que le serveur le refuse. Une panne passagère ne compte pas : on redemande.
async fn wait_for_approval(context: &CoreContext, client: &JellyfinClient, secret: &str) -> QuickConnectState {
    let deadline = context.host.clock.monotonic_ms() + CODE_LIFETIME_MS;
    loop {
        context.timers.wait(POLL_INTERVAL_MS).await;
        let state = JellyfinRequest::get("/QuickConnect/Connect").query("secret", secret);
        match client.fetch::<ConnectState>(state).await {
            Ok(state) if state.authenticated => return QuickConnectState::Authorized,
            Ok(_) => {}
            // Le code n'existe plus chez Jellyfin : expiré, ou refusé.
            Err(JellyfinError::NotFound) => return QuickConnectState::Expired,
            Err(JellyfinError::Unauthorized | JellyfinError::Forbidden) => return QuickConnectState::Failed,
            Err(_) => {}
        }
        if context.host.clock.monotonic_ms() >= deadline {
            return QuickConnectState::Expired;
        }
    }
}

fn emit(context: &CoreContext, state: QuickConnectState) {
    context
        .events
        .emit(&Event::Session(SessionEvent::QuickConnect { state }));
}

/// `session/quickConnectCancel` — l'écran du code est quitté.
pub fn cancel(context: &CoreContext) {
    context.session.set_pending(None);
}
