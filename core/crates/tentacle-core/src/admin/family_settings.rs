//! ADMIN › FAMILLE — les réglages de la Famille pour TOUT le serveur :
//!
//! - ce que les comptes peuvent faire (fonder une famille, créer des profils
//!   invités, laisser les invités demander des films) : UNE position par
//!   fonction — coupée, comptes permis, tous les comptes — qui réunit
//!   l'interrupteur (`/api/admin/family`) et le défaut des droits de création
//!   (`/api/admin/family/creation`, capacité `family.creationRights`) ;
//! - « Qui regarde ? » à l'ouverture (`/api/admin/family/picker`, capacité
//!   `family.launchPlatforms`) : un interrupteur et les plateformes ;
//! - les profils d'une famille, au plus (`maxProfiles` de `/api/admin/family`,
//!   capacité `family.profilesLimit`, 1.50.0) : de 2 au plafond du contrat.
//!
//! Portage des règles de l'ancien web (`familyAccessModel.ts`,
//! `launchSettingsModel.ts` — `apps/web` est gelé : leurs tests sont
//! TRANSCRITS ici). L'état rendu est celui que le serveur RÉPOND, jamais celui
//! qu'on a cliqué. Pour passer à « tous les comptes », le défaut s'écrit
//! D'ABORD, l'interrupteur ensuite : rallumer n'ouvre jamais, même un instant,
//! plus largement que la position choisie.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::call::{CallMethod, admin_call};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::limits::{FAMILY_MAX_PROFILES, FAMILY_PROFILES_LIMIT_MIN};

const SWITCHES_PATH: &str = "/api/admin/family";
const DEFAULTS_PATH: &str = "/api/admin/family/creation";
const LAUNCH_PATH: &str = "/api/admin/family/picker";
/// Les plateformes où « Qui regarde ? » peut s'afficher de lui-même, dans l'ordre de l'écran.
pub const LAUNCH_PLATFORMS: [&str; 4] = ["desktop", "web", "mobile", "tv"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminFamilyFeature")]
pub enum FamilyFeature {
    Families,
    Guests,
    GuestRequests,
}

impl FamilyFeature {
    /// Le champ de l'interrupteur (`FamilySwitches`).
    pub fn switch_key(self) -> &'static str {
        match self {
            Self::Families => "families",
            Self::Guests => "guests",
            Self::GuestRequests => "guestRequests",
        }
    }

    /// Le champ du défaut des droits de création (`FamilyCreationDefaults`).
    pub fn default_key(self) -> &'static str {
        match self {
            Self::Families => "createFamily",
            Self::Guests => "createGuests",
            Self::GuestRequests => "grantGuestRequests",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminFamilyLevel")]
pub enum FamilyLevel {
    Off,
    Allowed,
    Everyone,
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key) == Some(&Value::Bool(true))
}

/// La position d'une fonction : coupée, sinon « tous » si le défaut l'ouvre, sinon « comptes permis ». Règle PURE.
pub fn access_level_of(feature: FamilyFeature, switches: &Value, defaults: &Value) -> FamilyLevel {
    if !flag(switches, feature.switch_key()) {
        FamilyLevel::Off
    } else if flag(defaults, feature.default_key()) {
        FamilyLevel::Everyone
    } else {
        FamilyLevel::Allowed
    }
}

/// Ce qu'il faut écrire pour atteindre `level` : `(défaut, interrupteur)`, chacun seulement s'il change. Règle PURE.
pub fn access_changes_for(
    feature: FamilyFeature,
    switches: &Value,
    defaults: &Value,
    level: FamilyLevel,
) -> (Option<Value>, Option<Value>) {
    let on = level != FamilyLevel::Off;
    let everyone = level == FamilyLevel::Everyone;
    let defaults_change =
        (on && flag(defaults, feature.default_key()) != everyone).then(|| json!({ feature.default_key(): everyone }));
    let switch_change = (flag(switches, feature.switch_key()) != on).then(|| json!({ feature.switch_key(): on }));
    (defaults_change, switch_change)
}

/// Allumé, mais aucune plateforme cochée : la question ne s'affichera nulle part d'elle-même. Règle PURE.
pub fn asks_nowhere(enabled: bool, platforms: &[(String, bool)]) -> bool {
    enabled && platforms.iter().all(|(_, on)| !on)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminFamilyAccessRow")]
pub struct AccessRow {
    pub feature: FamilyFeature,
    /// `null` : serveur d'avant `family.creationRights` — l'interrupteur seul (`on`).
    pub level: Option<FamilyLevel>,
    pub on: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminFamilyLaunch")]
pub struct LaunchSettings {
    pub enabled: bool,
    /// `(plateforme, cochée)`, dans l'ordre de l'écran.
    pub platforms: Vec<(String, bool)>,
    pub asks_nowhere: bool,
}

/// La limite de profils par famille : la valeur en vigueur et ses bornes (le choix de l'écran).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminFamilyProfilesLimit")]
pub struct ProfilesLimit {
    pub value: i64,
    pub min: i64,
    pub max: i64,
}

/// La limite que dit le serveur (`maxProfiles`), bornée ; rien s'il ne la dit pas. Règle PURE.
pub fn profiles_limit_of(switches: &Value) -> Option<ProfilesLimit> {
    let value = switches.get("maxProfiles").and_then(Value::as_i64)?;
    Some(ProfilesLimit {
        value: value.clamp(FAMILY_PROFILES_LIMIT_MIN, FAMILY_MAX_PROFILES),
        min: FAMILY_PROFILES_LIMIT_MIN,
        max: FAMILY_MAX_PROFILES,
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminFamilySettings")]
pub struct FamilySettings {
    pub rows: Vec<AccessRow>,
    /// Sans les familles, aucun profil invité ne s'ouvre : à dire sous « Profils invités ».
    pub guests_need_families: bool,
    /// `null` : serveur d'avant `family.launchPlatforms`.
    pub launch: Option<LaunchSettings>,
    /// `null` : serveur d'avant `family.profilesLimit` — aucun réglage à montrer.
    #[serde(default)]
    pub max_profiles: Option<ProfilesLimit>,
}

/// Le modèle, d'après les réponses du serveur. Règle PURE.
pub fn family_settings(
    switches: &Value,
    defaults: Option<&Value>,
    launch: Option<&Value>,
    guest_requests_admin: bool,
) -> FamilySettings {
    let mut features = vec![FamilyFeature::Families, FamilyFeature::Guests];
    // « Les invités peuvent demander » : seulement si une extension sait demander un titre.
    if guest_requests_admin && flag(switches, "requestExtension") {
        features.push(FamilyFeature::GuestRequests);
    }
    let rows = features
        .into_iter()
        .map(|feature| AccessRow {
            feature,
            level: defaults.map(|defaults| access_level_of(feature, switches, defaults)),
            on: flag(switches, feature.switch_key()),
        })
        .collect();
    let launch = launch.map(|policy| {
        // Absent : allumé, partout (`DEFAULT_FAMILY_LAUNCH_SETTINGS`).
        let enabled = policy.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let platforms: Vec<(String, bool)> = LAUNCH_PLATFORMS
            .iter()
            .map(|platform| {
                let on = policy
                    .pointer(&format!("/platforms/{platform}"))
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                ((*platform).to_owned(), on)
            })
            .collect();
        LaunchSettings {
            asks_nowhere: asks_nowhere(enabled, &platforms),
            enabled,
            platforms,
        }
    });
    FamilySettings {
        rows,
        guests_need_families: !flag(switches, "families"),
        launch,
        max_profiles: None,
    }
}

/// Lit les réglages chez le serveur (ce qu'il déclare décide de ce qui se lit).
pub async fn read_family_settings(context: &CoreContext) -> Result<FamilySettings, Refusal> {
    let has = |key: &str| context.capabilities.server_has(key);
    let switches = admin_call(context, CallMethod::Get, SWITCHES_PATH, None).await?;
    let defaults = match has("family.creationRights") {
        true => Some(admin_call(context, CallMethod::Get, DEFAULTS_PATH, None).await?),
        false => None,
    };
    let launch = match has("family.launchPlatforms") {
        true => Some(admin_call(context, CallMethod::Get, LAUNCH_PATH, None).await?),
        false => None,
    };
    let mut settings = family_settings(
        &switches,
        defaults.as_ref(),
        launch.as_ref(),
        has("family.guestRequestsAdmin"),
    );
    if has("family.profilesLimit") {
        settings.max_profiles = profiles_limit_of(&switches);
    }
    Ok(settings)
}

/// Pose la limite de profils par famille (bornée ici aussi : le serveur refuse hors bornes), puis relit.
pub async fn set_family_max_profiles(context: &CoreContext, value: i64) -> Result<FamilySettings, Refusal> {
    if !context.capabilities.server_has("family.profilesLimit") {
        return Err(Refusal("not_available"));
    }
    let body = json!({ "maxProfiles": value.clamp(FAMILY_PROFILES_LIMIT_MIN, FAMILY_MAX_PROFILES) });
    admin_call(context, CallMethod::Put, SWITCHES_PATH, Some(&body)).await?;
    read_family_settings(context).await
}

/// Met une fonction à `level` (le défaut d'abord, l'interrupteur ensuite), puis relit.
pub async fn set_family_access(
    context: &CoreContext,
    feature: FamilyFeature,
    level: FamilyLevel,
) -> Result<FamilySettings, Refusal> {
    let switches = admin_call(context, CallMethod::Get, SWITCHES_PATH, None).await?;
    if context.capabilities.server_has("family.creationRights") {
        let defaults = admin_call(context, CallMethod::Get, DEFAULTS_PATH, None).await?;
        let (defaults_change, switch_change) = access_changes_for(feature, &switches, &defaults, level);
        if let Some(change) = defaults_change {
            admin_call(context, CallMethod::Put, DEFAULTS_PATH, Some(&change)).await?;
        }
        if let Some(change) = switch_change {
            admin_call(context, CallMethod::Put, SWITCHES_PATH, Some(&change)).await?;
        }
    } else {
        // Serveur d'avant : l'interrupteur seul.
        let on = level != FamilyLevel::Off;
        if flag(&switches, feature.switch_key()) != on {
            let change = json!({ feature.switch_key(): on });
            admin_call(context, CallMethod::Put, SWITCHES_PATH, Some(&change)).await?;
        }
    }
    read_family_settings(context).await
}

/// Enregistre « Qui regarde ? » à l'ouverture, puis relit.
pub async fn set_family_launch(
    context: &CoreContext,
    enabled: bool,
    platforms: &[(String, bool)],
) -> Result<FamilySettings, Refusal> {
    let chosen: serde_json::Map<String, Value> = platforms
        .iter()
        .filter(|(platform, _)| LAUNCH_PLATFORMS.contains(&platform.as_str()))
        .map(|(platform, on)| (platform.clone(), Value::Bool(*on)))
        .collect();
    let body = json!({ "enabled": enabled, "platforms": chosen });
    admin_call(context, CallMethod::Put, LAUNCH_PATH, Some(&body)).await?;
    read_family_settings(context).await
}
