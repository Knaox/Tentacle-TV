//! Le CONTEXTE du cœur — ce que tous les domaines partagent : l'hôte (réseau,
//! horloge), la minuterie, les tâches de fond, la base locale, et la voix du
//! cœur (ses évènements).
//!
//! Un domaine ne reçoit que lui. Ce qui doit être commun à plusieurs domaines
//! (la session en cours, les fournisseurs) s'ajoute ICI, par l'axe du socle —
//! jamais par un état global. Ce qu'UN domaine garde pour lui d'une intention
//! à la suivante a sa case (`state.rs`), sans rien déclarer ici.
//!
//! Le contexte est une POIGNÉE : le recopier (`clone`) ne recopie rien, tous
//! les exemplaires désignent le même cœur. C'est ce qu'emporte une tâche de
//! fond :
//!
//! ```ignore
//! let context = context.clone();
//! context.tasks.spawn(async move {
//!     context.timers.wait(5_000).await;
//!     context.events.emit(&Event::Library(…));
//! });
//! ```

use std::cell::RefCell;
use std::rc::Rc;

use crate::capabilities::CapabilitiesState;
use crate::door::Event;
use crate::host::bridge::{DoorBridge, door_bridge};
use crate::host::{Host, HostBridge, HostServices, Random, Tasks, Timers};
use crate::net::NetPolicy;
use crate::session::SessionState;
use crate::state::StateSlots;
use crate::storage::Storage;

type Listener = Rc<dyn Fn(&str)>;
type TypedListener = Rc<dyn Fn(&Event)>;

/// Les abonnés aux évènements du cœur : en JSON (la porte), ou TYPÉS (un hôte
/// écrit en Rust, dans le même processus — la façade de l'interface Dioxus).
#[derive(Clone, Default)]
pub struct EventBus {
    listeners: Rc<RefCell<Vec<Listener>>>,
    typed: Rc<RefCell<Vec<TypedListener>>>,
    /// Les guets du cœur lui-même (la fraîcheur) : prévenus d'abord, et ce n'est pas une app qui écoute.
    watches: Rc<RefCell<Vec<TypedListener>>>,
}

impl EventBus {
    pub fn subscribe(&self, listener: impl Fn(&str) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(listener));
    }

    /// Abonne un écouteur qui reçoit l'évènement lui-même, sans JSON.
    pub fn subscribe_typed(&self, listener: impl Fn(&Event) + 'static) {
        self.typed.borrow_mut().push(Rc::new(listener));
    }

    /// Pose un guet du cœur sur ses propres évènements.
    pub(crate) fn watch(&self, listener: impl Fn(&Event) + 'static) {
        self.watches.borrow_mut().push(Rc::new(listener));
    }

    /// Vrai si quelqu'un écoute le cœur.
    pub fn has_listeners(&self) -> bool {
        !self.listeners.borrow().is_empty() || !self.typed.borrow().is_empty()
    }

    /// Dit un évènement à tous les abonnés (JSON de `Event`, ou l'évènement).
    pub fn emit(&self, event: &Event) {
        // Copie des listes : un écouteur peut s'abonner pendant qu'on le prévient.
        let watches: Vec<TypedListener> = self.watches.borrow().clone();
        for watch in watches {
            watch(event);
        }
        let typed: Vec<TypedListener> = self.typed.borrow().clone();
        for listener in typed {
            listener(event);
        }
        let listeners: Vec<Listener> = self.listeners.borrow().clone();
        if listeners.is_empty() {
            return;
        }
        let Ok(json) = serde_json::to_string(event) else {
            return;
        };
        for listener in listeners {
            listener(&json);
        }
    }
}

#[derive(Clone)]
pub struct CoreContext {
    pub host: Host,
    pub storage: Storage,
    pub events: EventBus,
    /// Attendre, borner, répéter, annuler — sur l'horloge de l'hôte.
    pub timers: Timers,
    /// Lancer (et arrêter) une tâche de fond.
    pub tasks: Tasks,
    /// Le hasard de l'hôte : identifiants, tirages.
    pub random: Random,
    /// La plateforme : stockage de l'app (clés `tentacle_*`), coffre, identité.
    pub services: HostServices,
    /// La politique réseau : délai, hors-ligne su, langue, guets des pannes.
    pub net: NetPolicy,
    /// La session en cours : au nom de qui, par quels fournisseurs. Les
    /// clients qu'elle donne : `context.jellyfin()?`, `context.tentacle()?`.
    pub session: SessionState,
    /// Ce que le serveur de la session déclare, et qui rend chaque fonction.
    pub capabilities: CapabilitiesState,
    /// L'état des domaines, une case par type : `context.with_state(…)`,
    /// `context.read_state(…)`, `context.state::<T>()` (`state.rs`).
    pub states: StateSlots,
    door_bridge: Rc<DoorBridge>,
}

impl CoreContext {
    pub fn new(mut host: Host, storage: Storage) -> Self {
        // Le mode hors ligne MANUEL ne laisse rien partir (I-11) : le transport et les sockets de
        // l'hôte passent par la politique réseau, qui se tait quand le sondeur le dit (`net::silence`).
        let net = NetPolicy::default();
        host.http = Rc::new(crate::net::SilencedHttp {
            inner: host.http.clone(),
            net: net.clone(),
        });
        host.sockets = Rc::new(crate::net::SilencedSockets {
            inner: host.sockets.clone(),
            net: net.clone(),
        });
        let tasks = Tasks::new(host.spawner.clone());
        let timers = Timers::new(host.clock.clone(), host.sleeper.clone(), tasks.clone());
        let events = EventBus::default();
        let door_bridge = door_bridge(&events, &timers);
        let bridge: Rc<dyn HostBridge> = match &host.bridge {
            Some(bridge) => bridge.clone(),
            None => door_bridge.clone(),
        };
        Self {
            random: Random::new(host.entropy.clone()),
            services: HostServices::new(bridge),
            net,
            session: SessionState::default(),
            capabilities: CapabilitiesState::default(),
            states: StateSlots::default(),
            host,
            storage,
            events,
            timers,
            tasks,
            door_bridge,
        }
    }

    /// Le canal de la porte vers la plateforme (les réponses `host/response`).
    pub(crate) fn door_bridge(&self) -> &DoorBridge {
        &self.door_bridge
    }

    /// L'heure murale de l'hôte (millisecondes UTC).
    pub fn now_ms(&self) -> i64 {
        self.host.clock.now_ms()
    }
}
