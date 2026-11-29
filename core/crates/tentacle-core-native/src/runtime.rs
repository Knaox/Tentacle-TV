//! Le FIL DU CŒUR — le cœur est mono-fil : il vit sur un fil à lui, et tout
//! lui arrive par une file de commandes.
//!
//! Les trois fonctions de la porte, pour un hôte écrit en Rust : `start`,
//! `dispatch`, `subscribe`. L'habit C (`ffi`) et l'habit Android (`android`)
//! ne font que les appeler. Une instance par processus : un second `start`
//! (rechargement du JavaScript d'une app React Native) garde le cœur en place.

use std::rc::Rc;
use std::sync::{Mutex, OnceLock, mpsc};

use tentacle_core::Core;
use tentacle_core::host::{Host, Spawner};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::clock::{LocalSpawner, SystemClock, TokioSleeper};
use crate::datagram::UdpProbe;
use crate::entropy::SystemEntropy;
use crate::http::ReqwestTransport;
use crate::socket::ReqwestSockets;

/// Pourquoi le cœur n'a pas démarré — les codes de `tentacle_core_start`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartFailure {
    InvalidConfig = 1,
    Storage = 2,
    Thread = 3,
}

const REFUSED_NOT_STARTED: &str = r#"{"status":"refused","code":"not_started"}"#;
const REFUSED_INTERNAL: &str = r#"{"status":"refused","code":"internal"}"#;

type ReplyFn = Box<dyn FnOnce(&str) + Send>;
type ListenerFn = Box<dyn Fn(&str) + Send>;

enum Command {
    Dispatch { intent: String, reply: ReplyGuard },
    Subscribe { listener: ListenerFn },
}

/// La réponse d'une intention, rendue UNE fois quoi qu'il arrive : si la
/// tâche qui la porte s'arrête sans répondre (panique du cœur), l'appelant
/// reçoit un refus au lieu d'attendre pour toujours.
struct ReplyGuard(Option<ReplyFn>);

impl ReplyGuard {
    fn answer(mut self, json: &str) {
        if let Some(reply) = self.0.take() {
            reply(json);
        }
    }
}

impl Drop for ReplyGuard {
    fn drop(&mut self) {
        if let Some(reply) = self.0.take() {
            reply(REFUSED_INTERNAL);
        }
    }
}

static COMMANDS: OnceLock<UnboundedSender<Command>> = OnceLock::new();
/// Un seul démarrage à la fois : deux appels concurrents ne créent pas deux cœurs.
static STARTING: Mutex<()> = Mutex::new(());

/// Démarre le cœur sur son fil. Déjà démarré : rien ne change, c'est un succès.
pub fn start(config_json: &str) -> Result<(), StartFailure> {
    let _starting = STARTING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if COMMANDS.get().is_some() {
        return Ok(());
    }
    let (commands, inbox) = unbounded_channel();
    let (ready, started) = mpsc::channel();
    let config = config_json.to_owned();
    std::thread::Builder::new()
        .name("tentacle-core".to_owned())
        .spawn(move || run(&config, inbox, &ready))
        .map_err(|_| StartFailure::Thread)?;
    started.recv().map_err(|_| StartFailure::Thread)??;
    COMMANDS.set(commands).map_err(|_| StartFailure::Thread)
}

/// Envoie une intention ; `reply` reçoit la réponse, une fois, sur le fil du cœur.
pub fn dispatch(intent_json: &str, reply: impl FnOnce(&str) + Send + 'static) {
    let Some(commands) = COMMANDS.get() else {
        reply(REFUSED_NOT_STARTED);
        return;
    };
    // Un envoi refusé (fil du cœur arrêté) lâche la garde : l'appelant reçoit un refus.
    let _ = commands.send(Command::Dispatch {
        intent: intent_json.to_owned(),
        reply: ReplyGuard(Some(Box::new(reply))),
    });
}

/// Abonne `listener` aux évènements, pour la vie du processus.
pub fn subscribe(listener: impl Fn(&str) + Send + 'static) {
    if let Some(commands) = COMMANDS.get() {
        let _ = commands.send(Command::Subscribe {
            listener: Box::new(listener),
        });
    }
}

/// Le corps du fil : un exécuteur à un seul fil, le cœur, et la file.
fn run(config: &str, mut inbox: UnboundedReceiver<Command>, ready: &mpsc::Sender<Result<(), StartFailure>>) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() else {
        let _ = ready.send(Err(StartFailure::Thread));
        return;
    };
    let local = tokio::task::LocalSet::new();
    local.block_on(&runtime, async move {
        let spawner: Rc<dyn Spawner> = Rc::new(LocalSpawner);
        let host = Host {
            http: Rc::new(ReqwestTransport::new()),
            clock: Rc::new(SystemClock::new()),
            sleeper: Rc::new(TokioSleeper),
            sockets: Rc::new(ReqwestSockets::new(spawner.clone())),
            spawner,
            entropy: Rc::new(SystemEntropy::new()),
            // Les services de la plateforme se demandent par la porte, au JavaScript.
            bridge: None,
            // L'UDP du réseau local : la découverte de Jellyfin.
            datagrams: Some(Rc::new(UdpProbe)),
            // Le pli scellé de la connexion rapide.
            sealing: Some(Rc::new(crate::sealing::RingSealedBox::default())),
        };
        let core = match Core::start(config, host) {
            Ok(core) => Rc::new(core),
            Err(tentacle_core::StartError::InvalidConfig) => {
                let _ = ready.send(Err(StartFailure::InvalidConfig));
                return;
            }
            Err(tentacle_core::StartError::Storage) => {
                let _ = ready.send(Err(StartFailure::Storage));
                return;
            }
        };
        let _ = ready.send(Ok(()));
        while let Some(command) = inbox.recv().await {
            match command {
                Command::Dispatch { intent, reply } => {
                    let core = core.clone();
                    // Chaque intention est une tâche : un appel réseau lent n'en retient aucune autre.
                    tokio::task::spawn_local(async move {
                        let json = core.dispatch(&intent).await;
                        reply.answer(&json);
                    });
                }
                Command::Subscribe { listener } => core.subscribe(move |event| listener(event)),
            }
        }
    });
}
