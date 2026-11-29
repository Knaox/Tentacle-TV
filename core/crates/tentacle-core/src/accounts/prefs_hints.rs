//! Les rappels masqués — le premier document du compte, gardé où le registre
//! le dit (`account.preferences`) : la route du serveur, ou le compte chez
//! Jellyfin (et l'appareil s'il refuse).

use serde_json::{Value, json};

use super::direct::{checked_hint, direct_hints, direct_set_hint};
use super::hints::{DismissedHints, read_hints_response};
use super::prefs::{
    ACCOUNT_PREF_DOCUMENTS, Keeper, PrefDocument, keeper, put_server, read_pref_document, store_account,
};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::TentacleError;

const HINTS: PrefDocument = ACCOUNT_PREF_DOCUMENTS[0];

/// Les marques ne valent que pour un rappel masqué (ce que le client gardait).
fn marks_of_dismissed(mut hints: DismissedHints) -> DismissedHints {
    let dismissed = hints.dismissed.clone();
    hints.marks.retain(|hint, _| dismissed.contains(&hint.as_str()));
    hints
}

/// Les rappels que le compte a masqués « pour de bon ».
pub async fn account_hints(context: &CoreContext) -> Result<DismissedHints, Refusal> {
    match keeper(context)? {
        Keeper::Server => match context.tentacle()?.get::<Value>(HINTS.server_path).await {
            Ok(response) => Ok(marks_of_dismissed(read_hints_response(&response))),
            // Un serveur d'avant cette route : rien de masqué, et il ne sait rien retenir.
            Err(TentacleError::NotFound) => Ok(DismissedHints {
                dismissed: Vec::new(),
                marks: Default::default(),
                known: Vec::new(),
            }),
            Err(error) => Err(error.into()),
        },
        Keeper::Account => Ok(direct_hints(read_pref_document(context, &HINTS).await?.as_ref())),
    }
}

/// Masque (`dismissed`) ou réaffiche UN rappel ; rend la liste complète.
pub async fn set_account_hint(
    context: &CoreContext,
    hint: &str,
    dismissed: bool,
    mark: Option<&str>,
) -> Result<DismissedHints, Refusal> {
    let hint = checked_hint(hint, mark).map_err(|refusal| Refusal(refusal.code()))?;
    match keeper(context)? {
        Keeper::Server => {
            let mut body = json!({ "dismissed": dismissed });
            if let Some(mark) = mark {
                body["mark"] = json!(mark);
            }
            let response = put_server(context, &format!("{}/{hint}", HINTS.server_path), &body).await?;
            Ok(marks_of_dismissed(read_hints_response(&response)))
        }
        Keeper::Account => {
            let stored = read_pref_document(context, &HINTS).await?;
            let next =
                direct_set_hint(stored.as_ref(), hint, dismissed, mark).map_err(|refusal| Refusal(refusal.code()))?;
            store_account(context, HINTS.name, next.as_ref()).await?;
            Ok(direct_hints(next.as_ref()))
        }
    }
}
