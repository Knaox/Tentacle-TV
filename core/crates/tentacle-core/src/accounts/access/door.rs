//! L'accès du compte par la PORTE. Le cœur n'a pas de fuseau à lui : le
//! client le donne (`ZoneSpec`), l'heure vient de l'horloge de l'hôte.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::contract::{
    AccountAccessState, AccountConnectRefusalBody, account_access_refusal_of, account_connect_refusal_of,
};
use super::page::{self, AccountAccessPageView};
use super::rule::{AccountAccessPolicy, account_access_of, next_schedule_change};
use super::view::{AccountAccessView, account_access_view};
use crate::context::CoreContext;

/// Un changement d'heure à venir (ou passé) du fuseau.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ZoneChange {
    /// L'instant du changement (ms).
    pub at: f64,
    pub offset_minutes: f64,
}

/// Le fuseau de l'appareil (ou du serveur) : les minutes à AJOUTER à l'heure
/// UTC — `-new Date(t).getTimezoneOffset()` —, et ses changements d'heure
/// dans les jours qui viennent, par ordre croissant.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ZoneSpec {
    pub offset_minutes: f64,
    #[serde(default)]
    pub changes: Vec<ZoneChange>,
}

impl ZoneSpec {
    /// Le décalage à l'instant `ms` : celui du dernier changement passé, sinon celui de base.
    pub fn offset_at(&self, ms: f64) -> f64 {
        self.changes
            .iter()
            .rev()
            .find(|change| change.at <= ms)
            .map_or(self.offset_minutes, |change| change.offset_minutes)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AccessIntent {
    /// `accountAccessOf` : l'état d'accès d'un compte d'après sa politique Jellyfin.
    AccessOf {
        policy: AccountAccessPolicy,
        zone: ZoneSpec,
    },
    /// `accountAccessView` : ce que la page d'un compte bloqué montre.
    AccessView {
        blocked: AccountAccessState,
        zone: ZoneSpec,
    },
    /// `accountAccessRefusalOf` et `accountConnectRefusalOf` : le refus que porte un corps de réponse.
    AccessRefusal {
        #[serde(default)]
        #[ts(type = "unknown")]
        body: Value,
    },
    /// La page du compte de la session, s'il est bloqué, prête à dessiner : relue à chaque évènement `accounts/access`.
    AccessPage { lang: String, zone: ZoneSpec },
}

/// L'état d'accès, et le prochain instant où il bascule (de quoi poser un minuteur).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccessReading {
    pub access: AccountAccessState,
    #[ts(type = "number | null")]
    pub next_change: Option<f64>,
}

/// Le refus lu dans un corps : un compte bloqué, ou une connexion refusée.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AccessRefusalReading {
    /// L'état bloqué (`{ state, … }`), tel qu'il est venu.
    #[ts(type = "unknown")]
    pub blocked: Option<Value>,
    pub connect: Option<AccountConnectRefusalBody>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AccessAnswer {
    AccessOf(AccessReading),
    AccessView(Option<Box<AccountAccessView>>),
    AccessRefusal(AccessRefusalReading),
    /// `null` : le compte peut se servir de Tentacle, l'app se montre.
    AccessPage(Option<Box<AccountAccessPageView>>),
}

pub async fn handle_access(context: &CoreContext, intent: AccessIntent) -> AccessAnswer {
    #[allow(clippy::cast_precision_loss)]
    let now = context.now_ms() as f64;
    match intent {
        AccessIntent::AccessOf { policy, zone } => {
            let zone = |ms: f64| zone.offset_at(ms);
            AccessAnswer::AccessOf(AccessReading {
                access: account_access_of(&policy, now, &zone),
                next_change: next_schedule_change(&policy.access_schedules, now, &zone),
            })
        }
        AccessIntent::AccessView { blocked, zone } => {
            let zone = |ms: f64| zone.offset_at(ms);
            AccessAnswer::AccessView(account_access_view(&blocked, now, &zone).map(Box::new))
        }
        AccessIntent::AccessRefusal { body } => AccessAnswer::AccessRefusal(AccessRefusalReading {
            blocked: account_access_refusal_of(&body),
            connect: account_connect_refusal_of(&body),
        }),
        AccessIntent::AccessPage { lang, zone } => {
            AccessAnswer::AccessPage(page::read(context, &zone, &lang).await.map(Box::new))
        }
    }
}
