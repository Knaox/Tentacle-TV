//! « UNE NOTIFICATION LUE OU BALAYÉE N'IMPORTE OÙ EST LUE PARTOUT » — l'accord entre le centre de notifications du SYSTÈME
//! (iOS, Android) et le serveur. L'app dit ce que le système montre et fait ce qu'on lui répond ; la règle est ici.
//!
//! - Le FILET, au retour de l'app : une notification que CE téléphone a vue dans son centre et qui n'y est plus a été balayée ou
//!   ouverte, donc lue. Rien d'autre n'est marqué : une push jamais vue ici ne l'est jamais.
//! - L'autre sens : ce que le serveur dit LU quitte le centre de ce téléphone, et s'oublie du relevé.
//! - La pastille de l'icône suit le nombre de non lues, avec ou sans la capacité `notifications.pushSync`.
//! - Un ordre qui part PENDANT le démarrage insiste : la séance n'est pas encore ouverte, et rien ne le redirait.
//! - Le compte qu'on quitte emporte son relevé, et le téléphone cesse de recevoir ses notifications (`PushesLeft`).

use std::collections::BTreeSet;
use std::future::Future;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::{CommunityEvent, notifications};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::freshness::{Subject, stale};
use crate::session::{SessionEvent, SessionMode};

/// Le relevé des notifications vues sur ce téléphone. La clé est celle de l'app d'avant : elle ne se renomme pas.
const KNOWN_KEY: &str = "tentacle_push_presented";
/// Un centre du système plein n'en montre pas plus.
const KNOWN_MAX: usize = 64;
const CAPABILITY: &str = "notifications.pushSync";
/// Combien des dernières notifications du serveur disent ce qui est lu.
const LATEST: u32 = 20;
const INSIST_MS: [u64; 3] = [800, 2_500, 8_000];
/// Entre deux comptes, il n'y a personne un court instant : ce n'est pas un départ.
const GONE_AFTER_MS: u64 = 1_500;

/// Une notification que le centre du système montre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PresentedPush {
    /// Le nom que le système lui donne, pour la retirer.
    pub request_id: String,
    /// Son identifiant sur le serveur, si elle en porte un.
    #[serde(default)]
    pub notification_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PushSync {
    /// À retirer du centre du système : lues ailleurs.
    pub withdraw: Vec<String>,
    /// La pastille de l'icône ; `null` : le serveur n'a pas répondu, elle ne bouge pas.
    pub badge: Option<u32>,
}

fn ids_of(presented: &[PresentedPush]) -> BTreeSet<&str> {
    let ids = presented.iter().filter_map(|one| one.notification_id.as_deref());
    ids.filter(|id| !id.is_empty()).collect()
}

/// Ce qui a quitté le centre depuis le dernier relevé. PUR.
pub fn swept<'a>(known: &'a [String], presented: &[PresentedPush]) -> Vec<&'a str> {
    let now = ids_of(presented);
    let mut said = BTreeSet::new();
    known
        .iter()
        .map(String::as_str)
        .filter(|id| !now.contains(id) && said.insert(*id))
        .collect()
}

/// Ce qui est lu ailleurs. Une notification hors de la liste lue (trop ancienne) reste ; plus aucune non lue : tout ce qui vient
/// du serveur part. PUR.
pub fn to_withdraw<'a>(presented: &'a [PresentedPush], latest: &Value, unread: Option<u32>) -> Vec<&'a PresentedPush> {
    let read = |id: &str| {
        latest.as_array().into_iter().flatten().any(|row| {
            row.get("id").and_then(Value::as_str) == Some(id) && row.get("read").and_then(Value::as_bool) == Some(true)
        })
    };
    let known = |one: &&PresentedPush| {
        let id = one.notification_id.as_deref().filter(|id| !id.is_empty());
        id.is_some_and(|id| unread == Some(0) || read(id))
    };
    presented.iter().filter(known).collect()
}

async fn known(context: &CoreContext) -> Vec<String> {
    let raw = context.services.store.get(KNOWN_KEY).await.ok().flatten();
    let read = raw.and_then(|raw| serde_json::from_str::<Vec<Value>>(&raw).ok());
    let mut ids: Vec<String> = read
        .into_iter()
        .flatten()
        .filter_map(|id| id.as_str().map(str::to_owned))
        .collect();
    ids.drain(..ids.len().saturating_sub(KNOWN_MAX));
    ids
}

async fn remember(context: &CoreContext, mut ids: Vec<String>) {
    ids.drain(..ids.len().saturating_sub(KNOWN_MAX));
    let _ = context.services.store.set_json(KNOWN_KEY, &ids).await;
}

/// Insiste un peu, puis renonce : la prochaine ouverture refera.
pub async fn insist<T, F: Future<Output = Result<T, Refusal>>>(
    context: &CoreContext,
    mut ask: impl FnMut() -> F,
) -> Result<T, Refusal> {
    for delay in INSIST_MS {
        if let Ok(done) = ask().await {
            return Ok(done);
        }
        context.timers.wait(delay).await;
    }
    ask().await
}

/// L'accord. `presented` : `None` si le système n'a pas répondu — ce n'est pas un centre vide, on n'en tire rien.
/// `returning` : l'app revient ou s'ouvre, c'est le moment du filet.
pub async fn sync(context: &CoreContext, presented: Option<&[PresentedPush]>, returning: bool) -> PushSync {
    let served = context.capabilities.server_has(CAPABILITY);
    if let Some(presented) = presented.filter(|_| served && returning) {
        let before = known(context).await;
        let now = ids_of(presented).into_iter().map(str::to_owned).collect();
        remember(context, now).await;
        let gone = swept(&before, presented);
        for id in &gone {
            let _ = notifications::mark_read(context, Some(id)).await;
        }
        if !gone.is_empty() {
            stale::after(context, &[Subject::Notifications]);
        }
    }
    let badge = notifications::unread_count(context).await.ok();
    let shown = presented.filter(|shown| served && !ids_of(shown).is_empty());
    let mut withdraw = Vec::new();
    if let Some(shown) = shown {
        let latest = match badge {
            Some(0) => Value::Null,
            _ => notifications::list(context, LATEST).await.unwrap_or_default(),
        };
        let gone = to_withdraw(shown, &latest, badge);
        if !gone.is_empty() {
            // Retirées par nous : le filet ne les « marquera » pas lues une seconde fois.
            let mut left = known(context).await;
            left.retain(|id| !gone.iter().any(|one| one.notification_id.as_deref() == Some(id)));
            remember(context, left).await;
        }
        withdraw = gone.into_iter().map(|one| one.request_id.clone()).collect();
    }
    PushSync { withdraw, badge }
}

/// Reçue app ouverte : vue sur ce téléphone, même si elle a quitté le centre au prochain relevé.
pub async fn received(context: &CoreContext, notification_id: &str) {
    if notification_id.is_empty() || !context.capabilities.server_has(CAPABILITY) {
        return;
    }
    let mut ids = known(context).await;
    ids.retain(|id| id != notification_id);
    ids.push(notification_id.to_owned());
    remember(context, ids).await;
}

/// Touchée ou balayée : lue partout. Elle a pu LANCER l'app.
pub async fn seen(context: &CoreContext, notification_id: &str) -> Result<(), Refusal> {
    insist(context, || notifications::mark_read(context, Some(notification_id))).await
}

/// Dit au serveur où joindre cet appareil. Perdue au démarrage, l'inscription attendrait le lancement suivant.
pub async fn register(context: &CoreContext, token: &str, platform: &str) -> Result<(), Refusal> {
    insist(context, || {
        crate::accounts::handheld::push::register(context, token, platform)
    })
    .await
}

/// Le mode de la dernière séance connue.
#[derive(Default)]
struct Watched(Option<SessionMode>);

/// Plus personne sur cet appareil, alors qu'un compte y était. Un compte suivi d'un autre garde l'inscription : le serveur la
/// rend au suivant.
pub fn boot(context: &CoreContext) {
    let watching = context.clone();
    context.events.watch(move |event| {
        let Event::Session(SessionEvent::Changed { session }) = event else {
            return;
        };
        let mode = session.as_ref().map(|view| view.mode);
        let before = watching.with_state(|watched: &mut Watched| std::mem::replace(&mut watched.0, mode));
        if before != Some(SessionMode::Server) || mode.is_some() {
            return;
        }
        let context = watching.clone();
        watching.tasks.spawn(async move {
            context.timers.wait(GONE_AFTER_MS).await;
            if context.session.mode().is_some() {
                return;
            }
            let _ = context.services.store.remove(KNOWN_KEY).await;
            context.events.emit(&Event::Community(CommunityEvent::PushesLeft));
        });
    });
}
