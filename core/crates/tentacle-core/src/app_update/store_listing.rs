//! LA LISTE DES BOUTIQUES (`updates/store-versions.json`, publique, NON signée) — ce que le
//! Mac App Store et le Microsoft Store SERVENT réellement (le veilleur `store-watch.yml` ne
//! la change qu'une fois la version en ligne). Tant qu'aucun flux signé n'est compilé
//! (décision D7, vague 4G), c'est par elle qu'une installation de BOUTIQUE apprend qu'une
//! nouvelle version l'attend (I-17) — ce que faisait le bureau Electron (`updateCheckers.ts`).
//!
//! Pourquoi sans signature : rien ne se télécharge ni ne s'installe par ce chemin. Le bouton
//! ouvre la fiche de la boutique, à une adresse FIGÉE ici (jamais lue dans le fichier : seul
//! un identifiant App Store de 5 à 12 chiffres y est pris, comme le web) ; le pire qu'un faux
//! fichier obtiendrait est un avis de trop, ou l'écran plein qui envoie à la vraie fiche.
//!
//! Niveau normal, toujours. L'OBLIGATOIRE ne se dit que par le PLANCHER d'un bloc (`minVersion`,
//! 06/12, axe `win-maj`) : la seule façon de le dire à une installation du Microsoft Store, qui
//! n'a pas de flux signé. `desktop.yml` l'y pose (cran store, case `mandatory`, Windows) dès la
//! soumission acceptée ; il ne bloque qu'une fois la boutique SERVANT une version qui le lève (le
//! veilleur change `version` à la mise en ligne) — la règle de toujours (`rule.rs`). Jamais
//! baissé par la CI : une livraison normale suivante le garde. Illisible, il est ignoré.

use std::collections::BTreeMap;

use serde_json::Value;

use super::manifest::{Level, Localized, Manifest, ManifestError, StoreEntry};
use super::rule::FeedReading;
use super::store_origin::mac_app_store_url;
use super::version::Version;

/// La fiche App Store par défaut (achat universel iOS + macOS, `com.tentacle.mobile`).
pub const APP_STORE_ID: &str = "6760205634";
/// La fiche du bureau au Microsoft Store (`.github/scripts/store-live.mjs`).
pub const MS_STORE_PRODUCT_ID: &str = "9NKHL0T84245";

/// Le bloc de la liste et la fiche d'une boutique ; `None` : boutique inconnue.
fn block_and_url(store: &str, listing: &serde_json::Map<String, Value>) -> Option<(&'static str, String)> {
    match store {
        "mac-app-store" => {
            let given = listing
                .get("macAppStore")
                .and_then(|block| block.get("appId"))
                .and_then(Value::as_str)
                .filter(|id| (5..=12).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()));
            let id = given.unwrap_or(APP_STORE_ID);
            Some(("macAppStore", mac_app_store_url(id)))
        }
        "microsoft-store" => Some((
            "microsoftStore",
            format!("ms-windows-store://pdp/?ProductId={MS_STORE_PRODUCT_ID}"),
        )),
        _ => None,
    }
}

fn localized(block: &Value) -> Localized {
    let text = |lang: &str| {
        block
            .pointer(&format!("/notes/{lang}"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    Localized {
        fr: text("fr"),
        en: text("en"),
    }
}

/// Le plancher d'un bloc (`minVersion`) ; absent ou illisible : aucun (l'avis normal reste).
fn floor_of(block: &Value) -> Option<Version> {
    block.get("minVersion").and_then(Value::as_str).and_then(Version::parse)
}

/// La liste → un manifeste de BOUTIQUE seule : la version servie, ses nouveautés, la fiche, le
/// plancher de son bloc ; aucune archive, niveau normal, canal `channel` (celui de l'installation).
pub fn manifest_from_listing(listing: &str, store: &str, channel: &str) -> Result<Manifest, ManifestError> {
    let value: Value = serde_json::from_str(listing).map_err(|_| ManifestError::Unreadable)?;
    let object = value.as_object().ok_or(ManifestError::Unreadable)?;
    let (block_name, url) = block_and_url(store, object).ok_or(ManifestError::BadStore)?;
    let block = object.get(block_name).ok_or(ManifestError::BadStore)?;
    let version = block
        .get("version")
        .and_then(Value::as_str)
        .and_then(Version::parse)
        .ok_or(ManifestError::BadVersion)?;
    let mut stores = BTreeMap::new();
    stores.insert(
        store.to_owned(),
        StoreEntry {
            version: version.clone(),
            url,
            build: 0,
            min_build: 0,
        },
    );
    Ok(Manifest {
        version,
        channel: channel.to_owned(),
        level: Level::Normal,
        min_version: floor_of(block),
        notes: localized(block),
        stores,
        ..Manifest::default()
    })
}

/// Ce que la règle lit d'une liste : `target` = la boutique et le canal de l'installation
/// présentée (`None` : hors boutique — la liste n'y vaut rien).
pub(super) fn listing_reading(listing: &str, target: Option<(String, String)>) -> FeedReading {
    match target.map(|(store, channel)| manifest_from_listing(listing, &store, &channel)) {
        Some(Ok(manifest)) => FeedReading::Verified(Box::new(manifest)),
        Some(Err(error)) => FeedReading::Refused(error.code()),
        None => FeedReading::Refused("listing_not_store"),
    }
}
