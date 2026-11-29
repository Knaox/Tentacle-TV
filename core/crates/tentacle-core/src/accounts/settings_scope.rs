//! LA PORTÉE AFFICHÉE d'un réglage — « Compte » ou « Cet appareil » selon où il
//! vit VRAIMENT, ici et maintenant (décision de Damien, 13/11 au soir) :
//!
//! - avec un serveur Tentacle, ce que le serveur synchronise → « Compte » ;
//! - sans serveur, ce que Jellyfin garde pour le compte (`DisplayPreferences`) →
//!   « Compte » ; mais si Jellyfin a REFUSÉ de garder ce document, il vit sur
//!   l'appareil (`device_prefs`) → « Cet appareil » ;
//! - ce que seul le serveur sait faire n'existe pas sans lui → rien (l'écran ne
//!   montre pas le réglage) ;
//! - un réglage d'appareil reste « Cet appareil », un réglage d'Octave « Octave seulement ».
//!
//! Le catalogue (`settings_catalog`) dit la portée VOULUE ; ce module dit la portée
//! RÉELLE, d'après le fournisseur que le registre choisit (`account.preferences`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::device_prefs::device_pref;
use super::prefs::{Keeper, keeper};
use super::settings_catalog::{settings_catalog, wide_settings_catalog};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

/// Où vit un réglage « du compte ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backing {
    /// Un document des préférences du compte (serveur, sinon Jellyfin, sinon l'appareil).
    Document(&'static str),
    /// Le compte Jellyfin lui-même (photo, mot de passe) : partout, il suit le compte.
    JellyfinAccount,
    /// La Famille : celle du serveur, ou celle gardée chez Jellyfin (`family::direct`).
    Family,
    /// Seul un serveur Tentacle le sait (appareils jumelés, comptes liés, tendances…).
    ServerOnly,
    /// Le profil de goût des recommandations du SERVEUR (son interrupteur, sa balance,
    /// « Réinitialiser ») : sans serveur, rien ne le lit — le moteur direct de « Pour vous » n'en
    /// tient aucun compte —, la ligne n'existe pas, même sans pastille (D-41 × D-25).
    ServerReco,
}

/// Ce qui porte chaque réglage « du compte » des catalogues. Un réglage absent
/// de cette table et déclaré `account` vaut `ServerOnly` : jamais un faux « Compte ».
pub fn backing_of(id: &str) -> Backing {
    match id {
        "playbackMode" | "skipPassages" | "upNext" | "intros" | "nextAutoPlay" => Backing::Document("playback"),
        "stillWatching" => Backing::Document("still-watching"),
        "interfaceLanguage" | "language" => Backing::Document("language"),
        "heroSource" | "cardDensity" | "homeRows" => Backing::Document("home-layout"),
        "recoPersonalized" | "recoBalance" | "recoReset" => Backing::ServerReco,
        "photo" | "password" => Backing::JellyfinAccount,
        "familyProfiles" | "familyPin" => Backing::Family,
        _ => Backing::ServerOnly,
    }
}

/// La portée affichée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ShownSettingScope")]
pub enum ShownScope {
    Account,
    Device,
    Octave,
}

/// Un réglage : sa portée réelle, ou rien (pas un réglage, ou absent ici).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SettingScope {
    pub scope: Option<ShownScope>,
    /// Faux : ce réglage n'existe pas dans ce mode (ni pastille, ni ligne).
    pub available: bool,
}

/// La situation qui décide, lue une fois.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScopeSituation {
    pub mode: Option<SessionMode>,
    /// Le serveur garde les préférences du compte (`account.preferences` → serveur).
    pub server_keeps: bool,
}

/// Règle PURE : la portée réelle d'un réglage, d'après sa portée voulue (`declared`),
/// ce qui le porte, et si Jellyfin a refusé de garder son document (`declined`).
pub fn shown_scope(
    declared: Option<&str>,
    backing: Backing,
    situation: &ScopeSituation,
    declined: bool,
) -> SettingScope {
    if backing == Backing::ServerReco && situation.mode == Some(SessionMode::Direct) {
        return SettingScope {
            scope: None,
            available: false,
        };
    }
    let shown = |scope| SettingScope {
        scope: Some(scope),
        available: true,
    };
    match declared {
        Some("device") => shown(ShownScope::Device),
        Some("octave") => shown(ShownScope::Octave),
        Some("account") => match (backing, situation.mode) {
            (_, None) => shown(ShownScope::Device),
            (Backing::ServerOnly, Some(SessionMode::Direct)) => SettingScope {
                scope: None,
                available: false,
            },
            (Backing::Document(_), _) if !situation.server_keeps && declined => shown(ShownScope::Device),
            _ => shown(ShownScope::Account),
        },
        _ => SettingScope {
            scope: None,
            available: true,
        },
    }
}

/// La portée voulue de chaque réglage des deux catalogues (web large + mobile).
fn declared_scopes() -> BTreeMap<String, Option<String>> {
    let mut declared = BTreeMap::new();
    for section in &wide_settings_catalog().sections {
        for group in &section.groups {
            for entry in &group.entries {
                declared.insert(entry.id.clone(), entry.scope.clone());
            }
        }
    }
    for (id, control) in &settings_catalog().controls {
        declared.entry(id.clone()).or_insert_with(|| control.scope.clone());
    }
    declared
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SettingScopesIntent {
    /// La portée réelle de chaque réglage des catalogues (`ids` : ceux-là seulement).
    SettingScopes {
        #[serde(default)]
        ids: Option<Vec<String>>,
    },
}

/// `settingScopes` : réglage → portée réelle, ici et maintenant.
pub async fn setting_scopes(
    context: &CoreContext,
    ids: Option<Vec<String>>,
) -> Result<BTreeMap<String, SettingScope>, Refusal> {
    let mode = context.session.current().map(|session| session.mode);
    let situation = ScopeSituation {
        mode,
        server_keeps: mode.is_some() && keeper(context)? == Keeper::Server,
    };
    let declared = declared_scopes();
    let wanted: Vec<String> = ids.unwrap_or_else(|| declared.keys().cloned().collect());
    let mut scopes = BTreeMap::new();
    for id in wanted {
        let Some(scope) = declared.get(&id) else { continue };
        let backing = backing_of(&id);
        let declined = match backing {
            Backing::Document(name) if mode.is_some() && !situation.server_keeps => {
                device_pref(context, name).await?.is_some()
            }
            _ => false,
        };
        scopes.insert(id, shown_scope(scope.as_deref(), backing, &situation, declined));
    }
    Ok(scopes)
}
