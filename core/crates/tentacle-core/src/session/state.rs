//! LA SESSION EN COURS (`context.session`) — au nom de qui le cœur parle, et
//! par quels fournisseurs.
//!
//! Deux modes, une seule forme pour les domaines :
//! - `Direct` : l'app parle à Jellyfin sans intermédiaire, avec le jeton de
//!   l'UTILISATEUR. Le seul fournisseur est Jellyfin.
//! - `Server` : l'app parle au serveur Tentacle, exactement comme
//!   aujourd'hui ; Jellyfin se joint par son proxy (`/api/jellyfin`).
//!
//! ```ignore
//! let jellyfin = context.session.jellyfin()?;          // toujours là, dans les deux modes
//! let server = context.session.tentacle()?;            // refus `no_server` en direct
//! if context.session.has(Provider::TentacleServer) { … }
//! let user_id = context.session.user_id();
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::route::RouteState;
use super::tentacle::{TentacleAccess, TentacleClient, TentacleError};
use crate::context::CoreContext;
use crate::host::TaskHandle;
use crate::jellyfin::{AuthWatch, JellyfinAccess, JellyfinClient, JellyfinError, JellyfinRoute};

/// Qui rend un service au cœur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Provider {
    /// Jellyfin, avec le jeton de l'utilisateur — toujours présent.
    Jellyfin,
    /// Le serveur Tentacle — facultatif.
    Tentacle,
    /// Le cœur lui-même, sur l'appareil (base locale, calcul).
    Local,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SessionMode {
    Direct,
    Server,
}

/// Le compte de la session.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionUser {
    pub id: String,
    pub name: String,
    /// `Policy.IsAdministrator`, quand le serveur l'a dit.
    pub is_admin: bool,
    /// Le compte tel que Jellyfin (ou le serveur) l'a rendu — c'est lui que
    /// porte `tentacle_user`.
    pub raw: Value,
}

impl SessionUser {
    /// Lit un compte d'après le JSON de `tentacle_user` ; `None` sans `Id`.
    pub fn from_json(raw: Value) -> Option<Self> {
        let id = raw.get("Id")?.as_str()?.to_owned();
        if id.is_empty() {
            return None;
        }
        Some(Self {
            id,
            name: raw.get("Name").and_then(Value::as_str).unwrap_or_default().to_owned(),
            is_admin: raw
                .pointer("/Policy/IsAdministrator")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            raw,
        })
    }
}

/// Une session ouverte.
#[derive(Clone, Debug)]
pub struct Session {
    pub mode: SessionMode,
    pub user: SessionUser,
    /// Comment joindre Jellyfin (en direct, ou par le proxy du serveur).
    pub jellyfin: JellyfinAccess,
    /// Comment joindre le serveur Tentacle ; `None` en direct.
    pub server: Option<TentacleAccess>,
    /// L'identifiant du Jellyfin, quand il est connu.
    pub server_id: Option<String>,
}

/// Ce qu'un client voit de la session — JAMAIS le jeton.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SessionView {
    pub mode: SessionMode,
    pub user_id: String,
    pub user_name: String,
    pub is_admin: bool,
    /// L'adresse de Jellyfin (direct) ou du serveur Tentacle (serveur).
    pub server_url: String,
    pub server_id: Option<String>,
    /// Les fournisseurs disponibles, dans l'ordre de préférence.
    pub providers: Vec<Provider>,
}

impl Session {
    pub fn view(&self) -> SessionView {
        SessionView {
            mode: self.mode,
            user_id: self.user.id.clone(),
            user_name: self.user.name.clone(),
            is_admin: self.user.is_admin,
            server_url: match &self.server {
                Some(server) => server.server_url.clone(),
                None => self.jellyfin.base_url.clone(),
            },
            server_id: self.server_id.clone(),
            providers: self.providers(),
        }
    }

    /// Les fournisseurs de cette session : le serveur d'abord quand il est là.
    pub fn providers(&self) -> Vec<Provider> {
        match self.mode {
            SessionMode::Server => vec![Provider::Tentacle, Provider::Jellyfin, Provider::Local],
            SessionMode::Direct => vec![Provider::Jellyfin, Provider::Local],
        }
    }
}

/// Ce que l'hôte dit de sa plateforme hors de toute session.
#[derive(Clone, Debug, Default)]
pub struct SessionSettings {
    /// L'adresse du serveur Tentacle pour un client web (l'origine de la
    /// page) : il n'a pas de `tentacle_server_url`.
    pub web_server_url: Option<String>,
}

#[derive(Default)]
struct Inner {
    current: RefCell<Option<Rc<Session>>>,
    settings: RefCell<SessionSettings>,
    watch: AuthWatch,
    /// La tâche d'une connexion en cours (Quick Connect, jumelage) : une seule.
    pending: RefCell<Option<TaskHandle>>,
    /// La vérification de fond des apps laissées ouvertes (web, bureau).
    keep_alive: RefCell<Option<TaskHandle>>,
    validating: Cell<bool>,
    /// Quand la dernière vérification a commencé (horloge monotone).
    last_validation: Cell<Option<u64>>,
    /// Par où parler à Jellyfin (`route/`).
    route: RouteState,
}

/// La session du cœur. Une poignée : la recopier ne recopie rien.
#[derive(Clone, Default)]
pub struct SessionState(Rc<Inner>);

impl SessionState {
    pub fn current(&self) -> Option<Rc<Session>> {
        self.0.current.borrow().clone()
    }

    pub fn user_id(&self) -> Option<String> {
        self.current().map(|session| session.user.id.clone())
    }

    pub fn mode(&self) -> Option<SessionMode> {
        self.current().map(|session| session.mode)
    }

    /// Ce fournisseur est-il disponible ICI, maintenant ? Sans session,
    /// seul le cœur lui-même l'est.
    pub fn has(&self, provider: Provider) -> bool {
        match self.current() {
            Some(session) => session.providers().contains(&provider),
            None => provider == Provider::Local,
        }
    }

    pub fn settings(&self) -> SessionSettings {
        self.0.settings.borrow().clone()
    }

    pub(crate) fn set_settings(&self, settings: SessionSettings) {
        *self.0.settings.borrow_mut() = settings;
    }

    /// Le guet des 401 de cette session.
    pub fn watch(&self) -> &AuthWatch {
        &self.0.watch
    }

    /// Par où parler à Jellyfin : en direct, ou par le relais du serveur.
    pub fn route(&self) -> &RouteState {
        &self.0.route
    }

    pub(crate) fn set(&self, session: Option<Session>) {
        *self.0.current.borrow_mut() = session.map(Rc::new);
        self.0.watch.settled();
    }

    /// Le compte relu de la session en cours : la session reste la même (ni route, ni capacités à
    /// revoir). Rend sa vue ; `None` si plus personne n'est connecté sous ce compte.
    pub(crate) fn set_user(&self, user: SessionUser) -> Option<SessionView> {
        let current = self.current().filter(|session| session.user.id == user.id)?;
        let next = Rc::new(Session {
            user,
            ..(*current).clone()
        });
        let view = next.view();
        *self.0.current.borrow_mut() = Some(next);
        Some(view)
    }

    /// Remplace la tâche de connexion en cours ; l'ancienne est arrêtée.
    pub(crate) fn set_pending(&self, task: Option<TaskHandle>) {
        if let Some(previous) = self.0.pending.replace(task) {
            previous.cancel();
        }
    }
}

impl SessionState {
    pub(crate) fn set_keep_alive(&self, task: Option<TaskHandle>) {
        if let Some(previous) = self.0.keep_alive.replace(task) {
            previous.cancel();
        }
    }

    pub(crate) fn last_validation(&self) -> Option<u64> {
        self.0.last_validation.get()
    }

    /// Commence une vérification ; faux si une autre court déjà.
    pub(crate) fn begin_validation(&self, now_monotonic_ms: u64) -> bool {
        if self.0.validating.replace(true) {
            return false;
        }
        self.0.last_validation.set(Some(now_monotonic_ms));
        true
    }

    /// La vérification a tranché : le guet des 401 peut redemander.
    pub(crate) fn end_validation(&self) {
        self.0.validating.set(false);
        self.0.watch.settled();
    }
}

/// Les accès de la session, pour les domaines.
impl CoreContext {
    /// Le client Jellyfin de la session — dans les DEUX modes. Avec un
    /// serveur, Jellyfin EN DIRECT dès que la route l'a trouvé joignable
    /// (`route/`), le relais du serveur derrière lui en repli.
    pub fn jellyfin(&self) -> Result<JellyfinClient, JellyfinError> {
        let session = self.session.current().ok_or(JellyfinError::NoSession)?;
        let watch = self.session.watch().clone();
        let direct = (session.mode == SessionMode::Server)
            .then(|| self.session.route().direct_beside_server())
            .flatten();
        let Some(base_url) = direct else {
            return Ok(JellyfinClient::new(self, session.jellyfin.clone(), watch));
        };
        let access = JellyfinAccess {
            base_url,
            route: JellyfinRoute::Direct,
            with_credentials: false,
            ..session.jellyfin.clone()
        };
        Ok(JellyfinClient::new(self, access, watch).with_relay(session.jellyfin.clone()))
    }

    /// Le client du serveur Tentacle ; refus `no_server` en mode direct.
    pub fn tentacle(&self) -> Result<TentacleClient, TentacleError> {
        let session = self.session.current().ok_or(TentacleError::NoSession)?;
        let access = session.server.clone().ok_or(TentacleError::NoServer)?;
        Ok(TentacleClient::new(self, access))
    }
}
