//! « Qui regarde ? » sur le MOBILE — ce que l'app MONTRE et RETIENT. Pendant
//! de `familyMobileProfiles.ts` et `familyMobileLaunch.ts` : la règle du
//! bureau, par APPAREIL (décision du 21/10). Deux mémoires, par serveur et
//! par compte : le DERNIER profil choisi, et le CHOIX de l'appareil.
//!
//! ⚠️ Clés traversées par une chaîne : jamais renommées.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::iso_date::js_date_parse;
use super::picker::{
    FamilyDesktopLaunchPolicy, FamilyLaunchMode, PickerListing, PickerStay, PickerStayState, picker_stay_state,
};
use super::picker_device::{PickerDeviceChoice, device_at_launch, launch_asked_by_server, picker_stay_initial};
use super::picker_launch::{HeldProfile, PickerLaunch, picker_launch};
use super::rules::fold_user_id;
use crate::accounts::js_object::{js_object_entries, js_object_text, js_set};

/// Le dernier profil choisi, par serveur et par compte.
pub const MOBILE_PROFILE_STAY_KEY: &str = "tentacle_mobile_profile_stay";
/// Le choix de l'appareil, par serveur et par compte.
pub const MOBILE_PROFILE_LAUNCH_KEY: &str = "tentacle_mobile_profile_launch";

/// Ce que « Qui regarde ? » exige pour exister sur ce mobile.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MobileProfilesGate {
    /// Le serveur déclare `family.mobileProfiles`.
    pub capable: bool,
    /// La version de `features.family` du serveur ; absente d'un serveur d'avant.
    #[serde(default)]
    #[ts(optional, type = "number")]
    pub family_version: Option<f64>,
    pub offline: bool,
    /// Une session PERSONNELLE existe sur l'appareil.
    pub has_account_session: bool,
}

/// `isFamilyAvailable` : la Famille existe-t-elle ici ?
pub fn is_family_available(family_version: Option<f64>, offline: bool) -> bool {
    !offline && family_version.is_some_and(|version| version >= 1.0)
}

/// L'app peut-elle demander la famille de « Qui regarde ? » ?
pub fn mobile_profiles_enabled(gate: &MobileProfilesGate) -> bool {
    gate.capable && gate.has_account_session && is_family_available(gate.family_version, gate.offline)
}

/// « Changer de profil » : seulement quand il y a à choisir.
pub fn can_switch_mobile_profile(gate: &MobileProfilesGate, picker_required: Option<bool>) -> bool {
    mobile_profiles_enabled(gate) && picker_required == Some(true)
}

/// La clé d'une mémoire du mobile par serveur et par compte.
pub fn mobile_memory_key(server_url: &str, account_id: &str) -> String {
    format!(
        "{}|{}",
        server_url.trim_end_matches('/').to_lowercase(),
        fold_user_id(account_id)
    )
}

/// Un profil retenu lisible : un identifiant non vide, et un drapeau.
fn stay_of(value: &Value) -> Option<PickerStay> {
    let fields = value.as_object()?;
    Some(PickerStay {
        profile_id: fields
            .get("profileId")?
            .as_str()
            .filter(|id| !id.is_empty())?
            .to_owned(),
        has_pin: fields.get("hasPin")?.as_bool()?,
    })
}

fn read_stays(raw: Option<&str>) -> Vec<(String, PickerStay)> {
    let entries = js_object_entries(raw).unwrap_or_default();
    entries
        .into_iter()
        .filter_map(|(key, value)| Some((key, stay_of(&value)?)))
        .collect()
}

/// Le profil retenu par cet appareil pour ce compte sur ce serveur.
pub fn read_mobile_stay(raw: Option<&str>, server_url: &str, account_id: &str) -> Option<PickerStay> {
    let key = mobile_memory_key(server_url, account_id);
    read_stays(raw)
        .into_iter()
        .find(|(known, _)| *known == key)
        .map(|(_, stay)| stay)
}

/// La valeur à écrire : `stay` retenu, ou oublié. Les autres comptes et
/// serveurs restent (chacun réduit à ses deux champs).
pub fn write_mobile_stay(raw: Option<&str>, server_url: &str, account_id: &str, stay: Option<&PickerStay>) -> String {
    let mut all = read_stays(raw);
    let key = mobile_memory_key(server_url, account_id);
    match stay {
        Some(stay) => js_set(&mut all, &key, stay.clone()),
        None => all.retain(|(known, _)| *known != key),
    }
    let text = |stay: PickerStay| {
        format!(
            "{{\"profileId\":{},\"hasPin\":{}}}",
            Value::String(stay.profile_id),
            stay.has_pin
        )
    };
    js_object_text(all.into_iter().map(|(key, stay)| (key, text(stay))).collect())
}

/// Le choix retenu ne vaut plus (profil disparu, code posé ou retiré) : à oublier.
pub fn mobile_stay_is_stale(listing: &PickerListing, stay: Option<&PickerStay>, now: i64) -> bool {
    stay.is_some_and(|stay| picker_stay_state(listing, stay, now) == PickerStayState::Stale)
}

/// Les invitations reçues encore valables — « Plus tard » compris.
pub fn pending_invitation_count(expires_at: &[String], now: i64) -> usize {
    expires_at
        .iter()
        .filter(|date| js_date_parse(date).is_some_and(|at| at > now))
        .count()
}

/// L'administration fait-elle proposer « Qui regarde ? » d'office sur le
/// mobile ? Sans la capacité `family.launchPlatforms` : oui.
pub fn mobile_launch_asked(listing: &PickerListing, capable: bool) -> bool {
    !capable || launch_asked_by_server(listing, Some(true))
}

/// La liste vue par la règle du bureau, dans le cadre du mobile (jamais la
/// `launchPolicy` des ordinateurs).
fn framed(listing: &PickerListing, asked: bool) -> PickerListing {
    PickerListing {
        at_launch: Some(false),
        launch_policy: Some(FamilyDesktopLaunchPolicy {
            mode: if asked {
                FamilyLaunchMode::Choice
            } else {
                FamilyLaunchMode::Off
            },
            default_on: true,
        }),
        ..listing.clone()
    }
}

fn read_choices(raw: Option<&str>) -> Vec<(String, PickerDeviceChoice)> {
    let choice = |value: &Value| match value.as_str() {
        Some("ask") => Some(PickerDeviceChoice::Ask),
        Some("stay") => Some(PickerDeviceChoice::Stay),
        _ => None,
    };
    let entries = js_object_entries(raw).unwrap_or_default();
    entries
        .into_iter()
        .filter_map(|(key, value)| Some((key, choice(&value)?)))
        .collect()
}

/// Le choix de cet appareil pour ce compte sur ce serveur ; illisible ou absent : `unset`.
pub fn read_mobile_launch_choice(raw: Option<&str>, server_url: &str, account_id: &str) -> PickerDeviceChoice {
    let key = mobile_memory_key(server_url, account_id);
    read_choices(raw)
        .into_iter()
        .find(|(known, _)| *known == key)
        .map_or(PickerDeviceChoice::Unset, |(_, choice)| choice)
}

/// La valeur à écrire ; `unset` efface. Les autres comptes et serveurs restent.
pub fn write_mobile_launch_choice(
    raw: Option<&str>,
    server_url: &str,
    account_id: &str,
    choice: PickerDeviceChoice,
) -> String {
    let mut all = read_choices(raw);
    let key = mobile_memory_key(server_url, account_id);
    if choice == PickerDeviceChoice::Unset {
        all.retain(|(known, _)| *known != key);
    } else {
        js_set(&mut all, &key, choice);
    }
    let text = |choice| {
        if choice == PickerDeviceChoice::Ask {
            "\"ask\""
        } else {
            "\"stay\""
        }
    };
    js_object_text(
        all.into_iter()
            .map(|(key, choice)| (key, text(choice).to_owned()))
            .collect(),
    )
}

/// Ce mobile PROPOSE-t-il « Qui regarde ? » au démarrage ?
pub fn mobile_proposes_at_launch(choice: PickerDeviceChoice) -> bool {
    choice != PickerDeviceChoice::Stay
}

/// Au démarrage à froid : `picker`, `resume` ou `personal`. La règle du
/// bureau dans le cadre du mobile : le dernier profil choisi ne dispense de
/// l'écran que si l'appareil ne propose plus (`stay`), qu'il vaut encore ET
/// qu'il est le profil en cours d'après le serveur.
pub fn mobile_profile_launch(
    listing: &PickerListing,
    held: Option<&HeldProfile>,
    choice: PickerDeviceChoice,
    last_picked: Option<&PickerStay>,
    now: i64,
    asked: bool,
) -> PickerLaunch {
    let usable = last_picked.filter(|stay| {
        asked && choice == PickerDeviceChoice::Stay && picker_stay_state(listing, stay, now) != PickerStayState::Stale
    });
    let mut framed = framed(listing, asked);
    framed.at_launch = Some(device_at_launch(&framed, choice));
    picker_launch(&framed, held, usable, now)
}

/// La case « Ne plus proposer au démarrage » à l'arrivée sur l'écran.
pub fn mobile_stay_initial(
    listing: &PickerListing,
    choice: PickerDeviceChoice,
    last_picked: Option<&PickerStay>,
    now: i64,
    asked: bool,
) -> bool {
    picker_stay_initial(&framed(listing, asked), choice, last_picked, now)
}
