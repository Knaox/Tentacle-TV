//! COMBIEN DE TEMPS une réponse vaut, et ce qui la périme : le tableau du moteur (`tentacle_core::freshness`),
//! lu une fois à la pose du moteur. Une page nomme sa demande (`QueryKey`) ; elle n'en dit ni la durée, ni
//! l'évènement.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use tentacle_client::{Client, FreshnessAnswer, FreshnessEvent, FreshnessIntent, FreshnessView};

use super::cache::{self, QueryKey};

/// Une demande hors du tableau (un essai) : la durée ordinaire d'un écran.
const ORDINARY: Duration = Duration::from_secs(30);
/// Une donnée que l'écran règle, lue ou posée il y a moins que ça, ne se redemande pas (avant le tableau).
const SETTLED: Duration = Duration::from_secs(3);

thread_local! {
    static VIEWS: RefCell<HashMap<&'static str, FreshnessView>> = RefCell::new(HashMap::new());
    static SETTLES: Cell<Duration> = const { Cell::new(SETTLED) };
}

/// Lit le tableau du moteur, D'UN TRAIT : il répond sans rien attendre (comme le miroir du lancement).
pub(super) fn install(client: &Client) {
    let asked = pin!(client.ask(FreshnessIntent::Views));
    if let Poll::Ready(Ok(FreshnessAnswer::Views(table))) = asked.poll(&mut Context::from_waker(Waker::noop())) {
        SETTLES.set(Duration::from_millis(table.settled_ms));
        VIEWS.set(table.views.into_iter().map(|view| (view.name, view)).collect());
    } else {
        log::warn!(target: "engine", "le tableau de fraîcheur n'a pas répondu tout de suite : durées ordinaires");
    }
}

/// Combien de temps la réponse à cette demande sert sans être redemandée.
pub(super) fn fresh(key: &QueryKey) -> Duration {
    VIEWS.with_borrow(|views| {
        views.get(key.view()).map_or_else(
            || {
                log::warn!(target: "engine", "{} n'est pas au tableau de fraîcheur du moteur", key.view());
                ORDINARY
            },
            |view| Duration::from_millis(view.fresh_ms),
        )
    })
}

/// Le même temps, pour une donnée que l'écran RÈGLE (`Resource::remembered`).
pub(super) fn settled() -> Duration {
    SETTLES.get()
}

/// Cette demande dépend-elle de ce qui vient de changer ? PUR.
fn perishes(view: &FreshnessView, event: &FreshnessEvent) -> bool {
    match event {
        FreshnessEvent::Stale { about, titles, .. } => {
            view.about.iter().any(|subject| about.contains(subject)) || (view.titles && titles.is_some())
        }
        // La séance et le hors ligne : `session.rs` et la coquille vident déjà le cache. Un droit : `apply` oublie tout.
        FreshnessEvent::Everything { .. } | FreshnessEvent::Rights => false,
    }
}

/// Le moteur dit ce qui vient de se périmer : les réponses gardées VIEILLISSENT — montrées à la prochaine
/// visite, puis relues. Une page ouverte se relit d'elle-même, sur ses évènements.
pub(super) fn apply(event: &FreshnessEvent) {
    // Un droit changé au bureau : rien de ce qui est gardé ne se remontre, pas même le temps d'une relecture.
    if matches!(event, FreshnessEvent::Rights) {
        return cache::forget_all();
    }
    VIEWS.with_borrow(|views| {
        cache::age(|key| views.get(key.view()).is_some_and(|view| perishes(view, event)));
    });
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
