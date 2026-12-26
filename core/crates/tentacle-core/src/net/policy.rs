//! La POLITIQUE RÉSEAU du cœur (`context.net`) — ce que toute requête
//! consulte avant de partir et dit quand elle échoue. Portage de
//! `net/requestPolicy.ts` (api-client) : mêmes défauts, mêmes leviers.
//!
//! - le délai par tentative, relu à CHAQUE tentative ;
//! - « l'app se SAIT hors ligne » : une échelle de reprises s'arrête net ;
//! - la langue de l'interface (`Accept-Language`) ;
//! - deux guets, pour les domaines qui décident de la panne et de l'accès :
//!   une tentative en échec réseau (`on_suspect`), et une réponse refusée
//!   par le serveur Tentacle (`on_refused` : base en migration, compte bloqué).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::coalesce::Coalescer;
use super::throttle::Throttle;
use crate::host::HttpResponse;

/// 30 s : la borne historique des vrais blocages. Le bureau pousse 12 s.
pub const DEFAULT_REQUEST_TIMEOUT_MS: u32 = 30_000;

/// À qui la requête était adressée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upstream {
    /// Un Jellyfin joint en direct.
    Jellyfin,
    /// Le serveur Tentacle : ses routes `/api/*`, proxy `/api/jellyfin` compris.
    Tentacle,
}

/// Une réponse qui n'est pas un succès, montrée aux guets AVANT que
/// l'appelant n'en reçoive le refus.
pub struct RefusedResponse<'a> {
    pub upstream: Upstream,
    /// Le chemin demandé, sans l'adresse du serveur ni ses paramètres.
    pub path: &'a str,
    pub response: &'a HttpResponse,
}

type SuspectListener = Rc<dyn Fn()>;
type RefusedListener = Rc<dyn Fn(&RefusedResponse<'_>) -> bool>;

#[derive(Clone)]
pub struct NetPolicy {
    inner: Rc<Inner>,
}

struct Inner {
    timeout_ms: Cell<u32>,
    offline: Cell<bool>,
    /// Le mode hors ligne MANUEL : RIEN ne part (I-11, `silence.rs`).
    silenced: Cell<bool>,
    /// Les requêtes et sockets retenues depuis le démarrage (le relevé de banc).
    held: Cell<u64>,
    language: RefCell<Option<String>>,
    suspect: RefCell<Vec<SuspectListener>>,
    refused: RefCell<Vec<RefusedListener>>,
    /// Les lectures identiques en vol, mises en commun (`coalesce.rs`).
    coalescer: Coalescer,
    /// La limite du serveur Tentacle, quand il l'a dite atteinte (`throttle.rs`).
    throttle: Throttle,
}

impl Default for NetPolicy {
    fn default() -> Self {
        Self {
            inner: Rc::new(Inner {
                timeout_ms: Cell::new(DEFAULT_REQUEST_TIMEOUT_MS),
                offline: Cell::new(false),
                silenced: Cell::new(false),
                held: Cell::new(0),
                language: RefCell::new(None),
                suspect: RefCell::default(),
                refused: RefCell::default(),
                coalescer: Coalescer::default(),
                throttle: Throttle::default(),
            }),
        }
    }
}

impl NetPolicy {
    /// Les lectures en vol mises en commun (`send_with_plan` y passe).
    pub(crate) fn coalescer(&self) -> &Coalescer {
        &self.inner.coalescer
    }

    pub(crate) fn throttle(&self) -> &Throttle {
        &self.inner.throttle
    }

    /// Le délai d'une tentative (`requestTimeoutMs`).
    pub fn request_timeout_ms(&self) -> u32 {
        self.inner.timeout_ms.get()
    }

    pub fn set_request_timeout_ms(&self, timeout_ms: u32) {
        self.inner.timeout_ms.set(timeout_ms.max(1));
    }

    /// L'app se SAIT hors ligne (état confirmé, pas un soupçon) : aucune
    /// reprise ne retarde l'échec qui libère l'écran (`isOfflineHinted`).
    pub fn is_offline(&self) -> bool {
        self.inner.offline.get()
    }

    pub fn set_offline(&self, offline: bool) {
        self.inner.offline.set(offline);
    }

    /// Le mode hors ligne MANUEL : le transport de l'hôte ne laisse plus RIEN partir — ni requête,
    /// ni socket, sonde comprise (I-11). Posé par le sondeur (`connectivity::monitor`).
    pub fn is_silenced(&self) -> bool {
        self.inner.silenced.get()
    }

    pub fn set_silenced(&self, silenced: bool) {
        self.inner.silenced.set(silenced);
    }

    /// Combien de requêtes et de sockets le silence a retenues (le relevé « rien ne part »).
    pub fn held_count(&self) -> u64 {
        self.inner.held.get()
    }

    pub(crate) fn count_held(&self) {
        self.inner.held.set(self.inner.held.get().saturating_add(1));
    }

    /// La langue de l'interface : Jellyfin 12 y nomme pistes et libellés.
    pub fn language(&self) -> Option<String> {
        self.inner.language.borrow().clone()
    }

    pub fn set_language(&self, language: Option<String>) {
        *self.inner.language.borrow_mut() = language.filter(|value| !value.is_empty());
    }

    /// Guette chaque tentative en échec réseau ou hors délai — dès la
    /// première, sans attendre la fin de l'échelle (`reportNetworkSuspect`).
    pub fn on_suspect(&self, listener: impl Fn() + 'static) {
        self.inner.suspect.borrow_mut().push(Rc::new(listener));
    }

    /// Guette les réponses refusées. Le guet rend `true` s'il a RECONNU un
    /// état du serveur (base en migration) : la requête ne se rejoue alors
    /// pas — l'écran d'attente prend le relais.
    pub fn on_refused(&self, listener: impl Fn(&RefusedResponse<'_>) -> bool + 'static) {
        self.inner.refused.borrow_mut().push(Rc::new(listener));
    }

    pub(crate) fn report_suspect(&self) {
        let listeners: Vec<SuspectListener> = self.inner.suspect.borrow().clone();
        for listener in listeners {
            listener();
        }
    }

    /// Montre une réponse refusée à tous les guets ; vrai si l'un l'a reconnue.
    pub(crate) fn report_refused(&self, refused: &RefusedResponse<'_>) -> bool {
        let listeners: Vec<RefusedListener> = self.inner.refused.borrow().clone();
        let mut recognized = false;
        for listener in listeners {
            recognized |= listener(refused);
        }
        recognized
    }
}
