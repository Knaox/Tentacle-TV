//! Demander d'AVANCE, sans vue : la réponse entre dans le cache des réponses (`cache.rs`), et la page
//! qui la demandera par `Resource::cached` (même clé, même type) la trouve PRÊTE — elle se montre
//! dans l'image du clic au lieu d'attendre le réseau (la règle de l'instantané, D-7).
//!
//! À employer là où le geste suivant est PROBABLE et la demande légère : la fiche d'une carte
//! SURVOLÉE depuis un instant, la page d'un onglet survolé. Jamais une rafale (une page entière de
//! cartes) : un survol tenu, une demande. Une demande déjà en vol ou une réponse encore fraîche :
//! rien ne part.
use std::cell::RefCell;
use std::collections::HashSet;
use std::future::Future;
use std::time::Duration;

use gpui::App;
use tentacle_client::{Client, Refused};

use super::cache::{self, QueryKey};

thread_local! {
    /// Les demandes d'avance en vol (une seule par clé).
    static FLYING: RefCell<HashSet<QueryKey>> = RefCell::new(HashSet::new());
}

/// Demande d'avance ce que la page suivante demandera sous `key` (au type `T` que sa `Resource`
/// relira). Une réponse plus jeune que `fresh` est déjà là : rien ne part. Un refus ne laisse rien.
pub fn prefetch<T: Clone + 'static, Fut>(
    cx: &mut App,
    key: QueryKey,
    fresh: Duration,
    ask: impl FnOnce(Client) -> Fut + 'static,
) where
    Fut: Future<Output = Result<T, Refused>> + 'static,
{
    if !super::is_installed(cx)
        || cache::read::<T>(cx, &key).is_some_and(|(_, age)| age <= fresh)
        || !FLYING.with_borrow_mut(|flying| flying.insert(key.clone()))
    {
        return;
    }
    let client = super::client(cx);
    cx.spawn(async move |cx| {
        let answer = ask(client).await;
        cx.update(|cx| {
            if let Ok(value) = answer {
                cache::write(cx, &key, value);
            }
        });
        FLYING.with_borrow_mut(|flying| flying.remove(&key));
    })
    .detach();
}
