//! « Qui regarde ? » entre les comptes mémorisés sur l'appareil — mode direct.
//!
//! Les règles sont celles de la Famille hors des TV (`family::picker`,
//! `family::picker_device`) : dès deux comptes, la question se pose à
//! l'ouverture ; « Ne plus proposer » retient UN compte, qui s'ouvre seul,
//! sans son code (il a été donné quand on l'a choisi) — bloqué par trop
//! d'essais, ou plus le compte en cours : la question, de nouveau.
//!
//! Ce qui diffère du mode serveur, dit tel quel : il n'y a ni famille, ni
//! rôle, ni invité — chaque tuile est un vrai compte Jellyfin dont l'appareil
//! garde le jeton —, et le code PIN est LOCAL (`local_pin`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::family_tiles::{absent_tiles, family_color_of, family_kind_of, family_rank};
use super::local_pin::{PinHasher, check_local_pin};
use super::model::{AccountRef, AccountStay, DeviceAccount, DeviceAccounts, account_token_vault_key};
use super::roster::AccountEffect;
use crate::family::client::profile_color_stops;
use crate::family::contract::FamilyProfileKind;
use crate::family::direct::FamilyDocument;
use crate::family::iso_date::js_to_iso_string;
use crate::family::picker::{
    PickerListing, PickerProfileState, PickerStay, picker_stay_checked, stay_overrides_picker,
};
use crate::family::profile_refusal::ProfileRefusal;
use crate::family::rules::{default_profile_color, is_picker_required, pin_gate};

/// L'adresse de la photo Jellyfin d'un compte, à la taille d'un avatar (`useAvatarUpload` de
/// l'ancien web : `maxWidth=160`, `quality=90`) ; l'étiquette en fait changer l'adresse quand la
/// photo change. Sans étiquette : pas de photo — rien, jamais une requête vouée au 404 (C-29).
pub fn profile_photo_url(server_url: &str, user_id: &str, image_tag: Option<&str>) -> Option<String> {
    let tag = image_tag.filter(|tag| !tag.is_empty())?;
    let path = format!("/Users/{user_id}/Images/Primary");
    Some(crate::net::build_url(
        server_url,
        &path,
        &[("maxWidth", "160"), ("quality", "90"), ("tag", tag)],
    ))
}

/// Une tuile de « Qui regarde ? » en mode direct.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DirectProfile {
    /// La clé du compte sur l'appareil (`serveur:compte`).
    pub key: String,
    pub account: AccountRef,
    pub server_url: String,
    pub name: String,
    /// Un NOM de jeton de couleur, tiré de l'identifiant du compte.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub color: crate::wire::FixedStr,
    /// Les deux arrêts du dégradé de cette couleur (les écrans sans table à eux : Dioxus).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub color_stops: [&'static str; 2],
    /// Un code PIN LOCAL protège ce compte sur CET appareil.
    pub has_pin: bool,
    pub image_tag: Option<String>,
    /// L'adresse de sa photo Jellyfin (`profile_photo_url`) ; rien : pas de photo, l'initiale (C-29).
    #[serde(default)]
    pub photo_url: Option<String>,
    /// Trop d'essais ratés sur cet appareil : bloqué jusqu'à (ISO).
    pub locked_until: Option<String>,
    /// Le compte ouvert en ce moment.
    pub current: bool,
    /// Faux : déconnecté de cet appareil — le choisir mène à l'écran de connexion.
    pub signed_in: bool,
    pub last_used_at: i64,
    /// Sa place dans la Famille sans serveur (`family::direct`) ; rien : un compte hors famille.
    pub family_kind: Option<FamilyProfileKind>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DirectPicker {
    pub profiles: Vec<DirectProfile>,
    pub current_key: Option<String>,
    /// Vrai dès deux comptes : sinon « Qui regarde ? » est sans objet.
    pub picker_required: bool,
    /// La case « Ne plus proposer à l'ouverture », à l'arrivée sur l'écran.
    pub stay_checked: bool,
}

fn locked_until(account: &DeviceAccount, now: i64) -> Option<String> {
    let attempts = account.pin.as_ref().and_then(|pin| pin.attempts.as_ref());
    let gate = pin_gate(attempts, now);
    gate.until.filter(|_| gate.locked).and_then(js_to_iso_string)
}

/// La liste telle que les règles de la Famille la lisent.
fn listing(accounts: &DeviceAccounts, now: i64) -> PickerListing {
    PickerListing {
        profiles: accounts
            .accounts
            .iter()
            .map(|account| PickerProfileState {
                user_id: account.key(),
                has_pin: account.pin.is_some(),
                locked_until: locked_until(account, now),
                personal: None,
                color: None,
            })
            .collect(),
        current_profile_id: accounts.active.as_ref().map(AccountRef::key),
        ..PickerListing::default()
    }
}

fn stay_of(accounts: &DeviceAccounts) -> Option<PickerStay> {
    accounts.stay.as_ref().map(|stay| PickerStay {
        profile_id: stay.account.key(),
        has_pin: stay.has_pin,
    })
}

/// « Qui regarde ? » : les comptes de l'appareil, dans leur ordre d'arrivée.
pub fn direct_picker(accounts: &DeviceAccounts, now: i64) -> DirectPicker {
    direct_picker_with(accounts, &[], now)
}

/// « Qui regarde ? » avec la Famille sans serveur : l'ordre de la famille
/// (propriétaire, membres, invités — absents de l'appareil compris), puis les
/// autres comptes dans leur ordre d'arrivée (`family_tiles`).
pub fn direct_picker_with(accounts: &DeviceAccounts, families: &[&FamilyDocument], now: i64) -> DirectPicker {
    let current_key = accounts.active.as_ref().map(AccountRef::key);
    let mut profiles: Vec<DirectProfile> = accounts
        .accounts
        .iter()
        .map(|account| {
            let color = family_color_of(families, &account.server_id, &account.user_id)
                .unwrap_or_else(|| default_profile_color(&account.user_id));
            (account, color)
        })
        .map(|(account, color)| DirectProfile {
            key: account.key(),
            account: account.reference(),
            server_url: account.server_url.clone(),
            name: account.name.clone(),
            color,
            color_stops: profile_color_stops(color),
            has_pin: account.pin.is_some(),
            image_tag: account.image_tag.clone(),
            photo_url: profile_photo_url(&account.server_url, &account.user_id, account.image_tag.as_deref()),
            locked_until: locked_until(account, now),
            current: current_key.as_deref() == Some(account.key().as_str()),
            signed_in: account.signed_in,
            last_used_at: account.last_used_at,
            family_kind: family_kind_of(families, &account.server_id, &account.user_id),
        })
        .collect();
    profiles.extend(absent_tiles(accounts, families));
    profiles.sort_by_key(|tile| family_rank(families, tile));
    DirectPicker {
        picker_required: is_picker_required(i64::try_from(profiles.len()).unwrap_or(i64::MAX)),
        stay_checked: picker_stay_checked(&listing(accounts, now), stay_of(accounts).as_ref(), now),
        profiles,
        current_key,
    }
}

/// Ce que l'appareil montre à l'ouverture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum DirectLaunch {
    /// Aucun compte mémorisé : l'écran de connexion.
    SignIn,
    /// « Qui regarde ? ».
    Picker,
    /// Ce compte s'ouvre seul : son jeton se lit au coffre.
    Resume { account: AccountRef },
}

/// À l'ouverture : la connexion sans compte ; avec un seul, il s'ouvre (comme
/// une TV à un seul profil) ; dès deux, « Qui regarde ? » — sauf si l'appareil
/// retient le compte en cours et qu'il peut s'ouvrir seul.
pub fn direct_launch(accounts: &DeviceAccounts, now: i64) -> DirectLaunch {
    direct_launch_with(accounts, 0, now)
}

/// Pareil, avec `absent` tuiles de la famille que l'appareil ne retient pas encore.
pub fn direct_launch_with(accounts: &DeviceAccounts, absent: usize, now: i64) -> DirectLaunch {
    let Some(first) = accounts.accounts.first() else {
        return DirectLaunch::SignIn;
    };
    // Plus AUCUN compte connecté sur l'appareil : la connexion, jamais un choix de profils dont
    // aucun ne s'ouvrirait (F-20). Une tuile de la Famille absente de l'appareil n'y change rien.
    if !accounts.accounts.iter().any(|account| account.signed_in) {
        return DirectLaunch::SignIn;
    }
    if !is_picker_required(i64::try_from(accounts.accounts.len() + absent).unwrap_or(i64::MAX)) {
        // Un seul compte, déconnecté de l'appareil : il faut se connecter.
        return if first.signed_in {
            DirectLaunch::Resume {
                account: first.reference(),
            }
        } else {
            DirectLaunch::SignIn
        };
    }
    let stay = stay_of(accounts);
    match accounts.active_account().filter(|active| active.signed_in) {
        Some(active) if stay_overrides_picker(&listing(accounts, now), stay.as_ref(), now) => DirectLaunch::Resume {
            account: active.reference(),
        },
        _ => DirectLaunch::Picker,
    }
}

/// Plus aucun compte connecté : celui à qui proposer de se RECONNECTER — le dernier employé
/// (son serveur et son nom préremplissent la connexion). Rien dès qu'un compte est connecté, ou
/// sans aucun compte.
pub fn reconnect_candidate(accounts: &DeviceAccounts) -> Option<&DeviceAccount> {
    if accounts.accounts.iter().any(|account| account.signed_in) {
        return None;
    }
    accounts.accounts.iter().max_by_key(|account| account.last_used_at)
}

/// Ce que donne le choix d'un compte : le document suivant (à garder même
/// après un refus : il compte les essais), puis l'effet, ou le refus.
pub struct AccountOpening {
    pub accounts: DeviceAccounts,
    pub outcome: Result<AccountEffect, ProfileRefusal>,
}

/// Choisir un compte sur « Qui regarde ? ». Le compte déjà ouvert se rouvre
/// sans code (on y est) — s'il a été ouvert PAR CE PROCESSUS (`opened_here`) :
/// une session relue du stockage au démarrage n'a rien prouvé, son code est
/// exigé comme pour tout autre (S-02). Tout autre demande SON code PIN local
/// s'il en a un. `remember` : la case « Ne plus proposer à l'ouverture » —
/// cochée, elle retient ce compte ; décochée, elle efface le choix d'avant.
pub fn open_account(
    mut accounts: DeviceAccounts,
    account: &AccountRef,
    pin: Option<&str>,
    remember: bool,
    opened_here: bool,
    hasher: &dyn PinHasher,
    now: i64,
) -> AccountOpening {
    let already_open = opened_here
        && accounts
            .active
            .as_ref()
            .is_some_and(|active| active.key() == account.key());
    let Some(known) = accounts.find_mut(account) else {
        return AccountOpening {
            accounts,
            outcome: Err(ProfileRefusal::Unavailable),
        };
    };
    if !known.signed_in {
        // Se reconnecter par son mot de passe prouve plus que le code local : pas de code ici.
        let effect = AccountEffect::SignIn {
            account: known.reference(),
            server_url: known.server_url.clone(),
            name: known.name.clone(),
        };
        return AccountOpening {
            accounts,
            outcome: Ok(effect),
        };
    }
    if !already_open && let Err(refusal) = check_local_pin(known, pin, hasher, now) {
        return AccountOpening {
            accounts,
            outcome: Err(refusal),
        };
    }
    known.last_used_at = now;
    let reference = known.reference();
    let has_pin = known.pin.is_some();
    accounts.stay = remember.then(|| AccountStay {
        account: reference.clone(),
        has_pin,
    });
    accounts.active = Some(reference.clone());
    AccountOpening {
        accounts,
        outcome: Ok(AccountEffect::Activate {
            vault_key: account_token_vault_key(&reference),
            account: reference,
        }),
    }
}
