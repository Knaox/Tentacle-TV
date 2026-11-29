//! Une socket hors de tout `LocalSet`.
//!
//! Le bureau Dioxus porte le moteur sur le fil de l'interface : ses tâches de
//! fond sont lancées par Dioxus, pas par un `LocalSet` de tokio. La tâche
//! d'une socket part donc par le LANCEUR de l'hôte. `tokio::task::spawn_local`
//! y paniquait : le bureau sortait au démarrage dès que le canal du serveur
//! s'ouvrait (défaut R1 de la recette, 14/11).

use std::cell::RefCell;
use std::net::TcpListener;
use std::rc::Rc;

use futures_util::future::{Either, select};
use futures_util::{SinkExt, StreamExt};
use tentacle_core::host::{LocalTask, SocketEvent, SocketMessage, SocketRequest, Spawner};

/// Le lanceur d'un hôte sans `LocalSet` : il garde la tâche, et c'est
/// l'appelant qui la porte — comme Dioxus porte celles du bureau.
#[derive(Default)]
struct Kept(RefCell<Vec<LocalTask>>);

impl Spawner for Kept {
    fn spawn(&self, task: LocalTask) {
        self.0.borrow_mut().push(task);
    }
}

/// Un faux serveur de sockets : il renvoie chaque texte reçu, précédé de « écho : ».
fn echo_sockets() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("port libre");
    let address = listener.local_addr().expect("adresse");
    listener.set_nonblocking(true).expect("écoute non bloquante");
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("un exécuteur pour le faux serveur");
        runtime.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(listener).expect("écoute");
            while let Ok((stream, _)) = listener.accept().await {
                let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else {
                    continue;
                };
                while let Some(Ok(message)) = socket.next().await {
                    if let Ok(text) = message.to_text()
                        && message.is_text()
                        && socket.send(format!("écho : {text}").into()).await.is_err()
                    {
                        break;
                    }
                }
            }
        });
    });
    format!("ws://{address}")
}

#[test]
fn une_socket_s_ouvre_et_echange_hors_de_tout_local_set() {
    let kept = Rc::new(Kept::default());
    let host = tentacle_core_native::host(kept.clone(), None);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("un exécuteur");
    let url = echo_sockets();
    // `block_on` seul : aucun `LocalSet` sur ce fil, comme sous Dioxus.
    let heard = runtime.block_on(async {
        let socket = host
            .sockets
            .connect(SocketRequest::new(url))
            .await
            .expect("la socket s'ouvre");
        let pump = kept
            .0
            .borrow_mut()
            .pop()
            .expect("la tâche de la socket est remise au lanceur de l'hôte");
        socket
            .send(SocketMessage::Text("salut".to_owned()))
            .expect("le texte part");
        // La tâche de la socket portée À CÔTÉ de la lecture, par ce même fil.
        match select(socket.receive(), pump).await {
            Either::Left((event, _)) => Some(event),
            Either::Right(_) => None,
        }
    });
    let heard = heard.expect("la réponse arrive avant la fin de la tâche de la socket");
    assert!(matches!(
        heard,
        SocketEvent::Message(SocketMessage::Text(ref text)) if text == "écho : salut"
    ));
}
