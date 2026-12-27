//! L'HÔTE DE DOUBLURES — de quoi éprouver une règle du cœur sans réseau, sans
//! attente et sans hasard : un réseau qui rend ce qu'on lui a posé, une
//! horloge qu'on avance à la main, un exécuteur déterministe.
//!
//! ```ignore
//! let host = TestHost::new();
//! host.http.json(HttpMethod::Get, "/System/Info/Public", 200, r#"{"Id":"abc"}"#);
//! let context = host.context();
//! let info = host.block_on(fetch_public_info(&context, "http://jellyfin.test"));
//! host.advance(30_000);            // le temps passe, les minuteries tombent
//! ```
//!
//! `block_on` mène un futur au bout en faisant PASSER le temps tout seul quand
//! plus rien ne bouge (une échelle de reprises se joue en un instant) ;
//! `spawn` + `advance` + `settle` servent à regarder les états intermédiaires.

mod collation;
mod datagram;
mod executor;
mod http;
mod platform;
mod pull;
mod sealing;
mod sessions;
mod socket;
mod time;

use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use serde_json::Value;

pub use datagram::FakeDatagrams;
pub use executor::TestExecutor;
pub use http::{FakeAnswer, FakeHttp, json_response, path_and_query};
pub use platform::{FakeEntropy, FakePlatform};
pub use pull::FakePuller;
pub use sealing::FakeSealedBox;
pub use sessions::{TEST_JELLYFIN_URL, TEST_SERVER_ID, TEST_SERVER_URL, TEST_TOKEN, TEST_USER_ID, TEST_USER_NAME};
pub use socket::{FakeSocket, FakeSockets};
pub use time::{FakeTime, TEST_EPOCH_MS};

use super::{Clock, Host, HostBridge, TaskHandle};
use crate::context::CoreContext;
use crate::door::Core;

/// Le réveil du futur que `block_on` mène lui-même.
struct MainWaker(AtomicBool);

impl Wake for MainWaker {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// Un cœur démarré sur des doublures (base locale en mémoire).
#[derive(Clone)]
pub struct TestHost {
    pub http: Rc<FakeHttp>,
    pub sockets: Rc<FakeSockets>,
    /// Le stockage de l'app, le coffre et l'identité de l'appareil, en mémoire.
    pub platform: Rc<FakePlatform>,
    pub time: FakeTime,
    /// L'UDP du réseau local : les réponses posées par le test.
    pub datagrams: Rc<FakeDatagrams>,
    /// Le pli scellé : une doublure sans cryptographie (`sealing`).
    pub sealing: Rc<FakeSealedBox>,
    /// Les médias gardés : le moteur ne lui demande rien sans `limits.pulls`.
    pub puller: Rc<FakePuller>,
    executor: TestExecutor,
    core: Rc<Core>,
}

impl Default for TestHost {
    fn default() -> Self {
        Self::new()
    }
}

impl TestHost {
    pub fn new() -> Self {
        Self::build(true)
    }

    /// Un cœur dont les services de plateforme passent PAR LA PORTE, comme
    /// dans une app : rien ne répond tant que le test ne le fait pas
    /// (`core().subscribe`, puis l'intention `host/response`).
    pub fn through_the_door() -> Self {
        Self::build(false)
    }

    fn build(with_platform: bool) -> Self {
        let platform = Rc::new(FakePlatform::default());
        let http = Rc::new(FakeHttp::default());
        let sockets = Rc::new(FakeSockets::default());
        let time = FakeTime::default();
        let executor = TestExecutor::default();
        let datagrams = Rc::new(FakeDatagrams::default());
        let sealing = Rc::new(FakeSealedBox::default());
        let puller = Rc::new(FakePuller::default());
        let host = Host {
            http: http.clone(),
            clock: Rc::new(time.clone()),
            sleeper: Rc::new(time.clone()),
            spawner: Rc::new(executor.clone()),
            sockets: sockets.clone(),
            entropy: Rc::new(FakeEntropy::default()),
            bridge: with_platform.then(|| platform.clone() as Rc<dyn HostBridge>),
            datagrams: Some(datagrams.clone()),
            sealing: Some(sealing.clone()),
            puller: Some(puller.clone()),
        };
        let core = Core::start("{}", host).unwrap_or_else(|error| panic!("le cœur de test ne démarre pas : {error:?}"));
        Self {
            http,
            sockets,
            platform,
            time,
            datagrams,
            sealing,
            puller,
            executor,
            core: Rc::new(core),
        }
    }

    /// Le cœur, pour l'éprouver par sa porte.
    pub fn core(&self) -> Rc<Core> {
        self.core.clone()
    }

    /// Le contexte que reçoivent les domaines (une poignée : il se recopie).
    pub fn context(&self) -> CoreContext {
        self.core.context().clone()
    }

    /// Lance une tâche de fond ; elle n'avance qu'à `settle`, `advance` ou `block_on`.
    pub fn spawn(&self, work: impl Future<Output = ()> + 'static) -> TaskHandle {
        self.core.context().tasks.spawn(work)
    }

    /// Fait avancer tout ce qui peut l'être SANS que le temps passe.
    pub fn settle(&self) {
        self.executor.settle();
    }

    /// Fait passer `ms` millisecondes : chaque minuterie tombe à son heure,
    /// dans l'ordre, et ce qu'elle réveille avance avant la suivante.
    pub fn advance(&self, ms: u64) {
        let target = self.time.elapsed_ms().saturating_add(ms);
        loop {
            self.executor.settle();
            match self.time.next_deadline() {
                Some(deadline) if deadline <= target => self.time.jump_to(deadline),
                _ => break,
            }
        }
        self.time.jump_to(target);
        self.executor.settle();
    }

    /// Mène `work` au bout. Quand plus rien ne bouge, le temps saute à la
    /// prochaine minuterie ; s'il n'y en a pas, le test est BLOQUÉ et s'arrête
    /// (une réponse attendue ne viendra jamais).
    pub fn block_on<T>(&self, work: impl Future<Output = T>) -> T {
        let mut work = pin!(work);
        let woken = Arc::new(MainWaker(AtomicBool::new(true)));
        let waker = Waker::from(woken.clone());
        loop {
            if woken.0.swap(false, Ordering::SeqCst)
                && let Poll::Ready(value) = work.as_mut().poll(&mut Context::from_waker(&waker))
            {
                // Ce que la fin du travail a réveillé (une tâche annulée) finit ici.
                self.executor.settle();
                return value;
            }
            self.executor.settle();
            if woken.0.load(Ordering::SeqCst) {
                continue;
            }
            match self.time.next_deadline() {
                Some(deadline) => self.time.jump_to(deadline),
                None => panic!("test bloqué : plus rien n'avance et aucune minuterie n'attend"),
            }
        }
    }

    /// Une intention par la porte, comme un client : JSON à l'aller, JSON au retour.
    pub fn ask(&self, intent: Value) -> Value {
        let reply = self.block_on(self.core.dispatch(&intent.to_string()));
        let reply: Value =
            serde_json::from_str(&reply).unwrap_or_else(|error| panic!("la réponse n'est pas du JSON : {error}"));
        // Une réponse porte le domaine et le `type` de SON intention : c'est ce qui la type côté client.
        if reply["status"] == "ok" {
            for field in ["domain", "type"] {
                assert_eq!(
                    reply[field], intent[field],
                    "une réponse rangée sous un autre `{field}`"
                );
            }
        }
        reply
    }

    /// Les millisecondes écoulées depuis le début du test.
    pub fn elapsed_ms(&self) -> u64 {
        self.time.elapsed_ms()
    }

    /// L'heure murale du test (millisecondes UTC).
    pub fn now_ms(&self) -> i64 {
        self.time.now_ms()
    }

    /// Le nombre de tâches de fond encore en vie.
    pub fn alive_tasks(&self) -> usize {
        self.executor.alive()
    }
}
