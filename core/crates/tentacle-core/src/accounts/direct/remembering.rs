//! RETENIR un compte sur l'appareil : le compte d'une session directe entre dans la liste (ou s'y
//! met à jour), son secret au coffre. Deux portes — la SESSION, à chaque ouverture (`for_session`),
//! et l'intention `accounts/directRemember` qu'un écran envoie encore (nom et version du serveur).

use serde_json::Value;

use super::door_actions::save;
use super::model::{AccountRef, DeviceAccount, DeviceAccounts};
use super::opened_here::mark_opened_here;
use super::roster::{SignedIn, refresh_account, remember_account};
use super::session_link::{AccountSecret, current_direct, direct_secret, keep_secret};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::{Session, SessionUser};

/// Une session directe, telle que la liste des comptes la retient.
fn signed_in_of(session: &Session) -> SignedIn {
    let image_tag = session.user.raw.get("PrimaryImageTag").and_then(|tag| tag.as_str());
    SignedIn {
        // Un Jellyfin qui n'a pas dit son identifiant se reconnaît à son adresse.
        server_id: session
            .server_id
            .clone()
            .unwrap_or_else(|| session.jellyfin.base_url.clone()),
        server_url: session.jellyfin.base_url.clone(),
        user_id: session.user.id.clone(),
        name: session.user.name.clone(),
        image_tag: image_tag.map(str::to_owned),
        is_administrator: session.user.is_admin,
        server_name: None,
        server_version: None,
    }
}

/// La session directe en cours, telle que la liste des comptes la retient.
fn signed_in(context: &CoreContext) -> Result<(SignedIn, AccountSecret), Refusal> {
    let (session, secret) = current_direct(context)?;
    Ok((signed_in_of(&session), secret))
}

/// Le compte de la session en cours entre dans la mémoire de l'appareil (`accounts/directRemember`).
pub(super) async fn remember(
    context: &CoreContext,
    accounts: DeviceAccounts,
    server_name: Option<String>,
    server_version: Option<String>,
    now: i64,
) -> Result<DeviceAccounts, Refusal> {
    let (mut signed_in, secret) = signed_in(context)?;
    signed_in.server_name = server_name;
    signed_in.server_version = server_version;
    keep(context, accounts, &signed_in, &secret, now).await
}

/// Le compte d'une session directe DONNÉE (celle qui s'ouvre, pas encore installée) entre dans la
/// mémoire de l'appareil : c'est la SESSION qui le demande, à chaque ouverture — jamais un écran
/// qui penserait à le dire (F-24 : Quick Connect ne le disait pas).
pub(super) async fn remember_session(
    context: &CoreContext,
    accounts: DeviceAccounts,
    session: &Session,
    now: i64,
) -> Result<DeviceAccounts, Refusal> {
    let secret = direct_secret(session)?;
    keep(context, accounts, &signed_in_of(session), &secret, now).await
}

async fn keep(
    context: &CoreContext,
    accounts: DeviceAccounts,
    signed_in: &SignedIn,
    secret: &AccountSecret,
    now: i64,
) -> Result<DeviceAccounts, Refusal> {
    let change = remember_account(accounts, signed_in, now);
    // Le secret d'abord : un compte sans jeton au coffre ne se rouvrirait pas.
    if let Some(active) = change.accounts.active.as_ref() {
        keep_secret(context, active, secret).await?;
    }
    save(context, &change.accounts).await?;
    // Une connexion qui vient d'aboutir ICI : ce compte est ouvert par ce processus.
    if let Some(active) = change.accounts.active.as_ref() {
        mark_opened_here(context, active);
    }
    Ok(change.accounts)
}

/// Ce que Jellyfin dit du compte EN COURS aujourd'hui (`/Users/Me` : nom,
/// photo, droit d'administrer), retenu dans la liste ET au coffre — le compte
/// tel qu'il sera rendu à sa prochaine ouverture. C'est ce que fait
/// jellyfin-androidtv à chaque ouverture d'un compte. Jellyfin muet, compte
/// inconnu de l'appareil : rien ne change, sans erreur.
pub(super) async fn refresh(context: &CoreContext, accounts: DeviceAccounts) -> Result<DeviceAccounts, Refusal> {
    let (mut signed_in, mut secret) = signed_in(context)?;
    let reference = AccountRef {
        server_id: signed_in.server_id.clone(),
        user_id: signed_in.user_id.clone(),
    };
    let Some(known) = accounts.find(&reference).map(DeviceAccount::reference) else {
        return Ok(accounts);
    };
    let Ok(me) = context.jellyfin()?.get::<Value>("/Users/Me", &[]).await else {
        return Ok(accounts);
    };
    let Some(user) = SessionUser::from_json(me).filter(|user| user.id == signed_in.user_id) else {
        return Ok(accounts);
    };
    signed_in.name.clone_from(&user.name);
    signed_in.is_administrator = user.is_admin;
    signed_in.image_tag = user
        .raw
        .get("PrimaryImageTag")
        .and_then(Value::as_str)
        .map(str::to_owned);
    secret.user = user.raw;
    let accounts = refresh_account(accounts, &signed_in);
    keep_secret(context, &known, &secret).await?;
    save(context, &accounts).await?;
    Ok(accounts)
}
