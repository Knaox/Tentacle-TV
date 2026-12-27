//! LES RECOMMANDATIONS, telles qu'on les règle : quatre interrupteurs, l'équilibre, et les tendances. Le document `reco`
//! du serveur s'écrit d'un bloc : il est relu avant chaque écriture, et ce qu'on n'y règle pas (les plateformes
//! choisies) repart tel qu'il était. En direct, rien : Jellyfin n'a pas ce profil.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::accounts::prefs::{account_pref_document, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::title_gate::external_titles_allowed;
use crate::session::SessionMode;

const TRENDING: &str = "reco.trending";
/// Les défauts du serveur (`DEFAULT_RECO_SETTINGS`) : tout allumé, un équilibre de 70 (100 : le plus sûr).
const BALANCE: f64 = 70.0;
/// Champs de la route du serveur, qui ne se renomment pas : montrer des titres que la bibliothèque n'a pas, et
/// « une extension sait en donner ».
const OUTSIDE: &str = "includeVigie";
const OUTSIDE_SERVED: &str = "vigieAvailable";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HandheldReco {
    pub personalized: bool,
    /// Des titres hors de la bibliothèque ; `null` : aucune extension ne sait en donner ici.
    pub outside_library: Option<bool>,
    pub community: bool,
    pub share_history: bool,
    /// De 0 (aventureux) à 100 (sûr).
    pub balance: f64,
    /// Les tendances dans « Pour vous » ; `null` : ce serveur n'en a pas.
    pub trending: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "setting", content = "value", rename_all = "camelCase")]
#[ts(export)]
pub enum HandheldRecoChange {
    Personalized(bool),
    OutsideLibrary(bool),
    Community(bool),
    ShareHistory(bool),
    Balance(f64),
    Trending(bool),
}

/// Le document du serveur ; `None` : ce mode n'en a pas.
async fn document(context: &CoreContext) -> Result<Option<Value>, Refusal> {
    if context.session.mode() != Some(SessionMode::Server) {
        return Ok(None);
    }
    let document = account_pref_document("reco").ok_or(Refusal("accounts_pref_document_unknown"))?;
    read_pref_document(context, document).await
}

/// Les réglages eux-mêmes : dans leur enveloppe, ou à nu.
fn fields(document: &Value) -> &Value {
    document
        .get("settings")
        .filter(|inner| inner.is_object())
        .unwrap_or(document)
}

fn flag(settings: &Value, name: &str) -> bool {
    settings.get(name).and_then(Value::as_bool).unwrap_or(true)
}

pub async fn read(context: &CoreContext) -> Result<Option<HandheldReco>, Refusal> {
    let Some(document) = document(context).await? else {
        return Ok(None);
    };
    let settings = fields(&document);
    // Un serveur d'avant ne le dit pas : les extensions allumées répondent.
    let outside = match document.get(OUTSIDE_SERVED).and_then(Value::as_bool) {
        Some(served) => served,
        None => external_titles_allowed(context).await,
    };
    Ok(Some(HandheldReco {
        personalized: flag(settings, "personalized"),
        outside_library: outside.then(|| flag(settings, OUTSIDE)),
        community: flag(settings, "community"),
        share_history: flag(settings, "shareHistory"),
        balance: settings
            .get("explorationBalance")
            .and_then(Value::as_f64)
            .unwrap_or(BALANCE),
        trending: context
            .capabilities
            .server_has(TRENDING)
            .then(|| flag(settings, "trendingNow")),
    }))
}

/// Le document à écrire : l'ancien, un champ changé. PUR.
fn changed(document: &Value, change: &HandheldRecoChange) -> Value {
    use HandheldRecoChange as C;
    let mut body = fields(document).clone();
    if !body.is_object() {
        body = json!({ "personalized": true, "community": true, "shareHistory": true, "explorationBalance": BALANCE });
        body[OUTSIDE] = json!(true);
    }
    match change {
        C::Personalized(on) => body["personalized"] = json!(on),
        C::OutsideLibrary(on) => body[OUTSIDE] = json!(on),
        C::Community(on) => body["community"] = json!(on),
        C::ShareHistory(on) => body["shareHistory"] = json!(on),
        #[allow(clippy::cast_possible_truncation)]
        C::Balance(value) => body["explorationBalance"] = json!(value.clamp(0.0, 100.0).round() as i64),
        C::Trending(on) => body["trendingNow"] = json!(on),
    }
    body
}

pub async fn set(context: &CoreContext, change: HandheldRecoChange) -> Result<(), Refusal> {
    let current = document(context).await?.ok_or(Refusal("no_server"))?;
    let document = account_pref_document("reco").ok_or(Refusal("accounts_pref_document_unknown"))?;
    write_pref_document(context, document, &changed(&current, &change)).await?;
    Ok(())
}
