//! LES AVIS DE L'ADMINISTRATEUR, un seul à la fois : la clé d'administration de Jellyfin en panne, le serveur à mettre à jour, la
//! clé TMDB qui manque, les nouveautés d'un serveur plus récent — dans cet ordre. Portage de `noticePolicy.ts` et de
//! `useClientNotice.ts`.
//!
//! Le moteur lit, choisit, écrit les phrases et retient ce qu'on en a fait ; l'app dessine `appUpdate/notices` et dit le geste.
//! Fermé ou effacé, un avis ne revient pas de la session. « Ne plus afficher » est une préférence du COMPTE : l'avis cède la
//! place à la phrase qui le confirme, avec « Annuler ».

mod held;
mod read;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::AppUpdateEvent;
use crate::accounts::set_account_hint;
use crate::context::CoreContext;
use crate::door::Event;
use crate::text::said::Said;
use held::Held;

/// Le temps de lire un avis qui s'efface seul. L'app le suspend sous le doigt, ou quand un lecteur d'écran est actif.
const STAYS_MS: u32 = 6_000;
/// Au-delà, un avis qui ne répond pas n'en retient pas d'autres.
const SETTLE_CAP_MS: u64 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum AdminNoticeId {
    AdminKey,
    ServerUpdate,
    TmdbKey,
    ServerNews,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum AdminNoticeIcon {
    Server,
    Key,
    Check,
}

/// L'avis à montrer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub struct AdminNotice {
    pub id: AdminNoticeId,
    pub icon: AdminNoticeIcon,
    /// Une panne que seul un geste répare.
    pub blocking: bool,
    /// Il vient d'être masqué pour de bon : ceci le confirme, `label` est « Annuler ».
    pub confirms: bool,
    pub title: Option<Said>,
    pub lines: Vec<Said>,
    pub label: Said,
    /// La page de l'administration web qui le règle.
    pub path: Option<String>,
    /// « Ne plus afficher », si le serveur sait le retenir.
    pub dismiss: Option<Said>,
    /// Il s'efface seul au bout de ce temps ; `null` : il reste.
    pub stays_ms: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "appUpdate/")]
pub struct AdminNotices {
    pub notice: Option<AdminNotice>,
    /// Tout a répondu, ou trop tardé : ce qui attendait son tour derrière peut venir.
    pub settled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum AdminNoticeGesture {
    /// La croix, le temps écoulé, ou la page ouverte.
    Close,
    /// « Ne plus afficher ».
    Dismiss,
    /// « Annuler ».
    Undo,
}

fn tell(context: &CoreContext) {
    let view = context.read_state(Held::view);
    context.events.emit(&Event::AppUpdate(AppUpdateEvent::Notices { view }));
}

/// Lit ce que les avis savent de cette session. `silent` : ceux que cette app ne montre jamais.
pub fn follow(context: &CoreContext, min_server: String, silent: Vec<AdminNoticeId>) {
    let turn = context.with_state(|held: &mut Held| held.restart(silent.clone()));
    tell(context);
    let reading = context.clone();
    context.tasks.spawn(async move {
        let facts = read::read(&reading, &min_server, &silent).await;
        if reading.with_state(|held: &mut Held| held.learn(turn, facts)) {
            tell(&reading);
        }
    });
    let waiting = context.clone();
    context.timers.after(SETTLE_CAP_MS, move || {
        if waiting.with_state(|held: &mut Held| held.give_up(turn)) {
            tell(&waiting);
        }
    });
}

pub async fn act(context: &CoreContext, gesture: AdminNoticeGesture) {
    let order = context.with_state(|held: &mut Held| held.act(gesture));
    tell(context);
    let Some(order) = order else { return };
    let kept = set_account_hint(context, order.hint, order.dismissed, order.mark.as_deref()).await;
    if kept.is_err() && order.dismissed {
        context.with_state(Held::not_kept);
        tell(context);
    }
}
