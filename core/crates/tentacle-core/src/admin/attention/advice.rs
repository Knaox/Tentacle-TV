//! Les réglages de Jellyfin que Tentacle conseille — UNE règle, lue par le
//! tableau de bord (l'entrée « Jellyfin ») ET par l'assistant d'installation
//! (écran « Réglages conseillés » d'un Jellyfin déjà configuré). Portage de
//! `packages/shared/src/adminAttention/jellyfinAdvice.ts` (parité :
//! `core/parity/admin/jellyfinAdvice.cases.json`).
//!
//! L'assistant ne propose que ce qui se règle d'un geste sûr, avec les MÊMES
//! gestes que l'administration ; ce que l'administrateur a réglé AUTREMENT
//! (une autre langue) est montré, jamais coché d'office.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::SEGMENTS_CHECK;

/// L'annonce des ajouts conseillée, en secondes (`LIBRARY_UPDATE_DELAY_TARGET`).
pub const LIBRARY_UPDATE_DELAY_TARGET: u32 = 5;

/// Les gestes de l'administration qui RÈGLENT un réglage sans risque.
pub const ADVICE_ACTIONS: [&str; 5] = [
    "setMetadataLanguage",
    "enableTrickplay",
    "enableRealtimeMonitor",
    "enableHevcEncoding",
    "shortenLibraryUpdateDelay",
];

/// L'ordre de l'écran : ce qui se voit le plus dans Tentacle d'abord.
const ORDER: [&str; 6] = [
    "segmentsProvider",
    "metadataLanguage",
    "trickplay",
    "realtimeMonitor",
    "libraryUpdateDelay",
    "hevcEncoding",
];

/// À faire, et pas seulement facultatif ; les passages ont leur entrée à eux.
pub fn is_jellyfin_todo(id: &str, level: &str, state: &str) -> bool {
    level != "optional" && id != SEGMENTS_CHECK && state == "todo"
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminSetupLibrary")]
pub struct SetupLibrary {
    pub name: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminSetupPlugin")]
pub struct SetupPlugin {
    pub name: String,
    pub state: String,
}

/// Un réglage de Jellyfin (`SetupCheck`), réduit à ce que la règle lit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminSetupCheck")]
pub struct SetupCheck {
    pub id: String,
    pub level: String,
    pub state: String,
    #[serde(default)]
    pub libraries: Option<Vec<SetupLibrary>>,
    #[serde(default)]
    pub current: Option<String>,
    #[serde(default)]
    pub plugins: Option<Vec<SetupPlugin>>,
    #[serde(default)]
    pub action: Option<String>,
}

/// La langue et le pays proposés (ceux du navigateur).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AdminAdviceLocale")]
pub struct AdviceLocale {
    pub language: String,
    pub country: String,
}

impl AdviceLocale {
    /// « fr · FR ».
    pub fn value(&self) -> String {
        format!("{} · {}", self.language, self.country)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JellyfinAdvice {
    pub id: String,
    /// Une action de l'administration, ou `segmentPlugins` (la pose des greffons).
    pub gesture: String,
    /// La valeur en place, en code (« en · US », « off ») ; `null` : rien de réglé.
    pub current: Option<String>,
    /// Ce que Tentacle conseille ; `null` : pas une valeur (greffons).
    pub recommended: Option<String>,
    /// Coché d'office : le réglage manque. Réglé autrement : jamais.
    pub preselected: bool,
    /// Les bibliothèques à activer, ou les greffons à poser.
    pub targets: Vec<String>,
}

fn advice(check: &SetupCheck, gesture: &str, current: Option<String>, recommended: Option<String>) -> JellyfinAdvice {
    JellyfinAdvice {
        id: check.id.clone(),
        gesture: gesture.to_owned(),
        current,
        recommended,
        preselected: true,
        targets: Vec::new(),
    }
}

fn advice_for(check: &SetupCheck, locale: &AdviceLocale) -> Option<JellyfinAdvice> {
    let todo = is_jellyfin_todo(&check.id, &check.level, &check.state);
    if check.id == SEGMENTS_CHECK {
        if check.state != "todo" {
            return None;
        }
        let targets = check
            .plugins
            .iter()
            .flatten()
            .filter(|plugin| plugin.state != "active" && plugin.state != "restart")
            .map(|plugin| plugin.name.clone())
            .collect();
        return Some(JellyfinAdvice {
            targets,
            ..advice(check, "segmentPlugins", None, None)
        });
    }
    if check.id == "metadataLanguage" {
        let recommended = locale.value();
        // Réglée, et autrement : on le dit, sans la cocher.
        if let Some(current) = check
            .current
            .as_ref()
            .filter(|current| check.state == "done" && **current != recommended)
        {
            return Some(JellyfinAdvice {
                preselected: false,
                ..advice(check, "setMetadataLanguage", Some(current.clone()), Some(recommended))
            });
        }
        return todo.then(|| advice(check, "setMetadataLanguage", check.current.clone(), Some(recommended)));
    }
    let action = check
        .action
        .as_deref()
        .filter(|action| ADVICE_ACTIONS.contains(action))?;
    if !todo {
        return None;
    }
    let targets = check
        .libraries
        .iter()
        .flatten()
        .filter(|library| !library.enabled)
        .map(|library| library.name.clone())
        .collect();
    // L'annonce des ajouts se dit en secondes (« 30 s » → « 5 s »), pas en marche / arrêt.
    let (current, recommended) = if check.id == "libraryUpdateDelay" {
        (check.current.clone(), format!("{LIBRARY_UPDATE_DELAY_TARGET} s"))
    } else {
        (
            Some(check.current.clone().unwrap_or_else(|| "off".to_owned())),
            "on".to_owned(),
        )
    };
    Some(JellyfinAdvice {
        targets,
        ..advice(check, action, current, Some(recommended))
    })
}

/// Les réglages conseillés d'un Jellyfin déjà configuré, dans l'ordre de l'écran.
pub fn jellyfin_advice(checks: &[SetupCheck], locale: &AdviceLocale) -> Vec<JellyfinAdvice> {
    ORDER
        .iter()
        .filter_map(|id| checks.iter().find(|check| check.id == *id))
        .filter_map(|check| advice_for(check, locale))
        .collect()
}
