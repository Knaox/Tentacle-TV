//! Mémoriser, oublier, renommer : la liste des comptes de l'appareil.
//!
//! Chaque règle rend le document suivant et les EFFETS que l'hôte applique
//! (le coffre, la session en cours) : le cœur ne touche ni au coffre ni au
//! stockage lui-même — il ne suppose ni écran ni coffre de plateforme.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{AccountRef, DeviceAccount, DeviceAccounts, account_token_vault_key};
use super::servers::{ServerSeen, note_server};

/// Ce que l'hôte applique après une règle des comptes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "effect", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AccountEffect {
    /// Retirer du coffre le jeton de ce compte (`vault_key`).
    ForgetToken { account: AccountRef, vault_key: String },
    /// Ce compte devient la session en cours : son jeton se lit au coffre.
    Activate { account: AccountRef, vault_key: String },
    /// Plus de session en cours : « Qui regarde ? », ou la connexion.
    Deactivate,
    /// Ce compte est déconnecté de l'appareil : aller à l'écran de connexion,
    /// son serveur et son nom déjà remplis.
    SignIn {
        account: AccountRef,
        server_url: String,
        name: String,
    },
}

/// Une connexion réussie à un Jellyfin, telle que la session la décrit.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SignedIn {
    pub server_id: String,
    pub server_url: String,
    pub user_id: String,
    pub name: String,
    #[serde(default)]
    pub image_tag: Option<String>,
    /// `Policy.IsAdministrator` de `/Users/Me`.
    #[serde(default)]
    pub is_administrator: bool,
    /// `ServerName` et `Version` de `/System/Info/Public`, quand ils sont connus.
    #[serde(default)]
    pub server_name: Option<String>,
    #[serde(default)]
    pub server_version: Option<String>,
}

/// Le document suivant, et ce que l'hôte doit en faire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountsChange {
    pub accounts: DeviceAccounts,
    pub effects: Vec<AccountEffect>,
}

fn activate(account: &AccountRef) -> AccountEffect {
    AccountEffect::Activate {
        vault_key: account_token_vault_key(account),
        account: account.clone(),
    }
}

/// Une connexion vient de réussir : le compte entre dans la liste (ou s'y met
/// à jour — nom, photo, adresse, droit d'administrer), garde son code PIN
/// local et sa place, et devient la session en cours.
pub fn remember_account(mut accounts: DeviceAccounts, signed_in: &SignedIn, now: i64) -> AccountsChange {
    let reference = AccountRef {
        server_id: signed_in.server_id.clone(),
        user_id: signed_in.user_id.clone(),
    };
    match accounts.find_mut(&reference) {
        Some(known) => {
            known.server_url.clone_from(&signed_in.server_url);
            known.name.clone_from(&signed_in.name);
            known.image_tag.clone_from(&signed_in.image_tag);
            known.is_administrator = signed_in.is_administrator;
            known.last_used_at = now;
            known.signed_in = true;
        }
        None => accounts.accounts.push(DeviceAccount {
            server_id: signed_in.server_id.clone(),
            server_url: signed_in.server_url.clone(),
            user_id: signed_in.user_id.clone(),
            name: signed_in.name.clone(),
            image_tag: signed_in.image_tag.clone(),
            is_administrator: signed_in.is_administrator,
            added_at: now,
            last_used_at: now,
            pin: None,
            pin_set_at: None,
            signed_in: true,
        }),
    }
    let seen = ServerSeen {
        server_id: &signed_in.server_id,
        url: &signed_in.server_url,
        name: signed_in.server_name.as_deref(),
        version: signed_in.server_version.as_deref(),
    };
    note_server(&mut accounts, &seen, now);
    // La référence gardée est celle de la liste : la même clé, ses propres écritures.
    let stored = accounts.find(&reference).map_or(reference, DeviceAccount::reference);
    accounts.active = Some(stored.clone());
    AccountsChange {
        effects: vec![activate(&stored)],
        accounts,
    }
}

/// Oublier un compte sur cet appareil : son jeton quitte le coffre, son code
/// PIN local part avec lui. Le compte Jellyfin n'est jamais touché. Inconnu :
/// rien ne change.
pub fn forget_account(mut accounts: DeviceAccounts, account: &AccountRef) -> AccountsChange {
    let key = account.key();
    let Some(known) = accounts.find(account).map(DeviceAccount::reference) else {
        return AccountsChange {
            accounts,
            effects: Vec::new(),
        };
    };
    accounts.accounts.retain(|candidate| candidate.key() != key);
    let mut effects = vec![AccountEffect::ForgetToken {
        vault_key: account_token_vault_key(&known),
        account: known,
    }];
    if accounts.active.as_ref().is_some_and(|active| active.key() == key) {
        accounts.active = None;
        effects.push(AccountEffect::Deactivate);
    }
    if accounts.stay.as_ref().is_some_and(|stay| stay.account.key() == key) {
        accounts.stay = None;
    }
    AccountsChange { accounts, effects }
}

/// Se déconnecter d'un compte sur cet appareil : son jeton quitte le coffre
/// (et meurt chez Jellyfin), mais le compte RESTE listé avec son code PIN
/// local — le rouvrir redemande de se connecter (ce que fait
/// jellyfin-androidtv). Inconnu, ou déjà déconnecté : rien ne change.
pub fn sign_out_account(mut accounts: DeviceAccounts, account: &AccountRef) -> AccountsChange {
    let key = account.key();
    let Some(known) = accounts.find_mut(account).filter(|known| known.signed_in) else {
        return AccountsChange {
            accounts,
            effects: Vec::new(),
        };
    };
    known.signed_in = false;
    let reference = known.reference();
    let mut effects = vec![AccountEffect::ForgetToken {
        vault_key: account_token_vault_key(&reference),
        account: reference,
    }];
    if accounts.active.as_ref().is_some_and(|active| active.key() == key) {
        accounts.active = None;
        effects.push(AccountEffect::Deactivate);
    }
    if accounts.stay.as_ref().is_some_and(|stay| stay.account.key() == key) {
        accounts.stay = None;
    }
    AccountsChange { accounts, effects }
}

/// « Changer de profil » : la session en cours se referme, et le compte que
/// l'appareil retenait est oublié — le choix vaut pour UN profil, jamais pour
/// le suivant (la règle des TV et du bureau).
pub fn leave_account(mut accounts: DeviceAccounts) -> AccountsChange {
    let had_session = accounts.active.take().is_some();
    accounts.stay = None;
    AccountsChange {
        accounts,
        effects: if had_session {
            vec![AccountEffect::Deactivate]
        } else {
            Vec::new()
        },
    }
}

/// Ce que Jellyfin dit du compte à une nouvelle lecture de `/Users/Me` (nom,
/// photo, droit d'administrer) : le document le retient. Inconnu : rien.
pub fn refresh_account(mut accounts: DeviceAccounts, signed_in: &SignedIn) -> DeviceAccounts {
    let reference = AccountRef {
        server_id: signed_in.server_id.clone(),
        user_id: signed_in.user_id.clone(),
    };
    if let Some(known) = accounts.find_mut(&reference) {
        known.name.clone_from(&signed_in.name);
        known.image_tag.clone_from(&signed_in.image_tag);
        known.is_administrator = signed_in.is_administrator;
    }
    accounts
}
