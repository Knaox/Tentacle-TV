//! Le FIL DU CŒUR — le cœur est mono-fil : il vit sur un fil à lui, et tout
//! lui arrive par une file de commandes.
//!
//! Les trois fonctions de la porte, pour un hôte écrit en Rust : `start`,
//! `dispatch`, `subscribe` — et ce qui les défait ou les range : `unsubscribe`,
//! `serve_host` (`listeners`). L'habit C (`ffi`) et l'habit Android (`android`)
//! ne font que les appeler. Une instance par processus : un second `start`
//! (rechargement du JavaScript d'une app React Native) garde le cœur en place.

use std::rc::{Rc, Weak};
use std::sync::{Mutex, OnceLock, mpsc};

use tentacle_core::Core;
use tentacle_core::door::{Event, Intent};
use tentacle_core::host::bridge::{HostEvent, HostIntent};
use tentacle_core::host::{Host, HostResult, Spawner};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::clock::{LocalSpawner, SystemClock, TokioSleeper};
use crate::datagram::UdpProbe;
use crate::entropy::SystemEntropy;
use crate::http::ReqwestTransport;
use crate::listeners::{Listeners, Role};
use crate::socket::ReqwestSockets;

pub use crate::listeners::ListenerId;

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

/// Une intention en route vers le fil du cœur.
struct Command {
    intent: String,
    reply: ReplyGuard,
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

/// Qui écoute le cœur, et qui sert la plateforme. Le registre vit pour le
/// processus, comme le cœur : s'abonner avant `start` ne perd rien.
pub(crate) static LISTENERS: Listeners = Listeners::new();

static COMMANDS: OnceLock<UnboundedSender<Command>> = OnceLock::new();
/// Un seul démarrage à la fois : deux appels concurrents ne créent pas deux cœurs.
static STARTING: Mutex<()> = Mutex::new(());

/// CE QUE CE BINAIRE PORTE, lisible dans le fichier livré sans le lancer : le cœur y est, et la connexion directe à Jellyfin
/// est compilée ou non. Lu par `core/tools/engine-check.mjs`, en CI, dans le paquet d'une app — où les noms des fonctions
/// ont disparu.
const BUILD_MARK: &str = if tentacle_core::session::BUILT_WITH_JELLYFIN_DIRECT {
    "tentacle-engine:jellyfin-direct=on;"
} else {
    "tentacle-engine:jellyfin-direct=off;"
};

/// Démarre le cœur sur son fil. Déjà démarré : rien ne change, c'est un succès.
pub fn start(config_json: &str) -> Result<(), StartFailure> {
    // Sans cet usage, l'éditeur de liens retirerait la marque.
    std::hint::black_box(BUILD_MARK);
    let _starting = STARTING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if COMMANDS.get().is_some() {
        return Ok(());
    }
    let (commands, inbox) = unbounded_channel();
    let (ready, started) = mpsc::channel();
    let config = config_json.to_owned();
    std::thread::Builder::new()
        .name("tentacle-core".to_owned())
        // Les vues composées portent de grands états : les 2 Mo d'office se remplissaient. De l'adressage, pas de la mémoire.
        .stack_size(8 * 1024 * 1024)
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
    let _ = commands.send(Command {
        intent: intent_json.to_owned(),
        reply: ReplyGuard(Some(Box::new(reply))),
    });
}

/// Abonne `listener` aux évènements, jusqu'à `unsubscribe`. Il les reçoit sur
/// le fil du cœur : il recopie et rend la main.
pub fn subscribe(listener: impl Fn(&str) + Send + 'static) -> ListenerId {
    LISTENERS.add(Role::Events, None, Box::new(listener))
}

/// Confie à `service` les demandes du cœur à la plateforme (`host/request`) :
/// il les reçoit SEUL, et répond à chacune par l'intention `host/response`. Un
/// service à la fois : celui d'avant est ôté avant le retour. Sans service, ces
/// demandes vont à tous les abonnés (une app dont le JavaScript y répond).
pub fn serve_host(service: impl Fn(&str) + Send + 'static) -> ListenerId {
    LISTENERS.add(Role::HostRequests, None, Box::new(service))
}

/// Ôte un abonné ou un service. Au retour il n'est pas en cours d'appel et ne
/// sera plus appelé ; depuis l'écouteur lui-même, l'appel en cours est le
/// dernier. Ne pas appeler en tenant un verrou que l'écouteur attend.
pub fn unsubscribe(id: ListenerId) {
    LISTENERS.remove(id);
}

/// Le seul abonné du cœur : il répartit chaque évènement.
fn relay(core: &Weak<Core>, event: &Event) {
    let request = match event {
        Event::Host(HostEvent::Request { id, .. }) => Some(*id),
        _ => None,
    };
    let heard = !LISTENERS.is_empty()
        && serde_json::to_string(event).is_ok_and(|json| match request {
            Some(_) => LISTENERS.request(&json),
            None => LISTENERS.tell(&json),
        });
    // Une demande que personne n'entend : le refus tout de suite, pas après dix secondes.
    if let (false, Some(id), Some(core)) = (heard, request, core.upgrade()) {
        let result = HostResult::Failed {
            code: "unavailable".to_owned(),
        };
        tokio::task::spawn_local(async move {
            let _ = core.ask(Intent::Host(HostIntent::Response { id, result })).await;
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
            // Les services de la plateforme se demandent par la porte : au service natif
            // (`serve_host`), sinon au JavaScript.
            bridge: None,
            datagrams: UdpProbe::offered(),
            // Le pli scellé de la connexion rapide.
            sealing: Some(Rc::new(crate::sealing::RingSealedBox::default())),
            // Les titres gardés, sur un fil à eux (Android, bureau) ; iOS les confie à son système.
            puller: Some(Rc::new(crate::pull::ReqwestPuller::default())),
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
        let relayed = Rc::downgrade(&core);
        core.subscribe_typed(move |event| relay(&relayed, event));
        let _ = ready.send(Ok(()));
        while let Some(Command { intent, reply }) = inbox.recv().await {
            let core = core.clone();
            // Chaque intention est une tâche : un appel réseau lent n'en retient aucune autre.
            tokio::task::spawn_local(async move {
                let json = core.dispatch(&intent).await;
                reply.answer(&json);
            });
        }
    });
}
