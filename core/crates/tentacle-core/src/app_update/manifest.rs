//! Le MANIFESTE de mise à jour du bureau, tel que le flux signé le donne — sa LECTURE
//! seulement : la signature de l'enveloppe est vérifiée par la plateforme (ed25519,
//! `tentacle-updater` `envelope.rs`), qui ne remet ici qu'un texte déjà vérifié.
//!
//! ```json
//! { "version": "1.51.0", "build": 1538123, "channel": "stable", "severity": "minor|major|critical",
//!   "minVersion": "1.50.0", "majorSince": "1.50.2", "issuedAt": 1793800000,
//!   "notes": { "fr": "…", "en": "…" }, "reason": { "fr": "…", "en": "…" },
//!   "notesUrl": "https://…", "downloadUrl": "https://…",
//!   "minBuild": 1538123,
//!   "assets": { "macos-arm64": { "url": "https://…", "sha256": "…", "size": 1 } },
//!   "stores": { "mac-app-store": { "version": "1.51.0", "url": "https://apps.apple.com/…" },
//!               "testflight": { "version": "1.50.0", "build": 1538123, "minBuild": 1538123, "url": "https://…" } } }
//! ```
//!
//! COMPATIBILITÉ (figée à la première livraison) : un champ inconnu est ignoré ; un
//! niveau (`severity`) inconnu ou absent se lit NORMAL — un flux de demain ne coupe pas
//! les mises à jour d'une app d'aujourd'hui, et ne la bloque jamais. `build` (additif) n'est
//! lu que sur le canal `dev` (`release.rs`) ; absent ou mal formé : 0, « inconnu ». `minBuild`
//! (additif, L-15, vague 4L) : le PLANCHER DES BUILDS du canal `dev` — à la racine pour les
//! archives, dans l'entrée d'une boutique (TestFlight) pour elle ; absent ou mal formé : 0, aucun.
//! Une app d'avant l'ignore (champ inconnu) : elle n'y lit qu'une mise à jour normale.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::version::Version;

/// Le niveau d'une mise à jour, dans les mots de Damien. Sur le fil du manifeste :
/// `minor`, `major`, `critical` (les mots déjà écrits et testés de la coquille CEF).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum Level {
    #[default]
    Normal,
    Important,
    Mandatory,
}

impl Level {
    /// Le mot du manifeste → le niveau. Inconnu ou absent : normal.
    pub fn from_severity(word: &str) -> Self {
        match word {
            "major" => Self::Important,
            "critical" => Self::Mandatory,
            _ => Self::Normal,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Important => "important",
            Self::Mandatory => "mandatory",
        }
    }
}

/// Pourquoi un manifeste est refusé. Liste FERMÉE : jamais un texte venu du réseau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestError {
    Unreadable,
    BadVersion,
    NoChannel,
    BadFloor,
    MajorAfterVersion,
    BadAsset,
    BadStore,
}

impl ManifestError {
    pub fn code(self) -> &'static str {
        match self {
            Self::Unreadable => "manifest_unreadable",
            Self::BadVersion => "bad_version",
            Self::NoChannel => "no_channel",
            Self::BadFloor => "bad_floor",
            Self::MajorAfterVersion => "major_after_version",
            Self::BadAsset => "bad_asset",
            Self::BadStore => "bad_store",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "appUpdate/")]
pub struct Localized {
    pub fr: String,
    pub en: String,
}

/// Une archive que l'app sait poser elle-même (ou qu'on installe à la main).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub url: String,
    /// Hexadécimal, 64 caractères.
    pub sha256: String,
    /// Octets (0 : inconnu).
    pub size: u64,
}

/// Ce qu'une boutique SERT aujourd'hui : son entrée n'entre au flux qu'une fois la
/// version en ligne chez elle (jamais pendant un examen).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreEntry {
    pub version: Version,
    /// La fiche de l'app dans la boutique.
    pub url: String,
    /// Le numéro de build que la boutique sert (0 : absent). Lu sur le canal `dev` seulement —
    /// TestFlight (`store_origin.rs`) : une boutique a SES builds, jamais celui de l'archive.
    pub build: u64,
    /// Le plancher des builds de CETTE boutique (0 : aucun) : en dessous, la mise à jour est
    /// obligatoire. Canal `dev` seulement — un build livré « obligatoire » à TestFlight.
    pub min_build: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    pub version: Version,
    /// Le numéro de build du paquet (0 : absent). Ne compte que sur le canal `dev`.
    pub build: u64,
    /// « stable », « beta »…
    pub channel: String,
    pub level: Level,
    /// Le plancher : en dessous, la mise à jour est obligatoire.
    pub min_version: Option<Version>,
    /// Le plancher des BUILDS des archives (0 : aucun), canal `dev` seulement : un appareil qui
    /// se remplace lui-même et dont le build est en dessous doit se mettre à jour (`rule.rs`).
    pub min_build: u64,
    /// Dernière importante publiée jusqu'à `version` comprise : un appareil resté avant
    /// elle traverse une importante même si `version` n'est qu'une normale.
    pub major_since: Option<Version>,
    pub notes: Localized,
    /// Obligatoire : pourquoi on ne peut pas continuer.
    pub reason: Localized,
    pub notes_url: String,
    /// La page où prendre l'app à la main (gestionnaire de paquets, dossier protégé).
    pub download_url: String,
    /// Secondes Unix : un manifeste plus ancien que le dernier accepté est refusé.
    pub issued_at: i64,
    /// « macos-arm64 », « macos-x86_64 », « linux-x86_64-appimage », « linux-x86_64-deb »…
    pub assets: BTreeMap<String, Asset>,
    /// « mac-app-store », « microsoft-store » ; « testflight » sur le canal `dev`.
    pub stores: BTreeMap<String, StoreEntry>,
}

fn text(object: &Map<String, Value>, key: &str) -> String {
    object.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn localized(object: &Map<String, Value>, key: &str) -> Localized {
    match object.get(key) {
        // Un seul texte : pour les deux langues.
        Some(Value::String(both)) => Localized {
            fr: both.clone(),
            en: both.clone(),
        },
        Some(Value::Object(per_language)) => Localized {
            fr: text(per_language, "fr"),
            en: text(per_language, "en"),
        },
        _ => Localized::default(),
    }
}

/// L'hôte et le schéma d'une URL « schéma://hôte[:port]/… », sans les crochets d'IPv6.
/// `None` : URL sans hôte, ou avec des identifiants.
fn host_of(url: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return None;
    }
    let host = match authority.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or_default(),
        None => authority.split(':').next().unwrap_or_default(),
    };
    (!host.is_empty()).then_some((scheme, host))
}

pub fn is_loopback_url(url: &str) -> bool {
    matches!(host_of(url), Some((_, "127.0.0.1" | "::1" | "localhost")))
}

/// Une URL acceptable : https, ou http vers la boucle locale (banc seulement).
pub fn acceptable_url(url: &str, allow_loopback_http: bool) -> bool {
    match host_of(url) {
        Some(("https", _)) => true,
        Some(("http", _)) => allow_loopback_http && is_loopback_url(url),
        _ => false,
    }
}

/// La fiche d'une boutique : https, ou le schéma de la boutique elle-même.
pub fn acceptable_store_url(url: &str) -> bool {
    let scheme = url.split_once("://").map(|(scheme, _)| scheme);
    acceptable_url(url, false) || matches!(scheme, Some("macappstore" | "ms-windows-store"))
}

fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn optional_version(object: &Map<String, Value>, key: &str) -> Result<Option<Version>, ManifestError> {
    match text(object, key) {
        empty if empty.is_empty() => Ok(None),
        given => Version::parse(&given).map(Some).ok_or(ManifestError::BadFloor),
    }
}

/// Une page à ouvrir (nouveautés, téléchargement) : une adresse douteuse est OUBLIÉE,
/// elle ne fait pas refuser le flux.
fn page_url(object: &Map<String, Value>, key: &str) -> String {
    Some(text(object, key))
        .filter(|url| acceptable_url(url, true))
        .unwrap_or_default()
}

fn assets_of(object: &Map<String, Value>) -> Result<BTreeMap<String, Asset>, ManifestError> {
    let mut assets = BTreeMap::new();
    if let Some(Value::Object(given)) = object.get("assets") {
        for (key, asset) in given {
            let Some(asset) = asset.as_object() else { continue };
            let entry = Asset {
                url: text(asset, "url"),
                sha256: text(asset, "sha256"),
                size: asset.get("size").and_then(Value::as_u64).unwrap_or(0),
            };
            if entry.url.is_empty() || !is_sha256_hex(&entry.sha256) {
                return Err(ManifestError::BadAsset);
            }
            assets.insert(key.clone(), entry);
        }
    }
    Ok(assets)
}

fn stores_of(object: &Map<String, Value>) -> Result<BTreeMap<String, StoreEntry>, ManifestError> {
    let mut stores = BTreeMap::new();
    if let Some(Value::Object(given)) = object.get("stores") {
        for (key, store) in given {
            let Some(store) = store.as_object() else { continue };
            let version = Version::parse(&text(store, "version")).ok_or(ManifestError::BadStore)?;
            let url = text(store, "url");
            if !acceptable_store_url(&url) {
                return Err(ManifestError::BadStore);
            }
            let build = store.get("build").and_then(Value::as_u64).unwrap_or(0);
            let min_build = store.get("minBuild").and_then(Value::as_u64).unwrap_or(0);
            stores.insert(
                key.clone(),
                StoreEntry {
                    version,
                    url,
                    build,
                    min_build,
                },
            );
        }
    }
    Ok(stores)
}

/// Lit le texte d'un manifeste DÉJÀ vérifié par sa signature.
pub fn parse_manifest(json: &str) -> Result<Manifest, ManifestError> {
    let value: Value = serde_json::from_str(json).map_err(|_| ManifestError::Unreadable)?;
    let object = value.as_object().ok_or(ManifestError::Unreadable)?;
    let version = Version::parse(&text(object, "version")).ok_or(ManifestError::BadVersion)?;
    let channel = text(object, "channel");
    if channel.is_empty() {
        return Err(ManifestError::NoChannel);
    }
    let min_version = optional_version(object, "minVersion")?;
    let major_since = optional_version(object, "majorSince")?;
    if major_since.as_ref().is_some_and(|since| *since > version) {
        return Err(ManifestError::MajorAfterVersion);
    }
    Ok(Manifest {
        version,
        build: object.get("build").and_then(Value::as_u64).unwrap_or(0),
        channel,
        level: Level::from_severity(&text(object, "severity")),
        min_version,
        min_build: object.get("minBuild").and_then(Value::as_u64).unwrap_or(0),
        major_since,
        notes: localized(object, "notes"),
        reason: localized(object, "reason"),
        notes_url: page_url(object, "notesUrl"),
        download_url: page_url(object, "downloadUrl"),
        issued_at: object.get("issuedAt").and_then(Value::as_i64).unwrap_or(0),
        assets: assets_of(object)?,
        stores: stores_of(object)?,
    })
}
