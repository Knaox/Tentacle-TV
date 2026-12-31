//! La PORTE ÉTROITE — les trois seules choses qu'un hôte fait avec le cœur :
//!
//! 1. le DÉMARRER (`Core::start`) ;
//! 2. lui envoyer une INTENTION et recevoir sa RÉPONSE (`Core::dispatch`) ;
//! 3. s'ABONNER à ses évènements (`Core::subscribe`).
//!
//! Des messages JSON dans les deux sens (`message`), rien d'autre ne traverse.
//! Chaque hôte (module natif de React Native, WebAssembly, appel direct) n'est
//! qu'un habit de ces trois fonctions : il ne change pas quand une fonction
//! s'ajoute au cœur. La porte ne fait qu'AIGUILLER vers le domaine demandé :
//! aucune règle ici.

mod message;

pub use message::{Answer, Event, Intent, Refusal, Reply, StartConfig};

use crate::context::CoreContext;
use crate::host::{Host, bridge};
use crate::storage::{Storage, StorageLocation};
use crate::{
    accounts, admin, capabilities, discovery, extensions, family, freshness, library, octave, offline, playback, probe,
    session, setup, watch_together,
};

/// Pourquoi le cœur n'a pas démarré.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    /// La configuration donnée par l'hôte est illisible.
    InvalidConfig,
    /// La base locale n'a pas pu s'ouvrir.
    Storage,
}

impl StartError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidConfig => "invalid_config",
            Self::Storage => "storage_open",
        }
    }
}

/// Ce que les domaines branchent UNE fois, au démarrage : leurs abonnements
/// aux guets du cœur. Une ligne par domaine qui en a besoin.
fn boot(context: &CoreContext) {
    session::boot(context);
    freshness::stale::boot(context);
    accounts::access::held::boot(context);
    crate::community::push_sync::boot(context);
    crate::watch_together::around::boot(context);
}

/// Le cœur démarré. Mono-fil : il vit sur le fil qui l'a créé.
pub struct Core {
    context: CoreContext,
}

impl Core {
    /// Démarre le cœur d'après la configuration de l'hôte (JSON de `StartConfig`).
    pub fn start(config_json: &str, host: Host) -> Result<Self, StartError> {
        let config: StartConfig = serde_json::from_str(config_json).map_err(|_| StartError::InvalidConfig)?;
        let location = match (config.database_path, config.database_vfs) {
            (None, _) => StorageLocation::Memory,
            (Some(path), None) => StorageLocation::File(path),
            (Some(path), Some(vfs)) => StorageLocation::Vfs { vfs, path },
        };
        let storage = Storage::open(&location, host.clock.now_ms()).map_err(|_| StartError::Storage)?;
        Ok(Self::start_with(host, storage))
    }

    /// Démarre le cœur sur une base déjà ouverte par l'hôte — le web Dioxus,
    /// qui la rouvre depuis l'instantané qu'il garde (`Storage::restore`).
    pub fn start_with(host: Host, storage: Storage) -> Self {
        let context = CoreContext::new(host, storage);
        boot(&context);
        Self { context }
    }

    /// Le contexte du cœur — pour un hôte écrit en Rust, et pour les tests.
    pub fn context(&self) -> &CoreContext {
        &self.context
    }

    /// Une intention (JSON de `Intent`) → sa réponse (JSON de `Reply`).
    /// Ne rend jamais d'erreur : une intention illisible est un refus.
    pub async fn dispatch(&self, intent_json: &str) -> String {
        let Ok(intent) = serde_json::from_str::<Intent>(intent_json) else {
            return Reply::refused("invalid_intent").to_json();
        };
        // Sans réseau, une page d'Octave déjà vue s'ouvre dans son dernier état connu.
        if let Some(reply) = freshness::pages::offline(&self.context, intent_json) {
            return reply;
        }
        match self.ask(intent).await {
            Ok(answer) => {
                let reply = Reply::Ok(Box::new(answer)).to_json();
                freshness::launch::keep(&self.context, intent_json, &reply);
                freshness::pages::keep(&self.context, intent_json, &reply);
                reply
            }
            Err(Refusal(code)) => Reply::refused(code).to_json(),
        }
    }

    /// Abonne un écouteur : il reçoit chaque évènement (JSON de `Event`).
    pub fn subscribe(&self, listener: impl Fn(&str) + 'static) {
        self.context.events.subscribe(listener);
    }

    /// La porte TYPÉE, pour un hôte écrit en Rust dans le même processus (la
    /// façade `tentacle-client` de l'interface Dioxus) : la même intention, le
    /// même aiguillage que `dispatch`, sans passer par le JSON.
    pub async fn ask(&self, intent: Intent) -> Result<Answer, Refusal> {
        // Un geste abouti dit ce qu'il périme : aucun client n'en tient la liste.
        let changed = freshness::stale::before(&intent);
        let answer = self.route(intent).await?;
        if let Some(about) = changed {
            freshness::stale::after(&self.context, about);
        }
        Ok(answer)
    }

    /// Abonne un écouteur TYPÉ : il reçoit chaque évènement, sans JSON.
    pub fn subscribe_typed(&self, listener: impl Fn(&Event) + 'static) {
        self.context.events.subscribe_typed(listener);
    }

    /// L'aiguillage : une ligne par domaine, et rien d'autre.
    async fn route(&self, intent: Intent) -> Result<Answer, Refusal> {
        let context = &self.context;
        Ok(match intent {
            Intent::Capabilities(intent) => {
                Answer::Capabilities(Box::pin(capabilities::handle(context, intent)).await?)
            }
            Intent::Session(intent) => Answer::Session(Box::pin(session::handle(context, intent)).await?),
            Intent::Library(intent) => Answer::Library(Box::pin(library::handle(context, intent)).await?),
            Intent::Playback(intent) => Answer::Playback(Box::pin(playback::handle(context, intent)).await?),
            #[cfg(not(feature = "without-offline"))]
            Intent::Offline(intent) => Answer::Offline(Box::pin(offline::handle(context, intent)).await?),
            Intent::Accounts(intent) => Answer::Accounts(Box::pin(accounts::handle(context, intent)).await?),
            Intent::Family(intent) => Answer::Family(Box::pin(family::handle(context, intent)).await?),
            Intent::Discovery(intent) => Answer::Discovery(Box::pin(discovery::handle(context, intent)).await?),
            Intent::WatchTogether(intent) => {
                Answer::WatchTogether(Box::pin(watch_together::handle(context, intent)).await?)
            }
            Intent::Extensions(intent) => Answer::Extensions(Box::pin(extensions::handle(context, intent)).await?),
            #[cfg(not(feature = "without-octave"))]
            Intent::Octave(intent) => Answer::Octave(Box::pin(octave::handle(context, intent)).await?),
            Intent::Probe(intent) => Answer::Probe(Box::pin(probe::handle(context, intent)).await?),
            Intent::Host(intent) => Answer::Host(Box::pin(bridge::handle(context, intent)).await?),
            Intent::Connect(intent) => Answer::Connect(Box::pin(session::discovery::handle(context, intent)).await?),
            Intent::TvServer(intent) => Answer::TvServer(Box::pin(session::tv::handle(context, intent)).await?),
            Intent::Connectivity(intent) => {
                Answer::Connectivity(Box::pin(crate::connectivity::handle(context, intent)).await?)
            }
            Intent::Community(intent) => Answer::Community(Box::pin(crate::community::handle(context, intent)).await?),
            #[cfg(not(feature = "without-admin"))]
            Intent::Admin(intent) => Answer::Admin(Box::pin(admin::handle(context, intent)).await?),
            #[cfg(not(feature = "without-admin"))]
            Intent::Setup(intent) => Answer::Setup(Box::pin(setup::handle(context, intent)).await?),
            Intent::AppUpdate(intent) => Answer::AppUpdate(Box::pin(crate::app_update::handle(context, intent)).await?),
            Intent::Rapid(intent) => Answer::Rapid(Box::pin(crate::session::rapid::handle(context, intent)).await?),
            Intent::Freshness(intent) => Answer::Freshness(freshness::handle(context, intent)?),
            Intent::Text(intent) => Answer::Text(crate::text::door::handle(intent)),
            Intent::Appearance(intent) => {
                Answer::Appearance(Box::pin(crate::appearance::handle(context, intent)).await?)
            }
        })
    }
}

#[cfg(test)]
mod tests;
