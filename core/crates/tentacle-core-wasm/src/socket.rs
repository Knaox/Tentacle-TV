//! Les sockets de l'hôte web : le `WebSocket` du fil courant — celui de la
//! page, d'un Worker ou de Node (22 et plus).
//!
//! ⚠️ Un navigateur ne laisse poser AUCUN en-tête sur la poignée de main
//! (`sends_headers` rend faux) et ne dit rien d'une ouverture ratée, sinon
//! qu'elle a raté : ni statut HTTP, ni raison.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use async_trait::async_trait;
use js_sys::{Array, ArrayBuffer, Uint8Array};
use tentacle_core::host::sync::{Either, Queue, SlotSender, race, slot};
use tentacle_core::host::{
    CloseCause, Sleeper, Socket, SocketClose, SocketConnector, SocketError, SocketEvent, SocketMessage, SocketRequest,
    SocketState,
};
use wasm_bindgen::prelude::*;
use web_sys::{BinaryType, CloseEvent, MessageEvent, WebSocket};

use crate::clock::JsSleeper;

/// Le code d'une connexion tombée sans fermeture (jamais envoyé, seulement constaté).
const ABNORMAL_CLOSURE: u16 = 1006;

pub struct JsSockets;

#[async_trait(?Send)]
impl SocketConnector for JsSockets {
    fn sends_headers(&self) -> bool {
        false
    }

    async fn connect(&self, request: SocketRequest) -> Result<Rc<dyn Socket>, SocketError> {
        let socket = if request.protocols.is_empty() {
            WebSocket::new(&request.url)
        } else {
            let protocols: Array = request.protocols.iter().map(|name| JsValue::from_str(name)).collect();
            WebSocket::new_with_str_sequence(&request.url, &protocols)
        }
        .map_err(|_| SocketError::InvalidRequest)?;
        socket.set_binary_type(BinaryType::Arraybuffer);

        let (opened, opening) = slot::<bool>();
        let handle = JsSocket::listen(socket, opened);
        // Un échec lâche `handle`, qui referme ce qui a pu s'ouvrir.
        match race(opening, JsSleeper.sleep(u64::from(request.timeout_ms))).await {
            Either::First(Some(true)) => Ok(Rc::new(handle)),
            Either::First(_) => Err(SocketError::Unreachable),
            Either::Second(()) => Err(SocketError::Timeout),
        }
    }
}

/// Ce que la socket partage avec ses écouteurs JavaScript.
struct Shared {
    incoming: Queue<SocketEvent>,
    state: Cell<SocketState>,
    closed: Cell<Option<SocketClose>>,
    /// Le code de NOTRE fermeture, quand c'est nous qui la demandons.
    closing_with: Cell<Option<u16>>,
}

impl Shared {
    fn finish(&self, close: SocketClose) {
        if self.closed.get().is_none() {
            self.closed.set(Some(close));
            self.state.set(SocketState::Closed);
            self.incoming.push(SocketEvent::Closed(close));
            self.incoming.close();
        }
    }
}

struct JsSocket {
    socket: WebSocket,
    shared: Rc<Shared>,
    // Les écouteurs vivent autant que la socket : JavaScript les rappelle.
    _on_open: Closure<dyn FnMut()>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_close: Closure<dyn FnMut(CloseEvent)>,
}

impl JsSocket {
    /// Pose les écouteurs ; `opened` reçoit `true` à l'ouverture, `false` si
    /// la socket se ferme avant de s'être ouverte.
    fn listen(socket: WebSocket, opened: SlotSender<bool>) -> Self {
        let shared = Rc::new(Shared {
            incoming: Queue::new(),
            state: Cell::new(SocketState::Open),
            closed: Cell::new(None),
            closing_with: Cell::new(None),
        });
        let opened = Rc::new(RefCell::new(Some(opened)));

        let on_open = Closure::<dyn FnMut()>::new({
            let opened = opened.clone();
            move || {
                if let Some(opened) = opened.borrow_mut().take() {
                    opened.fill(true);
                }
            }
        });
        let on_message = Closure::<dyn FnMut(MessageEvent)>::new({
            let shared = shared.clone();
            move |event: MessageEvent| {
                let data = event.data();
                let message = match data.as_string() {
                    Some(text) => SocketMessage::Text(text),
                    None => match data.dyn_into::<ArrayBuffer>() {
                        Ok(buffer) => SocketMessage::Binary(Uint8Array::new(&buffer).to_vec()),
                        Err(_) => return,
                    },
                };
                shared.incoming.push(SocketEvent::Message(message));
            }
        });
        let on_close = Closure::<dyn FnMut(CloseEvent)>::new({
            let shared = shared.clone();
            move |event: CloseEvent| {
                if let Some(opened) = opened.borrow_mut().take() {
                    opened.fill(false);
                }
                shared.finish(match shared.closing_with.get() {
                    Some(code) => SocketClose {
                        cause: CloseCause::Local,
                        code: Some(code),
                    },
                    None if event.code() == ABNORMAL_CLOSURE || !event.was_clean() => SocketClose {
                        cause: CloseCause::Lost,
                        code: None,
                    },
                    None => SocketClose {
                        cause: CloseCause::Remote,
                        code: Some(event.code()),
                    },
                });
            }
        });
        socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        Self {
            socket,
            shared,
            _on_open: on_open,
            _on_message: on_message,
            _on_close: on_close,
        }
    }
}

impl Drop for JsSocket {
    fn drop(&mut self) {
        // Détacher AVANT de lâcher les écouteurs : JavaScript ne doit plus les rappeler.
        self.socket.set_onopen(None);
        self.socket.set_onmessage(None);
        self.socket.set_onclose(None);
        if self.shared.closed.get().is_none() {
            let _ = self.socket.close();
        }
    }
}

#[async_trait(?Send)]
impl Socket for JsSocket {
    fn state(&self) -> SocketState {
        self.shared.state.get()
    }

    fn send(&self, message: SocketMessage) -> Result<(), SocketError> {
        if self.shared.state.get() != SocketState::Open {
            return Err(SocketError::Closed);
        }
        match message {
            SocketMessage::Text(text) => self.socket.send_with_str(&text),
            SocketMessage::Binary(bytes) => self.socket.send_with_u8_array(&bytes),
        }
        .map_err(|_| SocketError::Closed)
    }

    async fn receive(&self) -> SocketEvent {
        match self.shared.incoming.next().await {
            Some(event) => event,
            None => SocketEvent::Closed(self.shared.closed.get().unwrap_or(SocketClose {
                cause: CloseCause::Lost,
                code: None,
            })),
        }
    }

    fn close(&self, code: u16) {
        if self.shared.state.get() != SocketState::Open {
            return;
        }
        self.shared.state.set(SocketState::Closing);
        self.shared.closing_with.set(Some(code));
        // Un navigateur n'accepte que 1000 et 3000–4999 : tout autre code
        // lève, et la socket se ferme alors sans code.
        if self.socket.close_with_code(code).is_err() {
            let _ = self.socket.close();
        }
    }
}
