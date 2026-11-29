//! Les préférences du compte par la PORTE : les rappels masqués, et un
//! document par son nom — dans les deux modes, sans que le client sache
//! lequel (`accounts::prefs`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::hints::DismissedHints;
use super::pref_shapes::{account_pref_shape, read_shaped_pref, write_shaped_pref};
use super::prefs::{account_pref_document, read_pref_document, write_pref_document};
use super::prefs_hints::{account_hints, set_account_hint};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Un document du compte qui n'est pas de ceux que le cœur connaît.
pub const REFUSAL_PREF_DOCUMENT_UNKNOWN: &str = "accounts_pref_document_unknown";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AccountPrefsIntent {
    /// Les rappels que le compte a masqués « pour de bon ».
    Hints,
    /// Masquer (`dismissed`) ou réafficher UN rappel ; `mark` : ce que le masquage retient.
    SetHint {
        hint: String,
        dismissed: bool,
        #[serde(default)]
        #[ts(optional)]
        mark: Option<String>,
    },
    /// Lire un document de préférences du compte (`home-layout`, `reco`, `playback`…).
    PrefRead { document: String },
    /// Écrire un document de préférences du compte.
    PrefWrite {
        document: String,
        #[ts(type = "unknown")]
        value: Value,
    },
}

/// Un document de préférences ; `value` absente : le compte n'en a pas.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AccountPrefValue {
    #[ts(type = "unknown")]
    pub value: Option<Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AccountPrefsAnswer {
    Hints(DismissedHints),
    SetHint(DismissedHints),
    PrefRead(AccountPrefValue),
    PrefWrite(AccountPrefValue),
}

pub async fn handle_prefs(context: &CoreContext, intent: AccountPrefsIntent) -> Result<AccountPrefsAnswer, Refusal> {
    let known = |name: &str| account_pref_document(name).ok_or(Refusal(REFUSAL_PREF_DOCUMENT_UNKNOWN));
    Ok(match intent {
        AccountPrefsIntent::Hints => AccountPrefsAnswer::Hints(account_hints(context).await?),
        AccountPrefsIntent::SetHint { hint, dismissed, mark } => {
            AccountPrefsAnswer::SetHint(set_account_hint(context, &hint, dismissed, mark.as_deref()).await?)
        }
        // Un document qui a sa forme ici se lit comme la route du serveur le rend, dans les deux modes.
        AccountPrefsIntent::PrefRead { document } => AccountPrefsAnswer::PrefRead(AccountPrefValue {
            value: match account_pref_shape(&document) {
                Some(shape) => Some(read_shaped_pref(context, shape).await?),
                None => read_pref_document(context, known(&document)?).await?,
            },
        }),
        AccountPrefsIntent::PrefWrite { document, value } => AccountPrefsAnswer::PrefWrite(AccountPrefValue {
            value: Some(match account_pref_shape(&document) {
                Some(shape) => write_shaped_pref(context, shape, &value).await?,
                None => write_pref_document(context, known(&document)?, &value).await?,
            }),
        }),
    })
}
