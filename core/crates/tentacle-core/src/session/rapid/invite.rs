//! L'INVITATION, côté appareil DÉJÀ CONNECTÉ (capacité `account.quickConnectInvite`) : l'ordinateur montre un
//! code et son QR code, un téléphone les lit (`join.rs`), l'ordinateur dit si c'est le sien.
//!
//! 1. `rapid/invite` → `POST /api/quick-connect/invite` : le code, le témoin, les adresses du serveur ;
//! 2. relevé toutes les deux secondes (`/invite/status`), le temps que l'écran reste ouvert → `rapid/asked`
//!    et la demande à confirmer, ou `rapid/inviteEnded` ;
//! 3. `rapid/approve` ou `rapid/deny`, les gestes de toujours (`approve.rs`) ;
//! 4. `rapid/inviteCancel` : l'écran est quitté, le code ne vaut plus rien.
//!
//! Le témoin ne sort d'ici que dans le lien du QR code ; ni lui ni l'identifiant ne vont à l'écran ou au journal.

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::approve::{RapidRequest, declares, refusal_of};
use super::invite_link::{InviteLink, build, phone_addresses};
use super::start::DEFAULT_INTERVAL_S;
use super::{RapidEvent, RapidQr, qr};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::{HttpMethod, TaskHandle};

pub(super) const CAPABILITY: &str = "account.quickConnectInvite";
const PATH: &str = "/api/quick-connect/invite";
/// Un relevé qui n'aboutit pas ne finit rien ; ce délai-là, oui (le code, puis la confirmation, et une marge).
const LONGEST_S: u32 = 180 + 120 + 10;

/// Ce que montre l'écran de l'ordinateur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidInvite {
    /// Six chiffres, à usage unique : pour le téléphone qui connaît déjà l'adresse du serveur.
    pub code: String,
    /// Secondes avant expiration.
    pub expires_in: u32,
    pub server_name: Option<String>,
    /// La matrice du QR code, prête à dessiner ; rien : aucune adresse qu'un téléphone puisse joindre — le code seul.
    pub qr: Option<RapidQr>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "outcome", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RapidInviting {
    Open(RapidInvite),
    /// Le refus du serveur, par son code (`quickConnect:refusals.<code>`).
    Refused {
        #[serde(deserialize_with = "crate::wire::fixed")]
        code: crate::wire::FixedStr,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Opened {
    invite_id: String,
    code: String,
    pass: String,
    expires_in: u32,
    interval: Option<u32>,
    server_id: String,
    server_name: Option<String>,
    #[serde(default)]
    addresses: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Told {
    status: String,
    interval: Option<u32>,
    request: Option<RapidRequest>,
}

/// L'invitation de cet appareil, tant que son écran est ouvert.
#[derive(Default)]
struct Inviting {
    live: Option<Live>,
}

struct Live {
    id: String,
    /// La demande montrée à l'écran.
    asked: Option<String>,
    interval_s: u32,
    deadline_ms: u64,
    watch: TaskHandle,
}

fn take(context: &CoreContext) -> Option<Live> {
    let live = context.with_state(|state: &mut Inviting| state.live.take());
    if let Some(live) = &live {
        live.watch.cancel();
    }
    live
}

fn keep_watching(context: &CoreContext, id: String, asked: Option<String>, interval_s: u32, deadline_ms: u64) {
    let background = context.clone();
    let watched = id.clone();
    let task = context.tasks.spawn(async move {
        follow(&background, &watched, interval_s, deadline_ms).await;
    });
    let live = Live {
        id,
        asked,
        interval_s,
        deadline_ms,
        watch: task,
    };
    context.with_state(|state: &mut Inviting| state.live = Some(live));
}

/// `rapid/invite` — une invitation neuve ; celle d'avant, sur cet appareil, est fermée.
pub(super) async fn invite(context: &CoreContext) -> Result<RapidInviting, Refusal> {
    if !declares(context, CAPABILITY).await {
        return Err(Refusal("rapid_unavailable"));
    }
    cancel(context).await;
    let server = context.tentacle()?;
    let request = server.request(HttpMethod::Post, PATH, &[]).json(&json!({}));
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Ok(RapidInviting::Refused {
            code: refusal_of(response.status, &response.body),
        });
    }
    let opened: Opened = response.json().ok_or(Refusal("server_unreadable"))?;
    let own = context
        .session
        .current()
        .and_then(|session| session.server.as_ref().map(|server| server.server_url.clone()))
        .unwrap_or_default();
    let addresses = phone_addresses(&opened.addresses, &own);
    let link = InviteLink {
        code: opened.code.clone(),
        pass: opened.pass,
        server_id: opened.server_id,
        addresses,
    };
    let interval_s = opened.interval.unwrap_or(DEFAULT_INTERVAL_S).clamp(1, 30);
    let deadline_ms = context.host.clock.monotonic_ms() + u64::from(LONGEST_S) * 1_000;
    keep_watching(context, opened.invite_id, None, interval_s, deadline_ms);
    Ok(RapidInviting::Open(RapidInvite {
        code: opened.code,
        expires_in: opened.expires_in,
        server_name: opened.server_name.filter(|name| !name.trim().is_empty()),
        qr: (!link.addresses.is_empty())
            .then(|| qr::encode(&build(&link)))
            .flatten(),
    }))
}

/// Relève l'invitation jusqu'à sa fin ; une panne passagère ne compte pas.
async fn follow(context: &CoreContext, id: &str, interval_s: u32, deadline_ms: u64) {
    let mut interval_s = interval_s;
    loop {
        context.timers.wait(u64::from(interval_s) * 1_000).await;
        match status(context, id).await {
            Some(told) if told.status == "asked" => {
                if let Some(request) = told.request {
                    show(context, id, request);
                }
                interval_s = told.interval.unwrap_or(interval_s).clamp(1, 30);
            }
            Some(told) if told.status == "waiting" => interval_s = told.interval.unwrap_or(interval_s).clamp(1, 30),
            Some(_) => break,
            None if context.host.clock.monotonic_ms() >= deadline_ms || context.tentacle().is_err() => break,
            None => {}
        }
    }
    let ours = context.with_state(|state: &mut Inviting| {
        let ours = state.live.as_ref().is_some_and(|live| live.id == id);
        if ours {
            state.live = None;
        }
        ours
    });
    if ours {
        context.events.emit(&Event::Rapid(RapidEvent::InviteEnded));
    }
}

/// Un appareil a lu le code : dit UNE fois, à celui qui regarde l'écran.
fn show(context: &CoreContext, id: &str, request: RapidRequest) {
    let fresh = context.with_state(|state: &mut Inviting| {
        let live = state.live.as_mut().filter(|live| live.id == id)?;
        let fresh = live.asked.as_deref() != Some(request.request_id.as_str());
        live.asked = Some(request.request_id.clone());
        fresh.then_some(())
    });
    if fresh.is_some() {
        context.events.emit(&Event::Rapid(RapidEvent::Asked { request }));
    }
}

async fn status(context: &CoreContext, id: &str) -> Option<Told> {
    let server = context.tentacle().ok()?;
    let request = server
        .request(HttpMethod::Post, &format!("{PATH}/status"), &[])
        .json(&json!({ "inviteId": id }));
    let response = context.host.http.send(request).await.ok()?;
    response.json::<Told>().filter(|_| response.is_success())
}

/// `rapid/inviteCancel` — l'écran est quitté : plus aucun relevé, et le serveur oublie le code.
pub(super) async fn cancel(context: &CoreContext) {
    let Some(live) = take(context) else {
        return;
    };
    let Ok(server) = context.tentacle() else {
        return;
    };
    let request = server
        .request(HttpMethod::Post, &format!("{PATH}/cancel"), &[])
        .json(&json!({ "inviteId": live.id }));
    // Un serveur muet : le code s'éteint de lui-même.
    let _ = context.host.http.send(request).await;
}

/// Ce qui attend pendant que la réponse part : le relevé dirait « finie » d'une demande qu'on vient de confirmer.
pub(super) struct Paused(Live);

pub(super) fn pause(context: &CoreContext, request_id: &str) -> Option<Paused> {
    let answering = context.with_state(|state: &mut Inviting| {
        state
            .live
            .as_ref()
            .is_some_and(|live| live.asked.as_deref() == Some(request_id))
    });
    answering.then(|| take(context)).flatten().map(Paused)
}

/// La réponse n'est pas partie : la demande attend toujours, le relevé reprend.
pub(super) fn resume(context: &CoreContext, paused: Paused) {
    let live = paused.0;
    keep_watching(context, live.id, live.asked, live.interval_s, live.deadline_ms);
}
