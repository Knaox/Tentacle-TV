//! Des SOCKETS de doublure : le test tient l'autre bout. Il voit ce que le
//! cœur a demandé à l'ouverture et ce qu'il envoie, et joue le serveur
//! (messages, fermeture, refus).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use async_trait::async_trait;

use crate::host::sync::Queue;
use crate::host::{
    CloseCause, Socket, SocketClose, SocketConnector, SocketError, SocketEvent, SocketMessage, SocketRequest,
    SocketState,
};

/// Un serveur joué d'avance : à chaque texte reçu, les textes qu'il renvoie.
type Script = Rc<dyn Fn(&str) -> Vec<String>>;

/// L'autre bout d'une socket ouverte par le cœur.
pub struct FakeSocket {
    /// Ce que le cœur a demandé à l'ouverture (adresse, en-têtes).
    pub request: SocketRequest,
    script: Option<Script>,
    sent: RefCell<Vec<SocketMessage>>,
    incoming: Queue<SocketEvent>,
    state: Cell<SocketState>,
    closed: Cell<Option<SocketClose>>,
}

impl FakeSocket {
    fn new(request: SocketRequest, script: Option<Script>) -> Self {
        Self {
            request,
            script,
            sent: RefCell::new(Vec::new()),
            incoming: Queue::new(),
            state: Cell::new(SocketState::Open),
            closed: Cell::new(None),
        }
    }

    /// Le serveur envoie un message texte.
    pub fn server_sends(&self, text: &str) {
        self.incoming
            .push(SocketEvent::Message(SocketMessage::Text(text.to_owned())));
    }

    /// Le serveur ferme proprement, avec `code`.
    pub fn server_closes(&self, code: u16) {
        self.finish(SocketClose {
            cause: CloseCause::Remote,
            code: Some(code),
        });
    }

    /// La connexion tombe (réseau coupé, serveur arrêté).
    pub fn drops(&self) {
        self.finish(SocketClose {
            cause: CloseCause::Lost,
            code: None,
        });
    }

    /// Les textes que le cœur a envoyés, dans l'ordre.
    pub fn sent_texts(&self) -> Vec<String> {
        self.sent
            .borrow()
            .iter()
            .filter_map(|message| message.as_text().map(str::to_owned))
            .collect()
    }

    /// Oublie ce qui a été envoyé jusqu'ici (pour ne regarder que la suite).
    pub fn clear_sent(&self) {
        self.sent.borrow_mut().clear();
    }

    /// Comment la socket a fini, si elle a fini.
    pub fn closed(&self) -> Option<SocketClose> {
        self.closed.get()
    }

    fn finish(&self, close: SocketClose) {
        if self.closed.get().is_some() {
            return;
        }
        self.closed.set(Some(close));
        self.state.set(SocketState::Closed);
        self.incoming.push(SocketEvent::Closed(close));
        self.incoming.close();
    }
}

#[async_trait(?Send)]
impl Socket for FakeSocket {
    fn state(&self) -> SocketState {
        self.state.get()
    }

    fn send(&self, message: SocketMessage) -> Result<(), SocketError> {
        if self.state.get() != SocketState::Open {
            return Err(SocketError::Closed);
        }
        let replies = match (&self.script, message.as_text()) {
            (Some(script), Some(text)) => script(text),
            _ => Vec::new(),
        };
        self.sent.borrow_mut().push(message);
        for reply in replies {
            self.server_sends(&reply);
        }
        Ok(())
    }

    async fn receive(&self) -> SocketEvent {
        match self.incoming.next().await {
            Some(event) => event,
            // File vidée après la fermeture : la même fin, à chaque lecture.
            None => SocketEvent::Closed(self.closed.get().unwrap_or(SocketClose {
                cause: CloseCause::Lost,
                code: None,
            })),
        }
    }

    fn close(&self, code: u16) {
        self.finish(SocketClose {
            cause: CloseCause::Local,
            code: Some(code),
        });
    }
}

/// Le connecteur de doublure. Par défaut toute ouverture réussit ; le test
/// retrouve chaque socket ouverte dans `opened`.
pub struct FakeSockets {
    opened: RefCell<Vec<Rc<FakeSocket>>>,
    script: RefCell<Option<Script>>,
    refusals: RefCell<VecDeque<SocketError>>,
    attempts: RefCell<Vec<SocketRequest>>,
    sends_headers: Cell<bool>,
}

impl Default for FakeSockets {
    fn default() -> Self {
        Self {
            opened: RefCell::new(Vec::new()),
            script: RefCell::new(None),
            refusals: RefCell::new(VecDeque::new()),
            attempts: RefCell::new(Vec::new()),
            sends_headers: Cell::new(true),
        }
    }
}

impl FakeSockets {
    /// La prochaine ouverture échouera avec `error` (une par appel, dans l'ordre).
    pub fn refuse_next(&self, error: SocketError) {
        self.refusals.borrow_mut().push_back(error);
    }

    /// Joue un serveur d'avance : les sockets ouvertes ENSUITE répondent à
    /// chaque texte reçu par ceux que `script` rend (un `auth` → `auth_ok`).
    pub fn serve(&self, script: impl Fn(&str) -> Vec<String> + 'static) {
        *self.script.borrow_mut() = Some(Rc::new(script));
    }

    /// Joue un navigateur : cet hôte ne pose aucun en-tête à l'ouverture.
    pub fn act_as_browser(&self) {
        self.sends_headers.set(false);
    }

    /// Les sockets ouvertes, dans l'ordre.
    pub fn opened(&self) -> Vec<Rc<FakeSocket>> {
        self.opened.borrow().clone()
    }

    /// La dernière socket ouverte.
    pub fn last(&self) -> Option<Rc<FakeSocket>> {
        self.opened.borrow().last().cloned()
    }

    /// Toutes les ouvertures tentées, réussies ou non.
    pub fn attempts(&self) -> Vec<SocketRequest> {
        self.attempts.borrow().clone()
    }
}

#[async_trait(?Send)]
impl SocketConnector for FakeSockets {
    fn sends_headers(&self) -> bool {
        self.sends_headers.get()
    }

    async fn connect(&self, request: SocketRequest) -> Result<Rc<dyn Socket>, SocketError> {
        self.attempts.borrow_mut().push(request.clone());
        if let Some(error) = self.refusals.borrow_mut().pop_front() {
            return Err(error);
        }
        let socket = Rc::new(FakeSocket::new(request, self.script.borrow().clone()));
        self.opened.borrow_mut().push(socket.clone());
        Ok(socket)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::testing::TestHost;

    #[test]
    fn the_test_plays_the_server_end_of_a_socket() {
        let host = TestHost::new();
        let sockets = host.context().host.sockets.clone();
        host.sockets.refuse_next(SocketError::Refused(401));

        let refused = host.block_on(sockets.connect(SocketRequest::new("wss://serveur.test/socket")));
        assert_eq!(refused.err(), Some(SocketError::Refused(401)));

        let request = SocketRequest::new("wss://serveur.test/socket").header("Authorization", "secret");
        let socket = host.block_on(sockets.connect(request)).expect("la socket s'ouvre");
        let server = host.sockets.last().expect("le test tient l'autre bout");
        assert_eq!(server.request.headers.len(), 1);

        socket.send(SocketMessage::Text("bonjour".to_owned())).unwrap();
        assert_eq!(server.sent_texts(), vec!["bonjour"]);

        server.server_sends("salut");
        server.server_closes(4009);
        let reader = socket.clone();
        let (first, second, third) =
            host.block_on(async move { (reader.receive().await, reader.receive().await, reader.receive().await) });
        assert_eq!(first, SocketEvent::Message(SocketMessage::Text("salut".to_owned())));
        let closed = SocketEvent::Closed(SocketClose {
            cause: CloseCause::Remote,
            code: Some(4009),
        });
        assert_eq!(second, closed);
        assert_eq!(third, closed, "la fin se redit à chaque lecture");
        assert_eq!(socket.state(), SocketState::Closed);
        assert_eq!(
            socket.send(SocketMessage::Text("trop tard".to_owned())),
            Err(SocketError::Closed)
        );
        assert_eq!(host.sockets.attempts().len(), 2);
    }

    #[test]
    fn closing_from_our_side_ends_the_reading() {
        let host = TestHost::new();
        let sockets = host.context().host.sockets.clone();
        let socket = host
            .block_on(sockets.connect(SocketRequest::new("ws://serveur.test")))
            .unwrap();
        socket.close(1000);
        let reader = socket.clone();
        assert_eq!(
            host.block_on(async move { reader.receive().await }),
            SocketEvent::Closed(SocketClose {
                cause: CloseCause::Local,
                code: Some(1000),
            })
        );
        assert_eq!(
            host.sockets.last().unwrap().closed().map(|close| close.cause),
            Some(CloseCause::Local)
        );
    }
}
