//! Le PORTEUR d'une invitation : une seconde session du MÊME compte (même
//! jeton, identité d'appareil suffixée) qui crée le groupe dont le nom porte
//! l'invitation (`name`). La session principale reste dans SON groupe : la
//! lecture n'est jamais touchée.
//!
//! Sa socket est ouverte le temps de porter (hôte qui sait poser un en-tête) :
//! si l'app s'arrête, la socket tombe, Jellyfin clôt la session et défait le
//! groupe porteur de lui-même — rien ne traîne chez l'utilisateur. Relevé sur
//! Jellyfin 10.11.11 (24/11) : créer, être vu des autres comptes, tomber avec
//! la socket, quitter.

use std::rc::Rc;

use serde_json::json;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::sync::{Either, race};
use crate::host::{Socket, SocketEvent, SocketMessage, TaskHandle};
use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::session::SessionMode;

/// Ce qui distingue l'appareil du porteur de celui de la session.
const DEVICE_SUFFIX: &str = ".invite";
const KEEP_ALIVE_MS: u64 = 30_000;
const KEEP_ALIVE: &str = r#"{"MessageType":"KeepAlive"}"#;

#[derive(Default)]
struct Courier {
    /// Le nom porté en ce moment ; rien : aucun groupe porteur.
    carried: Option<String>,
    socket: Option<Rc<dyn Socket>>,
    serving: Option<TaskHandle>,
}

/// Le client du porteur : celui de la session, sous une autre identité d'appareil. En direct seulement.
fn client(context: &CoreContext) -> Result<JellyfinClient, Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    if session.mode != SessionMode::Direct {
        return Err(Refusal(super::super::channel::REFUSAL_UNAVAILABLE));
    }
    let mut access = session.jellyfin.clone();
    access.identity.device_id.push_str(DEVICE_SUFFIX);
    Ok(JellyfinClient::new(context, access, context.session.watch().clone()))
}

/// Tient la socket du porteur ouverte ; à sa chute, Jellyfin a défait le groupe : il n'est plus porté.
async fn serve(context: CoreContext, socket: Rc<dyn Socket>) {
    loop {
        match race(socket.receive(), context.timers.wait(KEEP_ALIVE_MS)).await {
            Either::First(SocketEvent::Closed(_)) => break,
            Either::First(SocketEvent::Message(message)) => {
                if message.as_text().is_some_and(|text| text.contains("ForceKeepAlive")) {
                    let _ = socket.send(SocketMessage::Text(KEEP_ALIVE.to_owned()));
                }
            }
            Either::Second(()) => {
                let _ = socket.send(SocketMessage::Text(KEEP_ALIVE.to_owned()));
            }
        }
    }
    context.with_state(|courier: &mut Courier| {
        courier.socket = None;
        courier.carried = None;
    });
}

async fn open_socket(context: &CoreContext, client: &JellyfinClient) {
    let held = context.read_state(|courier: &Courier| courier.socket.is_some());
    if held || !context.host.sockets.sends_headers() {
        return;
    }
    let Some(request) = client.socket_request() else { return };
    let Ok(socket) = context.host.sockets.connect(request).await else {
        return;
    };
    let serving = context.tasks.spawn(serve(context.clone(), socket.clone()));
    context.with_state(|courier: &mut Courier| {
        courier.socket = Some(socket);
        courier.serving = Some(serving);
    });
}

/// Porte `name` : le groupe porteur est (re)créé à ce nom — créer un groupe fait quitter le
/// précédent, c'est ainsi qu'un nom se change. Sans effet s'il le porte déjà.
pub(super) async fn carry(context: &CoreContext, name: &str) -> Result<(), Refusal> {
    if context.read_state(|courier: &Courier| courier.carried.as_deref() == Some(name)) {
        return Ok(());
    }
    let client = client(context)?;
    open_socket(context, &client).await;
    client
        .execute(JellyfinRequest::post("/SyncPlay/New").json(&json!({ "GroupName": name })))
        .await?;
    context.with_state(|courier: &mut Courier| courier.carried = Some(name.to_owned()));
    Ok(())
}

/// Lâche tout sans un mot à Jellyfin (la session n'est plus celle du porteur) : la socket fermée, il défait
/// le groupe porteur de lui-même.
pub(super) fn abandon(context: &CoreContext) {
    let courier = context.with_state(|courier: &mut Courier| std::mem::take(courier));
    if let Some(serving) = courier.serving {
        serving.cancel();
    }
    if let Some(socket) = courier.socket {
        socket.close(1000);
    }
}

/// Ne porte plus rien : le groupe porteur est quitté (il disparaît), la socket rendue.
pub(super) async fn rest(context: &CoreContext) {
    let (carried, socket, serving) = context
        .with_state(|courier: &mut Courier| (courier.carried.take(), courier.socket.take(), courier.serving.take()));
    if let Some(serving) = serving {
        serving.cancel();
    }
    if carried.is_some()
        && let Ok(client) = client(context)
    {
        let _ = client.execute(JellyfinRequest::post("/SyncPlay/Leave")).await;
    }
    if let Some(socket) = socket {
        socket.close(1000);
    }
}
