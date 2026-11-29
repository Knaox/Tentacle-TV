//! Les gestes du mode direct, un par intention : la règle pure d'abord, puis
//! ce qu'elle demande — le coffre, le stockage, la session en cours.

use super::door::{DirectSignInPrompt, REFUSAL_LOCAL_PIN_UNAVAILABLE};
use super::local_pin::PinHasher;

use super::model::{AccountRef, DEVICE_ACCOUNTS_KEY, DeviceAccounts, read_device_accounts, write_device_accounts};
use super::opened_here::{mark_opened_here, was_opened_here};
use super::picker::open_account;
pub(super) use super::remembering::{refresh, remember};
use super::roster::{AccountEffect, forget_account, sign_out_account};
use super::servers;
use super::session_link::{adopt, forget_secret, read_secret, release};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::profile_refusal::ProfileRefusal;

/// Où en est le document après un geste, et ce que l'écran doit en dire.
pub(super) struct Step {
    pub accounts: DeviceAccounts,
    pub refusal: Option<ProfileRefusal>,
    pub sign_in: Option<DirectSignInPrompt>,
}

impl Step {
    pub fn of(accounts: DeviceAccounts) -> Self {
        Self {
            accounts,
            refusal: None,
            sign_in: None,
        }
    }
}

pub(super) async fn load(context: &CoreContext) -> Result<DeviceAccounts, Refusal> {
    let stored = context
        .services
        .store
        .get(DEVICE_ACCOUNTS_KEY)
        .await
        .map_err(|error| Refusal(error.code()))?;
    Ok(read_device_accounts(stored.as_deref()))
}

pub(super) async fn save(context: &CoreContext, accounts: &DeviceAccounts) -> Result<(), Refusal> {
    let text = write_device_accounts(accounts);
    context
        .services
        .store
        .set(DEVICE_ACCOUNTS_KEY, &text)
        .await
        .map_err(|error| Refusal(error.code()))
}

pub(super) async fn forget(
    context: &CoreContext,
    accounts: DeviceAccounts,
    account: &AccountRef,
) -> Result<DeviceAccounts, Refusal> {
    let known = accounts.find(account).cloned();
    let change = forget_account(accounts, account);
    if let Some(known) = known {
        forget_secret(context, &known).await?;
    }
    save(context, &change.accounts).await?;
    if change.effects.contains(&AccountEffect::Deactivate) {
        release(context).await?;
    }
    Ok(change.accounts)
}

/// Se déconnecter d'un compte : Jellyfin est prévenu, la tuile reste.
pub(super) async fn sign_out(
    context: &CoreContext,
    accounts: DeviceAccounts,
    account: &AccountRef,
) -> Result<DeviceAccounts, Refusal> {
    let known = accounts.find(account).cloned();
    let change = sign_out_account(accounts, account);
    if let Some(known) = known.filter(|_| !change.effects.is_empty()) {
        forget_secret(context, &known).await?;
    }
    save(context, &change.accounts).await?;
    if change.effects.contains(&AccountEffect::Deactivate) {
        release(context).await?;
    }
    Ok(change.accounts)
}

/// « Déconnexion » de la session directe (D-23) : le compte ouvert est déconnecté de l'APPAREIL —
/// sa tuile reste, « déconnecté », son jeton quitte le coffre — avant que la session se ferme
/// (`session/logout`, qui dit au revoir à Jellyfin). Sans cela l'appareil le croyait connecté avec
/// un jeton mort : « Changer de profil » le rouvrait sur `jellyfin_unauthorized`.
pub(crate) async fn sign_out_active(context: &CoreContext) -> Result<(), Refusal> {
    let accounts = load(context).await?;
    let Some(active) = accounts.active.clone() else {
        return Ok(());
    };
    let change = sign_out_account(accounts, &active);
    if change.effects.is_empty() {
        return Ok(());
    }
    super::session_link::drop_secret(context, &active).await?;
    save(context, &change.accounts).await
}

pub(super) async fn forget_server(
    context: &CoreContext,
    mut accounts: DeviceAccounts,
    server_id: &str,
) -> Result<DeviceAccounts, Refusal> {
    let mut released = false;
    for account in servers::forget_server(&mut accounts, server_id) {
        let known = accounts.find(&account).cloned();
        let change = forget_account(accounts, &account);
        if let Some(known) = known {
            forget_secret(context, &known).await?;
        }
        released |= change.effects.contains(&AccountEffect::Deactivate);
        accounts = change.accounts;
    }
    save(context, &accounts).await?;
    if released {
        release(context).await?;
    }
    Ok(accounts)
}

pub(super) async fn open(
    context: &CoreContext,
    accounts: DeviceAccounts,
    account: &AccountRef,
    pin: Option<&str>,
    remember: bool,
    hasher: Option<&dyn PinHasher>,
    now: i64,
) -> Result<Step, Refusal> {
    let needs_pin = accounts
        .find(account)
        .is_some_and(|known| known.signed_in && known.pin.is_some());
    let hasher = match hasher {
        Some(hasher) => hasher,
        None if needs_pin => return Err(Refusal(REFUSAL_LOCAL_PIN_UNAVAILABLE)),
        None => &NoPin,
    };
    let before = accounts.clone();
    let opened_here = was_opened_here(context, account);
    let opening = open_account(accounts, account, pin, remember, opened_here, hasher, now);
    match opening.outcome {
        Ok(AccountEffect::SignIn {
            account,
            server_url,
            name,
        }) => Ok(Step {
            sign_in: Some(DirectSignInPrompt {
                account,
                server_url,
                name,
            }),
            ..Step::of(opening.accounts)
        }),
        Ok(_) => {
            let secret = read_secret(context, account).await?;
            match (opening.accounts.find(account).cloned(), secret) {
                (Some(known), Some(secret)) => {
                    adopt(context, &known, secret).await?;
                    save(context, &opening.accounts).await?;
                    mark_opened_here(context, account);
                    Ok(Step::of(opening.accounts))
                }
                // Plus de jeton au coffre : le compte ne s'ouvre plus sans se reconnecter.
                _ => Ok(Step {
                    refusal: Some(ProfileRefusal::Unavailable),
                    ..Step::of(before)
                }),
            }
        }
        Err(refused) => {
            // Le document compte l'essai raté : il se garde aussi après un refus.
            save(context, &opening.accounts).await?;
            Ok(Step {
                refusal: Some(refused),
                ..Step::of(opening.accounts)
            })
        }
    }
}

/// Sans empreinte : aucun compte n'a de code, rien n'est jamais comparé.
struct NoPin;

impl PinHasher for NoPin {
    fn seal(&self, _pin: &str) -> String {
        String::new()
    }
    fn matches(&self, _pin: &str, _verifier: &str) -> bool {
        false
    }
}

/// Le compte en cours retenu pour la prochaine ouverture (`remember`), ou plus aucun.
pub(super) fn set_stay(mut accounts: DeviceAccounts, remember: bool) -> DeviceAccounts {
    accounts.stay = accounts
        .active_account()
        .filter(|_| remember)
        .map(|active| super::model::AccountStay {
            account: active.reference(),
            has_pin: active.pin.is_some(),
        });
    accounts
}
