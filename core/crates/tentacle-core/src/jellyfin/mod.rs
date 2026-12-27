//! JELLYFIN — ce que tous les domaines partagent pour lui parler : son
//! client authentifié (`client`), l'identité qu'on lui présente (`identity`),
//! ses erreurs (`error`). Les modèles de ses réponses (`models/`) sont à
//! l'axe de la bibliothèque.
//!
//! Un domaine ne bâtit pas un client lui-même : il prend celui de la session
//! en cours, `context.session.jellyfin()?`.

mod api_key;
mod auth_watch;
mod client;
mod error;
mod identity;
pub(crate) use identity::fnv1a_64;
mod js_body;
pub mod models;

pub use api_key::{with_direct_api_key, with_relay_api_key};
pub use auth_watch::AuthWatch;
pub use client::{JellyfinAccess, JellyfinClient, JellyfinRequest, JellyfinRoute};
pub use error::JellyfinError;
pub use identity::{JellyfinIdentity, auth_header, direct_device_id};

pub use crate::net::normalize_base_url;

#[cfg(test)]
mod tests;
