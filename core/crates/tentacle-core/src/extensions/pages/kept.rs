//! LES VUES GARDÉES sur l'appareil : la dernière réponse de chaque vue d'extension, et la liste des pages, relues au
//! lancement suivant. Une page déjà vue s'affiche ENTIÈRE tout de suite, puis la réponse fraîche la remplace.
//!
//! Ce qui y entre, le moteur en décide seul :
//! - par SÉANCE (`<serveur>|<compte>`) : un autre compte, un autre serveur n'y lit jamais rien ; la déconnexion efface
//!   ce que la séance avait gardé ;
//! - jamais la page d'administration d'une extension (ses réglages), jamais une vue où l'on a TAPÉ (une recherche),
//!   jamais une réponse lue hors ligne ;
//! - borné : `MAX_BYTES` par vue, `PER_OWNER` vues et `OWNER_BYTES` par séance (les plus anciennes partent), et rien de
//!   plus vieux que `MAX_AGE_MS` ;
//! - ce n'est qu'un cache : une écriture refusée (disque plein) ne se voit pas, une vue d'un format d'avant ne se
//!   relit pas.
//!
//! Aucun jeton n'y va : une vue ne porte que des chemins (`ViewImage.auth`), rendus affichables à chaque lancement.

use std::collections::BTreeMap;

use rusqlite::{OptionalExtension, params};
use serde_json::Value;

use super::registry::PluginViews;
use super::request::ViewClientContext;
use crate::context::CoreContext;
use crate::extensions::views::{ViewDocument, ViewFieldKind, ViewNode, ViewSlot, ViewSlotPlace};
use crate::storage::{DomainMigrations, Migration, Storage, StorageError};

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "extensions",
    migrations: &[Migration {
        version: 1,
        name: "kept_views",
        sql: "CREATE TABLE extensions_kept_views (
                  owner TEXT NOT NULL,
                  key TEXT NOT NULL,
                  plugin TEXT NOT NULL,
                  body TEXT NOT NULL,
                  saved_at INTEGER NOT NULL,
                  PRIMARY KEY (owner, key)
              ) STRICT;",
    }],
};

/// Une vue plus grande n'est pas gardée (un catalogue chargé tient en quelques centaines de Kio).
pub const MAX_BYTES: usize = 1024 * 1024;
/// Ce qu'une séance garde au plus : autant de vues, autant d'octets.
pub const PER_OWNER: i64 = 48;
pub const OWNER_BYTES: i64 = 8 * 1024 * 1024;
/// Au-delà de quatorze jours, la dernière vue connue ne se montre plus.
pub const MAX_AGE_MS: i64 = 14 * 24 * 60 * 60 * 1000;
/// La ligne de la liste des pages (aucune extension n'a un identifiant vide).
const PAGES: &str = "pages";

/// La clé d'une vue : son extension, sa route, la langue de ses mots, son état trié. Une clé vide et une clé absente
/// désignent la même vue.
pub fn key_of(plugin_id: &str, path: &str, state: &BTreeMap<String, String>, client: &ViewClientContext) -> String {
    let marks = if client.marks() { "+" } else { "" };
    let arranged = if client.arranges() { "=" } else { "" };
    let mut key = format!("{plugin_id}\u{1}{path}\u{1}{}{marks}{arranged}", client.lang());
    for (name, value) in state.iter().filter(|(_, value)| !value.is_empty()) {
        key.push('\u{1}');
        key.push_str(name);
        key.push('=');
        key.push_str(value);
    }
    key
}

/// Quelqu'un a-t-il TAPÉ dans cette vue (une recherche, un texte) ? Ce qu'il cherchait ne reste pas sur l'appareil.
fn typed(nodes: &[ViewNode], state: &BTreeMap<String, String>) -> bool {
    nodes.iter().any(|node| match node {
        ViewNode::Section { children, .. } | ViewNode::Columns { children, .. } => typed(children, state),
        ViewNode::Filters { sections, .. } => sections.iter().flat_map(|section| &section.fields).any(|field| {
            matches!(field.kind, ViewFieldKind::Search | ViewFieldKind::Text)
                && state.get(&field.key).is_some_and(|value| !value.is_empty())
        }),
        _ => false,
    })
}

/// Cette route est-elle celle d'une page d'administration de l'extension, ou l'une de ses sous-pages ?
fn is_admin(plugin: &PluginViews, path: &str) -> bool {
    let mut admin = plugin.pages.iter().filter(|page| page.admin);
    admin.any(|page| {
        path.strip_prefix(page.view.as_str())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// La vue de cette route se garde-t-elle ? `state` : celui de la demande.
pub fn admitted(plugin: &PluginViews, path: &str, state: &BTreeMap<String, String>, view: &ViewDocument) -> bool {
    let searches = |slot: &ViewSlot| slot.place == ViewSlotPlace::Search && slot.view == path;
    !is_admin(plugin, path)
        && !plugin.meta.slots.iter().any(searches)
        && !typed(&view.body, state)
        && !typed(&view.body, &view.state)
}

fn read(storage: &Storage, owner: &str, key: &str, now: i64) -> Result<Option<String>, StorageError> {
    storage.run(|db| {
        db.query_row(
            "SELECT body FROM extensions_kept_views WHERE owner = ?1 AND key = ?2 AND saved_at >= ?3",
            params![owner, key, now.saturating_sub(MAX_AGE_MS)],
            |row| row.get(0),
        )
        .optional()
    })
}

fn write(storage: &Storage, owner: &str, key: &str, plugin: &str, body: &str, now: i64) -> Result<bool, StorageError> {
    if body.len() > MAX_BYTES {
        return Ok(false);
    }
    storage.transaction(|db| {
        db.execute(
            "INSERT INTO extensions_kept_views (owner, key, plugin, body, saved_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (owner, key) DO UPDATE SET body = excluded.body, saved_at = excluded.saved_at",
            params![owner, key, plugin, body, now],
        )?;
        // Les plus récentes d'abord : ce qui dépasse le nombre ou le poids part, et tout ce qui a passé l'âge.
        db.execute(
            "DELETE FROM extensions_kept_views WHERE owner = ?1 AND key IN (
                 SELECT key FROM (
                     SELECT key, ROW_NUMBER() OVER recent AS place, SUM(LENGTH(body)) OVER recent AS weight
                     FROM extensions_kept_views WHERE owner = ?1
                     WINDOW recent AS (ORDER BY saved_at DESC, key ROWS UNBOUNDED PRECEDING)
                 ) WHERE place > ?2 OR weight > ?3)",
            params![owner, PER_OWNER, OWNER_BYTES],
        )?;
        db.execute(
            "DELETE FROM extensions_kept_views WHERE saved_at < ?1",
            params![now.saturating_sub(MAX_AGE_MS)],
        )?;
        Ok(true)
    })
}

/// La séance se ferme : ce qu'elle avait gardé part avec elle.
pub fn forget(storage: &Storage, owner: &str) -> Result<(), StorageError> {
    storage.run(|db| {
        db.execute("DELETE FROM extensions_kept_views WHERE owner = ?1", params![owner])
            .map(|_| ())
    })
}

/// L'identité de la séance en cours, si elle passe par un serveur Tentacle (la seule qui ait des extensions).
pub fn owner(context: &CoreContext) -> Option<String> {
    let session = context.session.current()?;
    session.server.as_ref()?;
    let view = session.view();
    Some(crate::session::launch_mirror::owner(&view.server_url, &view.user_id))
}

/// La dernière vue connue sous cette clé, pour la séance en cours.
pub fn view(context: &CoreContext, key: &str) -> Option<ViewDocument> {
    let owner = owner(context)?;
    let body = read(&context.storage, &owner, key, context.now_ms()).ok().flatten()?;
    serde_json::from_str(&body).ok()
}

/// Garde une vue lue pour `owner` (la séance qui l'a DEMANDÉE). Rien ne se dit d'un refus : ce n'est qu'un cache.
pub fn keep_view(context: &CoreContext, owner: &str, key: &str, plugin_id: &str, body: &str) {
    keep(context, owner, key, plugin_id, body);
}

fn keep(context: &CoreContext, asked_by: &str, key: &str, plugin_id: &str, body: &str) {
    // Une réponse arrivée après un changement de compte, ou hors ligne (celle de l'appareil) : jamais.
    if owner(context).as_deref() != Some(asked_by) || crate::connectivity::offline_now(context) {
        return;
    }
    if write(&context.storage, asked_by, key, plugin_id, body, context.now_ms()).is_err() {
        log::debug!("vue d'extension non gardée");
    }
}

/// Cette vue n'est plus servie à ce compte (refusée, disparue) : elle ne se montrera plus.
pub fn drop_view(context: &CoreContext, key: &str) {
    let Some(owner) = owner(context) else { return };
    let _ = context.storage.run(|db| {
        db.execute(
            "DELETE FROM extensions_kept_views WHERE owner = ?1 AND key = ?2",
            params![owner, key],
        )
    });
}

/// Ce que le registre lit d'une extension, rien d'autre.
fn page_facts(active: &Value) -> Value {
    let facts = |plugin: &Value| {
        let fields = ["pluginId", "name", "navItems", "views", "tab"];
        let kept = fields
            .iter()
            .filter_map(|name| Some(((*name).to_owned(), plugin.get(name)?.clone())));
        Value::Object(kept.collect())
    };
    Value::Array(active.as_array().into_iter().flatten().map(facts).collect())
}

/// Garde la liste des extensions telle que le serveur l'a dite ; les vues de celles qui n'y sont plus partent.
pub fn keep_pages(context: &CoreContext, active: &Value, plugins: &[PluginViews]) {
    let Some(owner) = owner(context) else { return };
    keep(context, &owner, PAGES, "", &page_facts(active).to_string());
    let known: Vec<&str> = plugins.iter().map(|plugin| plugin.plugin_id.as_str()).collect();
    let known = serde_json::to_string(&known).unwrap_or_else(|_| "[]".to_owned());
    let _ = context.storage.run(|db| {
        db.execute(
            "DELETE FROM extensions_kept_views WHERE owner = ?1 AND plugin <> ''
                 AND plugin NOT IN (SELECT value FROM json_each(?2))",
            params![owner, known],
        )
    });
}

/// La liste gardée (la réponse brute du serveur).
pub fn pages(context: &CoreContext) -> Option<Value> {
    let owner = owner(context)?;
    let body = read(&context.storage, &owner, PAGES, context.now_ms()).ok().flatten()?;
    serde_json::from_str(&body).ok()
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;
