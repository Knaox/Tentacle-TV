//! CE QUE LES COMPTES OFFRENT À LA SESSION (socle) — des fonctions, pas des
//! intentions : la session les appelle quand ELLE apprend quelque chose, pour
//! que la mémoire de l'appareil ne dépende pas d'un client qui penserait à le dire.

use super::door_actions::{load, save};
use super::model::AccountRef;
use super::opened_here::mark_opened_here;
use super::remembering::{refresh, remember, remember_session};
use super::roster::sign_out_account;
use super::servers::{DirectServer, ServerSeen, direct_servers, note_server};
use super::session_link::{drop_secret, read_secret};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::{Session, SessionMode};

/// Une connexion directe vient de réussir (mot de passe, Quick Connect) : le
/// compte de la session en cours entre dans la mémoire de l'appareil, son
/// secret au coffre. `server_name`, `server_version` : ce que
/// `/System/Info/Public` a dit, si la session le sait.
pub async fn remember_current(
    context: &CoreContext,
    server_name: Option<String>,
    server_version: Option<String>,
) -> Result<(), Refusal> {
    let accounts = load(context).await?;
    remember(context, accounts, server_name, server_version, context.now_ms()).await?;
    Ok(())
}

/// Une session directe S'OUVRE (mot de passe, Quick Connect) : son compte entre dans la mémoire de
/// l'appareil AVANT que les clients l'apprennent (`session/changed`) — connecté, son secret au
/// coffre, compte ouvert. Sans cela un écran quitté trop tôt laissait une session ouverte pour un
/// compte « déconnecté » de l'appareil : plus de famille, plus de code PIN, plus rien à gérer (F-24).
pub async fn session_opened(context: &CoreContext, session: &Session) -> Result<(), Refusal> {
    if session.mode != SessionMode::Direct {
        return Ok(());
    }
    let accounts = remember_session(context, load(context).await?, session, context.now_ms()).await?;
    // Une connexion vient d'aboutir ICI : elle seule prouve qu'on est ce compte (S-02).
    if let Some(active) = accounts.active.as_ref() {
        mark_opened_here(context, active);
    }
    Ok(())
}

/// La mémoire de l'appareil tient-elle ce compte pour CONNECTÉ et OUVERT, son secret au coffre ?
async fn holds(context: &CoreContext, account: &AccountRef) -> Result<bool, Refusal> {
    let accounts = load(context).await?;
    let known = accounts.find(account).is_some_and(|known| known.signed_in);
    let active = accounts
        .active
        .as_ref()
        .is_some_and(|active| active.key() == account.key());
    Ok(known && active && read_secret(context, account).await?.is_some())
}

/// Une session directe est REPRISE au démarrage : si la mémoire de l'appareil ne la tient pas
/// (l'état qu'une connexion d'avant a pu laisser), elle se RÉPARE — le jeton de la session fait
/// foi. Saine : rien ne change (ni l'ordre des tuiles, ni la date du dernier emploi). Réparée ou non, une
/// session relue n'a rien prouvé : « Qui regarde ? » demande son code.
pub async fn session_restored(context: &CoreContext, session: &Session) -> Result<(), Refusal> {
    if session.mode != SessionMode::Direct || session.jellyfin.token.is_none() {
        return Ok(());
    }
    let account = AccountRef {
        server_id: session
            .server_id
            .clone()
            .unwrap_or_else(|| session.jellyfin.base_url.clone()),
        user_id: session.user.id.clone(),
    };
    if holds(context, &account).await? {
        return Ok(());
    }
    remember_session(context, load(context).await?, session, context.now_ms()).await?;
    Ok(())
}

/// Le compte ouvert vient de changer chez Jellyfin (sa photo) : la mémoire de l'appareil le relit, sans
/// attendre qu'un écran y pense. C'est elle que lisent la famille sans serveur et « Qui regarde ? ».
pub async fn current_changed(context: &CoreContext) -> Result<(), Refusal> {
    let direct = context
        .session
        .current()
        .is_some_and(|session| session.mode == SessionMode::Direct);
    if direct {
        refresh(context, load(context).await?).await?;
    }
    Ok(())
}

/// Le jeton de ce compte vient de mourir sans passer par les comptes — fin de
/// session confirmée, ou `session/logout` en direct. Sa tuile reste,
/// déconnectée ; son secret quitte le coffre. Jellyfin n'est pas rappelé, la
/// session n'est pas touchée : c'est l'appelant qui l'a fermée.
pub async fn account_signed_out(context: &CoreContext, account: &AccountRef) -> Result<(), Refusal> {
    let change = sign_out_account(load(context).await?, account);
    if change.effects.is_empty() {
        return Ok(());
    }
    drop_secret(context, account).await?;
    save(context, &change.accounts).await
}

/// Un Jellyfin vient de dire qui il est (découverte, adresse tapée, adresse
/// de repli qui a répondu) : l'appareil le retient — son adresse passe en
/// tête —, même sans compte connecté.
pub async fn server_seen(context: &CoreContext, seen: &ServerSeen<'_>) -> Result<(), Refusal> {
    let mut accounts = load(context).await?;
    note_server(&mut accounts, seen, context.now_ms());
    save(context, &accounts).await
}

/// Les Jellyfin que l'appareil connaît, le plus récemment employé d'abord —
/// de quoi les proposer avant toute découverte, et retenter leurs AUTRES
/// adresses (`other_urls`) quand la dernière ne répond plus.
pub async fn known_servers(context: &CoreContext) -> Result<Vec<DirectServer>, Refusal> {
    Ok(direct_servers(&load(context).await?))
}
