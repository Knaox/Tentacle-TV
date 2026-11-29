//! D-45 (décision de Damien du 23/11) : sans extension de demande active qui
//! déclare `titles` (`extensions::title_gate`), « Pour vous », la une et les
//! rangées reco de l'accueil ne montrent AUCUN titre hors bibliothèque.

use serde_json::Value;

use crate::context::CoreContext;

/// D-45 : la page réduite à la bibliothèque — chaque rangée perd ses titres hors bibliothèque
/// (une rangée vidée disparaît à la lecture), la une hors bibliothèque cède sa place.
pub fn library_only(page: &mut Value) {
    let in_library = |item: &Value| {
        item.get("jellyfinItemId")
            .and_then(Value::as_str)
            .is_some_and(|id| !id.is_empty())
    };
    let mut library_keys: Vec<String> = Vec::new();
    if let Some(rows) = page.get_mut("rows").and_then(Value::as_array_mut) {
        for row in rows.iter_mut() {
            if let Some(items) = row.get_mut("items").and_then(Value::as_array_mut) {
                items.retain(in_library);
                library_keys.extend(
                    items
                        .iter()
                        .filter_map(|item| item.get("key")?.as_str().map(str::to_owned)),
                );
            }
        }
    }
    // La une peut n'être qu'une clé : elle reste si un titre de la bibliothèque la porte.
    let featured_outside = page
        .get("featured")
        .and_then(|featured| featured.get("item"))
        .is_some_and(|item| {
            let known = item
                .get("key")
                .and_then(Value::as_str)
                .is_some_and(|key| library_keys.iter().any(|kept| kept == key));
            item.is_object() && !in_library(item) && !known
        });
    if featured_outside && let Some(fields) = page.as_object_mut() {
        fields.remove("featured");
    }
}

/// Deux demandes menées de front (`Promise.all` à deux), sans tâche de fond.
pub(super) async fn join2<A, B>(a: impl Future<Output = A>, b: impl Future<Output = B>) -> (A, B) {
    let (mut a, mut b) = (std::pin::pin!(a), std::pin::pin!(b));
    let (mut left, mut right) = (None, None);
    std::future::poll_fn(|cx| {
        if left.is_none()
            && let std::task::Poll::Ready(value) = a.as_mut().poll(cx)
        {
            left = Some(value);
        }
        if right.is_none()
            && let std::task::Poll::Ready(value) = b.as_mut().poll(cx)
        {
            right = Some(value);
        }
        match (left.take(), right.take()) {
            (Some(a), Some(b)) => std::task::Poll::Ready((a, b)),
            (l, r) => {
                (left, right) = (l, r);
                std::task::Poll::Pending
            }
        }
    })
    .await
}

/// Une session de profil est ouverte (la marque `tentacle_profile_session`, relue comme le moteur).
pub(super) async fn profile_session(context: &CoreContext) -> bool {
    use crate::offline::rights::{
        OFFLINE_ACCOUNT_SESSION_KEY, OFFLINE_PROFILE_SESSION_KEY, OFFLINE_TOKEN_KEY, OFFLINE_USER_KEY,
        OfflineSessionStorage, is_profile_session_in,
    };
    let store = &context.services.store;
    let Some(profile_session) = store.get(OFFLINE_PROFILE_SESSION_KEY).await.ok().flatten() else {
        return false;
    };
    let storage = OfflineSessionStorage {
        token: store.get(OFFLINE_TOKEN_KEY).await.ok().flatten(),
        user: store.get(OFFLINE_USER_KEY).await.ok().flatten(),
        profile_session: Some(profile_session),
        account_session: store.get(OFFLINE_ACCOUNT_SESSION_KEY).await.ok().flatten(),
    };
    is_profile_session_in(&storage)
}

#[cfg(test)]
#[path = "reco_gate_tests.rs"]
mod tests;
