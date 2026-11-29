//! Ce que le serveur Tentacle de la session DÉCLARE savoir faire
//! (`context.capabilities`) — le pendant de `useServerCapabilities` : lu une
//! fois dans son `GET /api/config`, relu à chaque changement de session.
//!
//! - rien tant que la configuration n'a pas répondu (`settled` faux) : une
//!   fonction récente n'apparaît qu'une fois prouvée, jamais montrée puis
//!   retirée ;
//! - en direct, il n'y a pas de serveur : la liste est vide, et c'est un fait
//!   (`settled` vrai).
//!
//! ```ignore
//! if context.capabilities.server_has("reco.trending") { … }   // faux tant que ce n'est pas prouvé
//! let who = context.capabilities.provider_of(&FEATURE, context);
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::Value;

use super::features::{Feature, FeatureState, Situation, provider_of, registry, state_of};
use super::resolve::resolve_server_capabilities;
use super::{CapabilitiesEvent, FeaturesView};
use crate::context::CoreContext;
use crate::door::Event;
use crate::session::{Provider, SessionMode};

#[derive(Default)]
struct Inner {
    server: RefCell<Vec<&'static str>>,
    /// La configuration a répondu, ou échoué : l'absence d'une clé est un fait.
    settled: Cell<bool>,
    /// La configuration a RÉPONDU : la liste vient du serveur, pas d'un échec.
    known: Cell<bool>,
    /// Le numéro de la relecture en cours : une réponse en retard est ignorée.
    generation: Cell<u32>,
}

#[derive(Clone, Default)]
pub struct CapabilitiesState(Rc<Inner>);

impl CapabilitiesState {
    /// Le serveur déclare-t-il `capability` ? `false` tant que ce n'est pas
    /// prouvé — et toujours en direct.
    pub fn server_has(&self, capability: &str) -> bool {
        self.0.server.borrow().contains(&capability)
    }

    /// Les capacités déclarées par le serveur, dans SON ordre.
    pub fn server(&self) -> Vec<&'static str> {
        self.0.server.borrow().clone()
    }

    pub fn settled(&self) -> bool {
        self.0.settled.get()
    }

    pub fn known(&self) -> bool {
        self.0.known.get()
    }

    /// Qui rend `feature` pour la session en cours.
    pub fn provider_of(&self, feature: &Feature, context: &CoreContext) -> Option<Provider> {
        let server = self.server();
        provider_of(feature, &situation(context, &server))
    }

    /// L'état de toutes les fonctions du cœur, pour la session en cours.
    pub fn features(&self, context: &CoreContext) -> FeaturesView {
        let server = self.server();
        let situation = situation(context, &server);
        FeaturesView {
            settled: self.settled(),
            features: registry()
                .into_iter()
                .map(|feature| state_of(feature, &situation))
                .collect::<Vec<FeatureState>>(),
        }
    }

    fn set(&self, server: Vec<&'static str>, settled: bool, known: bool) {
        *self.0.server.borrow_mut() = server;
        self.0.settled.set(settled);
        self.0.known.set(known);
    }
}

fn situation<'a>(context: &CoreContext, server: &'a [&'static str]) -> Situation<'a> {
    Situation {
        mode: context.session.mode(),
        server_capabilities: server,
    }
}

/// La session vient de changer : ce que le serveur déclare est à relire.
/// En direct (ou sans session), le fait est immédiat ; avec un serveur, sa
/// configuration est demandée en tâche de fond.
pub fn session_changed(context: &CoreContext) {
    let state = &context.capabilities;
    let generation = state.0.generation.get().wrapping_add(1);
    state.0.generation.set(generation);
    if context.session.mode() != Some(SessionMode::Server) {
        state.set(Vec::new(), true, false);
        announce(context);
        return;
    }
    state.set(Vec::new(), false, false);
    let background = context.clone();
    context.tasks.spawn(async move {
        let answer = refresh(&background, generation).await;
        if answer {
            announce(&background);
        }
    });
}

/// Relit `GET /api/config`. Rend faux si une relecture plus récente est partie
/// entre-temps (sa réponse à elle fera foi).
async fn refresh(context: &CoreContext, generation: u32) -> bool {
    let config = match context.tentacle() {
        Ok(server) => server.get::<Value>("/api/config").await.ok(),
        Err(_) => None,
    };
    let state = &context.capabilities;
    if state.0.generation.get() != generation {
        return false;
    }
    // Les adresses de Jellyfin qu'il publie : la route vers Jellyfin s'en décide.
    crate::session::route::config_read(context, config.as_ref());
    match config {
        Some(config) => state.set(resolve_server_capabilities(&config), true, true),
        // Échec : aucune capacité, et c'est établi — rien n'est deviné.
        None => state.set(Vec::new(), true, false),
    }
    true
}

/// `capabilities/refresh` — relit la configuration du serveur maintenant.
pub async fn refresh_now(context: &CoreContext) -> FeaturesView {
    let state = &context.capabilities;
    if context.session.mode() == Some(SessionMode::Server) {
        let generation = state.0.generation.get().wrapping_add(1);
        state.0.generation.set(generation);
        if refresh(context, generation).await {
            announce(context);
        }
    }
    state.features(context)
}

fn announce(context: &CoreContext) {
    let view = context.capabilities.features(context);
    context
        .events
        .emit(&Event::Capabilities(CapabilitiesEvent::Changed(view)));
}
