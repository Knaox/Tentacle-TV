//! LIRE LE CODE D'UN APPAREIL CONNECTÉ, côté nouvel appareil (« le téléphone scanne l'ordinateur ») : le QR code
//! d'une invitation (`invite_link.rs`), ou ses six chiffres devant un serveur déjà connu.
//!
//! 1. l'adresse : la première du QR code où répond bien LE serveur annoncé (`serverId`) — la publique d'abord,
//!    celle de la maison si la publique ne répond pas ;
//! 2. `POST /api/quick-connect/join` : le code, ce que dépose tout nouvel appareil (`start::deposit`), et la
//!    PREUVE que cette clé est la nôtre quand on a visé l'écran ;
//! 3. dès lors, c'est la demande ordinaire : l'ordinateur confirme, `rapid/state` dit l'issue, la session est
//!    retirée par notre secret et n'est acceptée que scellée pour notre clé (`deliver.rs`).

use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::Poll;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::deliver::answers_as;
use super::invite_link::{InviteLink, parse, proof, server_code};
use super::start::{Attempt, CLAIM_WINDOW_S, CODE_LIFETIME_S, DEFAULT_INTERVAL_S, deposit, emit, watch};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpRequest;
use crate::net::normalize_base_url;

/// Le code est lu : l'appareil connecté doit confirmer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidJoined {
    pub server_name: Option<String>,
    /// L'adresse retenue : celle où la session s'ouvrira.
    pub server_url: String,
    /// Secondes laissées à l'autre appareil pour confirmer.
    pub expires_in: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Joined {
    expires_in: Option<u32>,
    interval: Option<u32>,
    server_name: Option<String>,
}

/// Ce qu'on a lu : où aller, avec quel code, et le témoin s'il vient du QR code.
struct Read {
    server_url: String,
    code: String,
    pass: Option<String>,
}

/// Le refus du serveur, dans la liste fermée des refus d'un nouvel appareil.
fn refusal(status: u16, body: &[u8]) -> Refusal {
    let error = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|value| value.get("error").and_then(Value::as_str).map(str::to_owned));
    Refusal(match (status, error.as_deref()) {
        (_, Some("unknown_code")) => "rapid_code_unknown",
        (_, Some("already_used")) => "rapid_code_used",
        (_, Some("key_mismatch")) => "rapid_key_mismatch",
        (_, Some("disabled")) => "rapid_disabled",
        (_, Some("account_sessions_unavailable")) => "rapid_account_unavailable",
        (429, _) => "rapid_rate_limited",
        // Un serveur d'avant (ou sans la capacité) : la route n'existe pas.
        (404, _) => "rapid_unavailable",
        _ => "server_error",
    })
}

/// La première adresse, DANS L'ORDRE, où répond ce serveur. Elles sont essayées de front : une adresse muette
/// ne fait attendre que si aucune avant elle n'a répondu.
async fn reachable(context: &CoreContext, link: &InviteLink) -> Option<String> {
    let mut probes: Vec<Pin<Box<dyn Future<Output = bool> + '_>>> = link
        .addresses
        .iter()
        .map(|address| {
            Box::pin(answers_as(context, address, &link.server_id)) as Pin<Box<dyn Future<Output = bool> + '_>>
        })
        .collect();
    let mut answers: Vec<Option<bool>> = vec![None; probes.len()];
    let found = poll_fn(|cx| {
        for (probe, answer) in probes.iter_mut().zip(answers.iter_mut()) {
            if answer.is_none()
                && let Poll::Ready(answered) = probe.as_mut().poll(cx)
            {
                *answer = Some(answered);
            }
        }
        match answers.iter().position(|answer| *answer != Some(false)) {
            Some(first) if answers[first] == Some(true) => Poll::Ready(Some(first)),
            Some(_) => Poll::Pending,
            None => Poll::Ready(None),
        }
    })
    .await?;
    Some(normalize_base_url(&link.addresses[found]).to_owned())
}

async fn read(context: &CoreContext, input: &str, server_url: Option<&str>) -> Result<Read, Refusal> {
    if let Some(link) = parse(input) {
        return Ok(Read {
            server_url: reachable(context, &link)
                .await
                .ok_or(Refusal("rapid_server_unreachable"))?,
            code: link.code,
            pass: Some(link.pass),
        });
    }
    let code = server_code(input).ok_or(Refusal("rapid_bad_code"))?;
    let server_url = server_url
        .map(normalize_base_url)
        .filter(|url| !url.is_empty())
        .ok_or(Refusal("rapid_no_server"))?;
    Ok(Read {
        server_url: server_url.to_owned(),
        code,
        pass: None,
    })
}

/// `rapid/join` — la demande est déposée ; son relevé part en tâche de fond, comme pour `rapid/start`.
pub(super) async fn join(context: &CoreContext, input: &str, server_url: Option<&str>) -> Result<RapidJoined, Refusal> {
    let Read { server_url, code, pass } = read(context, input, server_url).await?;
    let device = context.services.device().await.map_err(|error| Refusal(error.code()))?;
    let attempt = Attempt::new(context);
    let mut body = deposit(context, &device, &attempt).await?;
    if let Some(proof) = pass.and_then(|pass| proof(&pass, &code, &attempt.verifier, attempt.key_text().as_deref())) {
        body["proof"] = json!(proof);
    }
    body["code"] = json!(code);
    let request = HttpRequest::post(format!("{server_url}/api/quick-connect/join"))
        .json(&body)
        .timeout(context.net.request_timeout_ms());
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Err(refusal(response.status, &response.body));
    }
    let joined: Joined = response.json().ok_or(Refusal("server_unreadable"))?;
    let expires_in = joined.expires_in.unwrap_or(CLAIM_WINDOW_S).min(CODE_LIFETIME_S);
    let interval = joined.interval.unwrap_or(DEFAULT_INTERVAL_S).clamp(1, 30);

    let (background, address) = (context.clone(), server_url.clone());
    let task = context.tasks.spawn(async move {
        let deadline = background.host.clock.monotonic_ms() + u64::from(expires_in + CLAIM_WINDOW_S) * 1_000;
        let state = watch(&background, &address, &attempt, interval, deadline).await;
        emit(&background, state);
    });
    context.session.set_pending(Some(task));
    Ok(RapidJoined {
        server_name: joined.server_name.filter(|name| !name.trim().is_empty()),
        server_url,
        expires_in,
    })
}
