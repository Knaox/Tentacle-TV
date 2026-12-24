//! Les sockets de l'hôte natif.
//!
//! La CONNEXION et la poignée de main passent par reqwest, exactement comme
//! une requête : mêmes certificats (le magasin de la plateforme), mêmes
//! erreurs. Seul le PROTOCOLE (trames, ping, fermeture) est celui de
//! tungstenite, posé sur la connexion que reqwest rend après le `101`.
//!
//! Chaque socket a sa tâche sur le fil du cœur (`pump`) : elle seule touche à
//! la connexion ; le cœur lui parle par deux files.
//!
//! Cette tâche part par le LANCEUR de l'hôte (`Spawner`), jamais par
//! `tokio::task::spawn_local` : celui-ci exige un `LocalSet`, que n'a pas un
//! cœur porté par le fil d'une interface (le bureau Dioxus) — il y paniquait.

use std::cell::{Cell, OnceCell};
use std::rc::Rc;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use tentacle_core::host::sync::{Either, Queue, race};
use tentacle_core::host::{
    CloseCause, Socket, SocketClose, SocketConnector, SocketError, SocketEvent, SocketMessage, SocketRequest,
    SocketState, Spawner, TransportError,
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::client::generate_key;
use tokio_tungstenite::tungstenite::handshake::derive_accept_key;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::{CloseFrame, Role};

use crate::http::classify;

/// Le temps laissé à l'autre bout pour répondre à notre fermeture.
const CLOSE_GRACE: Duration = Duration::from_secs(3);

type Stream = WebSocketStream<reqwest::Upgraded>;

pub struct ReqwestSockets {
    /// Bâti à la première socket. HTTP/1.1 seulement : une socket naît d'un
    /// `Upgrade`, que HTTP/2 ne connaît pas.
    client: OnceCell<Option<reqwest::Client>>,
    /// Le lanceur de l'hôte : il porte la tâche de chaque socket.
    spawner: Rc<dyn Spawner>,
}

impl ReqwestSockets {
    pub fn new(spawner: Rc<dyn Spawner>) -> Self {
        Self {
            client: OnceCell::new(),
            spawner,
        }
    }

    fn client(&self) -> Result<&reqwest::Client, SocketError> {
        self.client
            .get_or_init(|| {
                // Un fournisseur déjà posé (le client HTTP) est gardé.
                let _ = crate::tls_provider::ring_provider().install_default();
                let builder = reqwest::Client::builder()
                    .http1_only()
                    .connect_timeout(Duration::from_secs(10));
                crate::tls_provider::bench_authority(builder)
                    .build()
                    .ok()
            })
            .as_ref()
            .ok_or(SocketError::Other)
    }
}

#[async_trait(?Send)]
impl SocketConnector for ReqwestSockets {
    fn sends_headers(&self) -> bool {
        true
    }

    async fn connect(&self, request: SocketRequest) -> Result<Rc<dyn Socket>, SocketError> {
        let client = self.client()?;
        let timeout = Duration::from_millis(u64::from(request.timeout_ms));
        let stream = tokio::time::timeout(timeout, open(client, &request))
            .await
            .map_err(|_| SocketError::Timeout)??;

        let (outgoing, commands) = unbounded_channel();
        let socket = Rc::new(NativeSocket {
            outgoing,
            incoming: Queue::new(),
            state: Rc::new(Cell::new(SocketState::Open)),
            closed: Rc::new(Cell::new(None)),
        });
        let end = End {
            incoming: socket.incoming.clone(),
            state: socket.state.clone(),
            closed: socket.closed.clone(),
        };
        self.spawner.spawn(Box::pin(pump(stream, commands, end)));
        Ok(socket)
    }
}

/// La poignée de main : une requête `GET` qui demande à devenir une socket.
async fn open(client: &reqwest::Client, request: &SocketRequest) -> Result<Stream, SocketError> {
    let url = http_url(&request.url).ok_or(SocketError::InvalidRequest)?;
    let key = generate_key();
    let mut builder = client
        .get(url)
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header("Sec-WebSocket-Key", &key);
    if !request.protocols.is_empty() {
        builder = builder.header("Sec-WebSocket-Protocol", request.protocols.join(", "));
    }
    for (name, value) in &request.headers {
        builder = builder.header(name, value);
    }
    let response = builder.send().await.map_err(|error| from_transport(classify(&error)))?;
    if response.status() != reqwest::StatusCode::SWITCHING_PROTOCOLS {
        return Err(SocketError::Refused(response.status().as_u16()));
    }
    // Le serveur prouve qu'il a compris la demande : il rend la clé, dérivée.
    let accepted = response
        .headers()
        .get("Sec-WebSocket-Accept")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value == derive_accept_key(key.as_bytes()));
    if !accepted {
        return Err(SocketError::Other);
    }
    let upgraded = response.upgrade().await.map_err(|_| SocketError::Other)?;
    Ok(WebSocketStream::from_raw_socket(upgraded, Role::Client, None).await)
}

/// `ws` → `http`, `wss` → `https` : reqwest ne connaît que ces deux-là.
fn http_url(socket_url: &str) -> Option<String> {
    let (scheme, rest) = socket_url.split_once("://")?;
    let scheme = match scheme.to_ascii_lowercase().as_str() {
        "ws" | "http" => "http",
        "wss" | "https" => "https",
        _ => return None,
    };
    Some(format!("{scheme}://{rest}"))
}

fn from_transport(error: TransportError) -> SocketError {
    match error {
        TransportError::Unreachable => SocketError::Unreachable,
        TransportError::Timeout => SocketError::Timeout,
        TransportError::Tls => SocketError::Tls,
        TransportError::InvalidRequest => SocketError::InvalidRequest,
        TransportError::Other | TransportError::TooLarge => SocketError::Other,
    }
}

enum Command {
    Send(Message),
    Close(u16),
}

struct NativeSocket {
    outgoing: UnboundedSender<Command>,
    incoming: Queue<SocketEvent>,
    state: Rc<Cell<SocketState>>,
    closed: Rc<Cell<Option<SocketClose>>>,
}

#[async_trait(?Send)]
impl Socket for NativeSocket {
    fn state(&self) -> SocketState {
        self.state.get()
    }

    fn send(&self, message: SocketMessage) -> Result<(), SocketError> {
        if self.state.get() != SocketState::Open {
            return Err(SocketError::Closed);
        }
        let message = match message {
            SocketMessage::Text(text) => Message::text(text),
            SocketMessage::Binary(bytes) => Message::binary(bytes),
        };
        self.outgoing
            .send(Command::Send(message))
            .map_err(|_| SocketError::Closed)
    }

    async fn receive(&self) -> SocketEvent {
        match self.incoming.next().await {
            Some(event) => event,
            None => SocketEvent::Closed(self.closed.get().unwrap_or(LOST)),
        }
    }

    fn close(&self, code: u16) {
        if self.state.get() == SocketState::Open {
            self.state.set(SocketState::Closing);
            let _ = self.outgoing.send(Command::Close(code));
        }
    }
}

const LOST: SocketClose = SocketClose {
    cause: CloseCause::Lost,
    code: None,
};

/// Ce que la tâche d'une socket partage avec sa poignée.
struct End {
    incoming: Queue<SocketEvent>,
    state: Rc<Cell<SocketState>>,
    closed: Rc<Cell<Option<SocketClose>>>,
}

impl End {
    fn finish(&self, close: SocketClose) {
        if self.closed.get().is_none() {
            self.closed.set(Some(close));
            self.state.set(SocketState::Closed);
            self.incoming.push(SocketEvent::Closed(close));
            self.incoming.close();
        }
    }
}

/// La tâche d'une socket : elle fait partir ce que le cœur envoie et range ce
/// qui arrive, jusqu'à la fin de la connexion.
async fn pump(mut stream: Stream, mut commands: UnboundedReceiver<Command>, end: End) {
    loop {
        match race(commands.recv(), stream.next()).await {
            Either::First(Some(Command::Send(message))) => {
                if stream.send(message).await.is_err() {
                    return end.finish(LOST);
                }
            }
            Either::First(Some(Command::Close(code))) => {
                return end.finish(close_from_here(&mut stream, code).await);
            }
            // La poignée a été lâchée : fermer proprement, sans rien attendre.
            Either::First(None) => {
                let _ = stream.close(None).await;
                return end.finish(SocketClose {
                    cause: CloseCause::Local,
                    code: None,
                });
            }
            Either::Second(Some(Ok(Message::Text(text)))) => {
                end.incoming
                    .push(SocketEvent::Message(SocketMessage::Text(text.as_str().to_owned())));
            }
            Either::Second(Some(Ok(Message::Binary(bytes)))) => {
                end.incoming
                    .push(SocketEvent::Message(SocketMessage::Binary(bytes.to_vec())));
            }
            Either::Second(Some(Ok(Message::Close(frame)))) => {
                return end.finish(SocketClose {
                    cause: CloseCause::Remote,
                    code: frame.map(|frame| u16::from(frame.code)),
                });
            }
            // Ping et pong : tungstenite y répond de lui-même.
            Either::Second(Some(Ok(_))) => {}
            Either::Second(Some(Err(_)) | None) => return end.finish(LOST),
        }
    }
}

/// Notre fermeture : la trame part, puis on laisse à l'autre bout le temps de
/// la confirmer.
async fn close_from_here(stream: &mut Stream, code: u16) -> SocketClose {
    let frame = CloseFrame {
        code: CloseCode::from(code),
        reason: "".into(),
    };
    if stream.close(Some(frame)).await.is_ok() {
        let _ = tokio::time::timeout(CLOSE_GRACE, async { while let Some(Ok(_)) = stream.next().await {} }).await;
    }
    SocketClose {
        cause: CloseCause::Local,
        code: Some(code),
    }
}
