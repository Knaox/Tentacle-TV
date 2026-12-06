//! LA BIBLIOTHÈQUE d'un titre gardé (retours du 05/12, demande 3) — portage de `setLibrary`
//! (`snapshot.ts`, offline-core), que le portage de la photo avait laissé : `item_meta.library_id`
//! restait vide, et la préférence de pistes PAR BIBLIOTHÈQUE ne pouvait pas s'appliquer à un titre
//! gardé. Le `CollectionFolder` de premier niveau (le dernier en remontant `Ancestors`) : c'est lui
//! qui porte les préférences. Les titres gardés avant ce correctif la reçoivent à la reprise des
//! photos (une requête chacun, en ligne, en tâche de fond).

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::offline::engine::meta::{LibraryRef, set_library};
use crate::offline::runtime::local::with_base;

/// La bibliothèque d'après `Ancestors` (du parent à la racine) ; `None` : aucune.
pub fn library_of(ancestors: &Value) -> Option<LibraryRef> {
    let text = |value: &Value, key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    ancestors
        .as_array()?
        .iter()
        .rev()
        .filter(|ancestor| ancestor.get("Type").and_then(Value::as_str) == Some("CollectionFolder"))
        .find_map(|folder| {
            Some(LibraryRef {
                id: text(folder, "Id")?,
                name: text(folder, "Name"),
                collection_type: text(folder, "CollectionType"),
            })
        })
}

/// Demande la bibliothèque du titre et la range ; vrai si elle l'est.
pub async fn keep_library(context: &CoreContext, jellyfin: &JellyfinClient, user_id: &str, item_id: &str) -> bool {
    let request = JellyfinRequest::get(format!("/Items/{item_id}/Ancestors")).query("userId", user_id);
    let Some(library) = jellyfin
        .fetch::<Value>(request)
        .await
        .ok()
        .as_ref()
        .and_then(library_of)
    else {
        return false;
    };
    with_base(context, |opened| {
        set_library(opened.engine.db(), item_id, &library).map_err(|_| Refusal("offline_store"))
    })
    .is_ok()
}

/// Les titres gardés par ce compte dont la bibliothèque manque.
pub fn without_library(context: &CoreContext, user_id: &str) -> Vec<String> {
    with_base(context, |opened| {
        let mut statement = opened
            .engine
            .db()
            .prepare(
                "SELECT DISTINCT m.item_id FROM item_meta m
                 JOIN files f ON f.item_id = m.item_id AND f.status IN ('complete','downloading','queued','paused')
                 JOIN claims c ON c.file_id = f.id AND c.jellyfin_user_id = ?1
                 WHERE m.library_id IS NULL OR m.library_id = ''",
            )
            .map_err(|_| Refusal("offline_store"))?;
        let rows = statement
            .query_map(rusqlite::params![user_id], |row| row.get(0))
            .map_err(|_| Refusal("offline_store"))?;
        Ok(rows.filter_map(Result::ok).collect())
    })
    .unwrap_or_default()
}
