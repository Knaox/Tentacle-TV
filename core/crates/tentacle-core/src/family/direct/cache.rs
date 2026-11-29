//! La dernière composition de chaque famille que l'appareil a lue — pour que
//! « Qui regarde ? » s'ouvre HORS LIGNE, et pour offrir « Rejoindre la famille
//! de X » à un compte de l'appareil qui n'en fait pas encore partie.
//!
//! Clé NOUVELLE `tentacle_direct_family` (stockage de l'app, aucun secret) :
//! `{ v: 1, families: { "<serveur>:<propriétaire>": <document> } }`.
//! ⚠️ Ce nom traverse le stockage : il ne se renomme jamais.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::document::{DIRECT_FAMILY_VERSION, FamilyDocument, read_family};
use crate::accounts::direct::account_key;
use crate::context::CoreContext;
use crate::door::Refusal;

pub const DIRECT_FAMILY_CACHE_KEY: &str = "tentacle_direct_family";

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct FamilyCache {
    pub v: u32,
    pub families: BTreeMap<String, FamilyDocument>,
}

fn key_of(document: &FamilyDocument) -> String {
    account_key(&document.server_id, &document.owner.user_id)
}

impl FamilyCache {
    /// La famille d'un serveur où ce compte figure.
    pub fn family_of(&self, server_id: &str, user_id: &str) -> Option<&FamilyDocument> {
        let wanted = account_key(server_id, "");
        self.families
            .iter()
            .filter(|(key, _)| key.starts_with(&wanted))
            .map(|(_, document)| document)
            .find(|document| document.kind_of(user_id).is_some())
    }

    /// Les familles d'un serveur.
    pub fn of_server(&self, server_id: &str) -> Vec<&FamilyDocument> {
        let wanted = account_key(server_id, "");
        self.families
            .iter()
            .filter(|(key, _)| key.starts_with(&wanted))
            .map(|(_, document)| document)
            .collect()
    }

    /// Retient une composition, sauf si l'appareil en a déjà une plus récente.
    pub fn keep(&mut self, document: &FamilyDocument) {
        let key = key_of(document);
        let older = self
            .families
            .get(&key)
            .is_some_and(|known| known.revision > document.revision);
        if !older {
            self.families.insert(key, document.clone());
        }
    }

    /// Oublie la famille de ce propriétaire (dissoute, ou quittée).
    pub fn forget(&mut self, server_id: &str, owner_id: &str) {
        self.families.remove(&account_key(server_id, owner_id));
    }
}

/// Lecture tolérante : absent, illisible, autre version → vide.
pub fn read_cache(raw: Option<&str>) -> FamilyCache {
    let Some(value) = raw.and_then(|text| serde_json::from_str::<Value>(text).ok()) else {
        return FamilyCache::default();
    };
    if value.get("v").and_then(Value::as_u64) != Some(u64::from(DIRECT_FAMILY_VERSION)) {
        return FamilyCache::default();
    }
    let mut cache = FamilyCache {
        v: DIRECT_FAMILY_VERSION,
        families: BTreeMap::new(),
    };
    for entry in value.get("families").and_then(Value::as_object).into_iter().flatten() {
        if let Some(document) = read_family(Some(entry.1)) {
            cache.keep(&document);
        }
    }
    cache
}

pub async fn load_cache(context: &CoreContext) -> Result<FamilyCache, Refusal> {
    let raw = context
        .services
        .store
        .get(DIRECT_FAMILY_CACHE_KEY)
        .await
        .map_err(|error| Refusal(error.code()))?;
    Ok(read_cache(raw.as_deref()))
}

pub async fn save_cache(context: &CoreContext, cache: &FamilyCache) -> Result<(), Refusal> {
    let mut cache = cache.clone();
    cache.v = DIRECT_FAMILY_VERSION;
    context
        .services
        .store
        .set_json(DIRECT_FAMILY_CACHE_KEY, &cache)
        .await
        .map_err(|error| Refusal(error.code()))
}
