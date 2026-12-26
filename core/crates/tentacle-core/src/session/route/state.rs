//! Ce que le routage RETIENT pour la session en cours : la route choisie,
//! les adresses publiées par le serveur, et les tâches qui la revoient.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::{JellyfinRouteKind, JellyfinRouteReason, JellyfinRouteView};
use crate::host::TaskHandle;

struct Inner {
    view: RefCell<JellyfinRouteView>,
    /// Les adresses de Jellyfin publiées par le serveur de la session.
    candidates: RefCell<Vec<String>>,
    /// La configuration du serveur a été lue (ou a échoué) pour cette session.
    configured: Cell<bool>,
    /// Le numéro de la décision en cours : un résultat en retard est ignoré.
    generation: Cell<u32>,
    /// La sonde en cours, ou la prochaine, programmée.
    probe: RefCell<Option<TaskHandle>>,
    /// Combien d'échecs du direct d'affilée (l'attente avant de revoir s'allonge).
    failures: Cell<u32>,
    /// L'app est en arrière-plan : aucune sonde ne part (`rest`).
    asleep: Cell<bool>,
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            view: RefCell::new(JellyfinRouteView::nobody()),
            candidates: RefCell::default(),
            configured: Cell::new(false),
            generation: Cell::new(0),
            probe: RefCell::default(),
            failures: Cell::new(0),
            asleep: Cell::new(false),
        }
    }
}

/// La route vers Jellyfin. Une poignée : la recopier ne recopie rien.
#[derive(Clone, Default)]
pub struct RouteState(Rc<Inner>);

impl RouteState {
    pub fn view(&self) -> JellyfinRouteView {
        self.0.view.borrow().clone()
    }

    /// L'adresse de Jellyfin à joindre EN DIRECT alors qu'un serveur Tentacle
    /// est là (sonde réussie) ; `None` : le relais, ou une session directe.
    pub fn direct_beside_server(&self) -> Option<String> {
        let view = self.0.view.borrow();
        (view.kind == JellyfinRouteKind::Direct && view.reason == JellyfinRouteReason::Reachable)
            .then(|| view.base_url.clone())
            .flatten()
    }

    /// Remplace la vue ; vrai si elle a changé (à dire aux clients).
    pub(super) fn set_view(&self, view: JellyfinRouteView) -> bool {
        let changed = *self.0.view.borrow() != view;
        *self.0.view.borrow_mut() = view;
        changed
    }

    /// Une décision nouvelle commence : rend son numéro, arrête la sonde en cours.
    pub(super) fn next_generation(&self) -> u32 {
        let generation = self.0.generation.get().wrapping_add(1);
        self.0.generation.set(generation);
        self.set_probe(None);
        generation
    }

    pub(super) fn is_current(&self, generation: u32) -> bool {
        self.0.generation.get() == generation
    }

    pub(super) fn set_probe(&self, task: Option<TaskHandle>) {
        if let Some(previous) = self.0.probe.replace(task) {
            previous.cancel();
        }
    }

    /// Une sonde court, ou attend son tour.
    pub(super) fn probing(&self) -> bool {
        self.0.probe.borrow().as_ref().is_some_and(|task| !task.is_finished())
    }

    pub(super) fn candidates(&self) -> Vec<String> {
        self.0.candidates.borrow().clone()
    }

    pub(super) fn configured(&self) -> bool {
        self.0.configured.get()
    }

    /// `None` : rien n'est encore lu pour cette session.
    pub(super) fn set_candidates(&self, candidates: Option<Vec<String>>) {
        self.0.configured.set(candidates.is_some());
        *self.0.candidates.borrow_mut() = candidates.unwrap_or_default();
    }

    pub(super) fn failures(&self) -> u32 {
        self.0.failures.get()
    }

    pub(super) fn set_failures(&self, failures: u32) {
        self.0.failures.set(failures);
    }

    pub(super) fn asleep(&self) -> bool {
        self.0.asleep.get()
    }

    /// Rend l'état d'avant.
    pub(super) fn set_asleep(&self, asleep: bool) -> bool {
        self.0.asleep.replace(asleep)
    }
}
