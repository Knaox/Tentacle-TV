//! LE COMPTE BLOQUÉ, TENU PAR LE MOTEUR : désactivé, ou hors de ses heures, sa page remplace l'app (docs/DROITS-UTILISATEURS.md
//! § 9.1). Trois sources le disent :
//! - la route d'état du serveur, lue à l'ouverture de chaque session (capacité `account.access`) ;
//! - son canal : l'annonce `account:access`, et le refus d'une socket qui porte l'état (`auth_error`) ;
//! - le refus 403 `account_access` de N'IMPORTE QUELLE demande du moteur.
//!
//! Bloqué, la route se relit à l'ouverture annoncée, sinon toutes les cinq minutes — jamais un relevé rapide, et rien app
//! derrière. Revenu, tout ce qui se montre se relit et le canal, que le serveur avait fermé, se rouvre. Portage de
//! `accountAccessGate.ts` et `accountAccessSignal.ts` (api-client) ; le compte n'est jamais déconnecté d'ici.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::contract::{
    ACCOUNT_ACCESS_AUTH_ERROR, ACCOUNT_ACCESS_ERROR, ACCOUNT_ACCESS_ROUTE, AccountAccessState,
    account_access_refusal_of, is_blocked_account_access,
};
use crate::accounts::AccountsEvent;
use crate::capabilities::CapabilitiesEvent;
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::TaskHandle;
use crate::net::RefusedResponse;
use crate::session::{SessionEvent, SessionMode, TentacleError};

const CAPABILITY: &str = "account.access";
/// Au plus tard, la relecture d'un compte bloqué.
pub const ACCESS_RECHECK_MAX_MS: u64 = 5 * 60_000;
/// Après l'ouverture annoncée : la règle du serveur doit déjà voir l'autre côté.
pub const ACCESS_OPENING_MARGIN_MS: u64 = 2_000;

/// Ce que la page d'un compte bloqué dit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum AccountAccessPage {
    /// Désactivé, ou hors de ses heures.
    Blocked(AccountAccessState),
    /// Réactivé, mais la session de CET appareil n'existe plus : Jellyfin révoque les jetons d'un compte qu'on désactive.
    Reconnect(ReconnectPage),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReconnectPage {
    pub state: ReconnectWord,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ReconnectWord {
    #[default]
    Reconnect,
}

#[derive(Default)]
struct AccessHeld {
    page: Option<AccountAccessPage>,
    /// À qui est cet état : le serveur, le compte, son jeton.
    owner: Option<String>,
    /// La route a été lue pour cette session.
    asked: bool,
    behind: bool,
    recheck: Option<TaskHandle>,
}

/// L'état tenu ; `None` : le compte peut se servir de Tentacle.
pub fn page(context: &CoreContext) -> Option<AccountAccessPage> {
    context.read_state(|held: &AccessHeld| held.page.clone())
}

/// Le délai avant la prochaine relecture ; `None` : plus rien à relire, c'est à l'utilisateur de se reconnecter. PUR.
fn recheck_delay(page: &AccountAccessPage, now: i64) -> Option<u64> {
    let AccountAccessPage::Blocked(blocked) = page else {
        return None;
    };
    let AccountAccessState::OutsideSchedule {
        next_opening: Some(opening),
        ..
    } = blocked
    else {
        return Some(ACCESS_RECHECK_MAX_MS);
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let wait = (*opening as i64).saturating_sub(now).max(0) as u64;
    Some(wait.saturating_add(ACCESS_OPENING_MARGIN_MS).min(ACCESS_RECHECK_MAX_MS))
}

/// Un état bloqué bien formé, lu sur le réseau.
fn blocked_of(state: &Value) -> Option<AccountAccessState> {
    is_blocked_account_access(state)
        .then(|| serde_json::from_value(state.clone()).ok())
        .flatten()
}

fn owner_of(context: &CoreContext) -> Option<String> {
    let session = context.session.current()?;
    let server = session
        .server
        .as_ref()
        .filter(|_| session.mode == SessionMode::Server)?;
    let token = server.token.as_deref().unwrap_or_default();
    Some(format!("{}|{}|{token}", server.server_url, session.user.id))
}

/// Pose l'état et le dit, s'il a changé.
fn set(context: &CoreContext, page: Option<AccountAccessPage>) {
    let before = context.with_state(|held: &mut AccessHeld| std::mem::replace(&mut held.page, page.clone()));
    if before == page {
        return;
    }
    schedule(context);
    let back = page.is_none();
    context.events.emit(&Event::Accounts(AccountsEvent::Access { page }));
    if back {
        // Le compte a retrouvé l'accès : ce qui s'était tu reprend, avec le même jeton.
        crate::freshness::stale::say_everything(context, false);
        crate::library::live::channel_door::reopen(context);
    }
}

/// Pose la prochaine relecture, à la place de la précédente.
fn schedule(context: &CoreContext) {
    let (delay, previous) = context.with_state(|held: &mut AccessHeld| {
        let page = held.page.as_ref().filter(|_| !held.behind);
        (
            page.and_then(|page| recheck_delay(page, context.now_ms())),
            held.recheck.take(),
        )
    });
    if let Some(previous) = previous {
        previous.cancel();
    }
    let Some(delay) = delay else { return };
    let task = context.clone();
    let recheck = context.tasks.spawn(async move {
        task.timers.wait(delay).await;
        // Celle-ci a fait son temps : la suivante n'a pas à l'annuler.
        task.with_state(|held: &mut AccessHeld| held.recheck = None);
        check(&task).await;
    });
    context.with_state(|held: &mut AccessHeld| held.recheck = Some(recheck));
}

/// Lit la route d'état. Pas de réponse exploitable : rien ne change, et la relecture suivante se pose.
async fn check(context: &CoreContext) {
    let Some(owner) = owner_of(context) else { return };
    let Ok(server) = context.tentacle() else { return };
    let read = server.get::<Value>(ACCOUNT_ACCESS_ROUTE).await;
    // La session a changé pendant la question : la réponse est à l'autre.
    if owner_of(context).as_ref() != Some(&owner) {
        return;
    }
    match read {
        Ok(state) if state["state"] == "allowed" => set(context, None),
        Ok(state) => {
            if let Some(blocked) = blocked_of(&state) {
                set(context, Some(AccountAccessPage::Blocked(blocked)));
            }
        }
        // Le jeton est mort pendant la page (révoqué à la désactivation) : « Se reconnecter ».
        Err(TentacleError::Unauthorized) if page(context).is_some() => {
            set(context, Some(AccountAccessPage::Reconnect(ReconnectPage::default())));
        }
        Err(_) => {}
    }
    schedule(context);
}

fn check_soon(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move { check(&task).await });
}

/// Un message du canal : l'annonce `account:access`, ou un refus d'authentification qui porte l'état.
pub(crate) fn told(context: &CoreContext, message: &Value) {
    let refused = message["type"] == "auth_error";
    if refused && message["reason"] != ACCOUNT_ACCESS_AUTH_ERROR {
        return;
    }
    if !refused && message["state"] == "allowed" {
        return set(context, None);
    }
    if let Some(blocked) = blocked_of(message) {
        set(context, Some(AccountAccessPage::Blocked(blocked)));
    }
}

/// N'importe quelle réponse refusée : vrai si elle disait « compte bloqué ».
fn on_refused(context: &CoreContext, refused: &RefusedResponse<'_>) -> bool {
    let body = &refused.response.body;
    let named = |word: &[u8]| body.windows(word.len()).any(|part| part == word);
    if refused.response.status != 403 || !named(ACCOUNT_ACCESS_ERROR.as_bytes()) {
        return false;
    }
    let body = serde_json::from_slice::<Value>(body).unwrap_or(Value::Null);
    let Some(blocked) = account_access_refusal_of(&body).as_ref().and_then(blocked_of) else {
        return false;
    };
    if owner_of(context).is_some() && page(context).is_none() {
        set(context, Some(AccountAccessPage::Blocked(blocked)));
        // Une réponse en retard, partie au nom de la session d'avant, se défait ici.
        check_soon(context);
    }
    true
}

/// Un autre compte, un jeton neuf, plus personne : l'état d'avant n'est pas à cette session.
fn on_session(context: &CoreContext) {
    let owner = owner_of(context);
    let was = context.with_state(|held: &mut AccessHeld| {
        if held.owner == owner {
            return None;
        }
        held.owner = owner;
        held.asked = false;
        held.page.take()
    });
    if was.is_some() {
        schedule(context);
        context
            .events
            .emit(&Event::Accounts(AccountsEvent::Access { page: None }));
    }
}

/// Le serveur a dit ce qu'il sait faire : l'état se lit une fois par session.
fn on_capabilities(context: &CoreContext) {
    if !context.capabilities.server_has(CAPABILITY) || owner_of(context).is_none() {
        return;
    }
    if !context.with_state(|held: &mut AccessHeld| std::mem::replace(&mut held.asked, true)) {
        check_soon(context);
    }
}

/// L'app passe derrière : plus une relecture. Elle revient sur la page : l'état se relit tout de suite.
pub(crate) fn app_active(context: &CoreContext, active: bool) {
    context.with_state(|held: &mut AccessHeld| held.behind = !active);
    match page(context) {
        Some(AccountAccessPage::Blocked(_)) if active => check_soon(context),
        _ => schedule(context),
    }
}

/// Écoute le cœur, une fois, à sa naissance.
pub fn boot(context: &CoreContext) {
    let listener = context.clone();
    context.events.watch(move |event| match event {
        Event::Session(SessionEvent::Changed { .. }) => on_session(&listener),
        Event::Capabilities(CapabilitiesEvent::Changed(_)) => on_capabilities(&listener),
        _ => {}
    });
    let listener = context.clone();
    context.net.on_refused(move |refused| on_refused(&listener, refused));
}

#[cfg(test)]
#[path = "held_tests.rs"]
mod tests;
