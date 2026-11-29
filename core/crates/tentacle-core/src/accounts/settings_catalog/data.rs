//! Les TABLES des deux catalogues — des DONNÉES (`mobile.json`, `wide.json`),
//! tirées de `settingsSections.ts`, `settingsControls.ts`,
//! `wideSettingsSections.ts` et `wideSettingsEquivalents.ts`, et tenues à
//! l'identique par le test de parité (le catalogue entier y est comparé).
//!
//! Une entrée nouvelle s'ajoute dans le fichier de données, dans la rubrique
//! dont elle parle ; jamais une ligne en dur dans un écran.
//!
//!   Mobile et web étroit — Compte · Lecture et apparence · TV et appareils ·
//!                          Hors ligne · Notifications · Aide et à propos
//!   Web large et bureau  — REGARDER : Lecture, Langues et sous-titres,
//!                          Téléchargements · INTERFACE : Apparence, Accueil et
//!                          découverte · VOUS : Famille, Compte et sécurité

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::types::{SettingsCatalogSection, SettingsControlSpec, SettingsI18nRef, WideSettingsSection};

/// Le catalogue du mobile et du web étroit, d'un bloc.
#[derive(Clone, Debug, Default, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SettingsCatalog {
    pub sections: Vec<SettingsCatalogSection>,
    /// L'inventaire de chaque réglage sur place (`SETTINGS_CONTROLS`).
    pub controls: BTreeMap<String, SettingsControlSpec>,
    /// La portée des volets d'UNE portée (`SETTINGS_PANE_SCOPES`).
    pub pane_scopes: BTreeMap<String, Option<String>>,
    /// « Réservé au bureau » (`DESKTOP_ONLY_SETTINGS`).
    pub desktop_only: Vec<SettingsI18nRef>,
    /// Les rubriques d'avant la refonte → celle qui a recueilli leurs réglages.
    pub legacy_aliases: BTreeMap<String, String>,
}

/// Le pendant, sur l'écran large, d'une entrée du catalogue du mobile.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum WideEquivalent {
    Wide { wide: String },
    Elsewhere { elsewhere: String },
}

/// Le catalogue du web large et du bureau, d'un bloc.
#[derive(Clone, Debug, Default, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WideSettingsCatalog {
    pub sections: Vec<WideSettingsSection>,
    /// Les anciennes adresses (`/settings/<clé>`) → le chemin d'aujourd'hui.
    pub legacy_paths: BTreeMap<String, String>,
    /// « genre:identifiant » du catalogue du mobile → son pendant ici.
    pub equivalents: BTreeMap<String, WideEquivalent>,
}

/// Le catalogue du mobile. Un fichier de données illisible donnerait un
/// catalogue VIDE, jamais une panique — les tests garantissent qu'il se lit.
pub fn settings_catalog() -> &'static SettingsCatalog {
    static CATALOG: OnceLock<SettingsCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(include_str!("mobile.json")).unwrap_or_default())
}

pub fn wide_settings_catalog() -> &'static WideSettingsCatalog {
    static CATALOG: OnceLock<WideSettingsCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(include_str!("wide.json")).unwrap_or_default())
}
