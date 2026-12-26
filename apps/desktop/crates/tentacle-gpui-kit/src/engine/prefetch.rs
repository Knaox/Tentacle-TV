//! Demander d'AVANCE, sans vue : la réponse entre dans le cache des réponses (`cache.rs`), et la page
//! qui la demandera par `Resource::cached` (même clé, même type) la trouve PRÊTE — elle se montre
//! dans l'image du clic au lieu d'attendre le réseau (la règle de l'instantané, D-7).
//!
//! À employer là où le geste suivant est PROBABLE et la demande légère : la fiche d'une carte
//! SURVOLÉE depuis un instant, la page d'un onglet survolé. Jamais une rafale (une page entière de
//! cartes) : un survol tenu, une demande. Une demande déjà en vol ou une réponse encore fraîche :
//! rien ne part. La page ouverte avant la réponse attend CETTE demande (`flight.rs`), elle n'en refait pas une.
use std::future::Future;
use std::time::Duration;

use gpui::App;
use tentacle_client::{Client, Refused};

use super::cache::{self, QueryKey, Standing};
use super::{flight, policy};

/// Demande d'avance ce que la page suivante demandera sous `key` (au type `T` que sa `Resource`
/// relira). Une réponse encore fraîche est déjà là : rien ne part. Un refus ne laisse rien.
pub fn prefetch<T: Clone + 'static, Fut>(
    cx: &mut App,
    key: QueryKey,
    fresh: Duration,
    ask: impl FnOnce(Client) -> Fut + 'static,
) where
    Fut: Future<Output = Result<T, Refused>> + 'static,
{
    prefetch_then(cx, key, fresh, ask, |_: &T, _| {});
}

/// `prefetch`, puis `then` avec la réponse, ou tout de suite avec celle qui était déjà là : ses images à
/// préparer. Rien, si la demande est déjà en vol.
pub fn prefetch_then<T: Clone + 'static, Fut>(
    cx: &mut App,
    key: QueryKey,
    _: Duration,
    ask: impl FnOnce(Client) -> Fut + 'static,
    then: impl FnOnce(&T, &mut App) + 'static,
) where
    Fut: Future<Output = Result<T, Refused>> + 'static,
{
    if !super::is_installed(cx) || flight::flying::<T>(&key) {
        return;
    }
    let fresh = policy::fresh(&key);
    if let Some((value, _)) = cache::read::<T>(&key).filter(|(_, age)| *age <= fresh) {
        return then(&value, cx);
    }
    let asked = flight::join(cx, &key, ask);
    cx.spawn(async move |cx| {
        if let (Ok(value), Standing::Good) = asked.await {
            cx.update(|cx| then(&value, cx));
        }
    })
    .detach();
}

/// La même demande que celle préparée sous cette clé — en vol, elle est rejointe ; arrivée, sa réponse sert
/// une fois si elle est encore fraîche ; sinon elle part. Pour une vue qui compose elle-même ce
/// qu'elle garde (une grille et ses pages) : la réponse ne reste pas au cache.
pub fn shared<T: Clone + 'static, Fut>(
    cx: &mut App,
    key: QueryKey,
    _: Duration,
    ask: impl FnOnce(Client) -> Fut + 'static,
) -> impl Future<Output = Result<T, Refused>> + 'static
where
    Fut: Future<Output = Result<T, Refused>> + 'static,
{
    let fresh = policy::fresh(&key);
    let ready = cache::read::<T>(&key).filter(|(_, age)| *age <= fresh);
    let asked = match ready {
        Some((value, _)) => Err(value),
        None => Ok(flight::join(cx, &key, ask)),
    };
    async move {
        let answer = match asked {
            Ok(flight) => flight.await.0,
            Err(value) => Ok(value),
        };
        cache::take(&key);
        answer
    }
}
