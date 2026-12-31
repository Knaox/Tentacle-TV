//! UNE VUE À L'ÉCRAN, avec la patience d'une ouverture : la lire et la surveiller, insister un peu quand l'app s'ouvre à peine,
//! et dire quoi faire si l'extension ne répond pas. Et ce qu'elle OFFRE de faire, qui n'est vrai qu'au moment où elle le dit.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::patience::patiently;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::pages::reading::{self, ViewAsk};
use crate::extensions::pages::request::ViewClientContext;
use crate::extensions::pages::watch;
use crate::extensions::views::{ViewAction, ViewDocument};

/// Le serveur se tait : la vue fraîche viendra d'elle-même à son retour, on redemande à ce pas tant que l'écran l'attend.
const AGAIN_MS: u32 = 8_000;
const SILENT: &str = "server_unavailable";
/// Au-delà, l'extension ne répond pas : le geste part, c'est elle qui dira non.
const OFFER_PATIENCE_MS: u64 = 5_000;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtHoldAsk")]
pub struct HoldAsk {
    pub plugin_id: String,
    pub path: String,
    #[serde(default)]
    pub state: BTreeMap<String, String>,
    pub client: ViewClientContext,
}

/// Une vue tenue, ou pourquoi elle ne l'est pas.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtHeldView")]
pub struct HeldView {
    /// Son numéro (`viewRestate`, `viewUnwatch`, les évènements) ; absent avec `code`.
    pub handle: Option<u32>,
    pub view: Option<Box<ViewDocument>>,
    /// Le code du refus.
    pub code: Option<String>,
    /// Quand redemander de soi-même, sans que rien ne bouge à l'écran ; `null` : seulement si on le demande.
    pub again_ms: Option<u32>,
}

pub async fn hold(context: &CoreContext, ask: &HoldAsk) -> HeldView {
    let watched = patiently(context, || {
        watch::watch(context, &ask.plugin_id, &ask.path, &ask.state, &ask.client)
    });
    match watched.await {
        Ok((handle, view)) => HeldView {
            handle: Some(handle),
            view: Some(Box::new(view)),
            ..HeldView::default()
        },
        Err(Refusal(code)) => HeldView {
            code: Some(code.to_owned()),
            again_ms: (code == SILENT).then_some(AGAIN_MS),
            ..HeldView::default()
        },
    }
}

/// Le même geste dans cette vue : son nom, et ce qu'il fait.
fn same_offer(view: &ViewDocument, action: &ViewAction) -> Option<ViewAction> {
    let wanted = serde_json::to_value(&action.action).ok()?;
    let shown = serde_json::to_value(view).ok()?;
    search(&shown, &action.id, &wanted)
}

fn search(value: &Value, id: &str, wanted: &Value) -> Option<ViewAction> {
    match value {
        Value::Array(items) => items.iter().find_map(|item| search(item, id, wanted)),
        Value::Object(fields) => {
            let same = fields.get("id").and_then(Value::as_str) == Some(id) && fields.get("do") == Some(wanted);
            let here = same.then(|| serde_json::from_value(value.clone()).ok()).flatten();
            here.or_else(|| fields.values().find_map(|child| search(child, id, wanted)))
        }
        _ => None,
    }
}

/// Une offre montrée de mémoire peut mentir (« demander » ce qui l'est déjà) : la même, dans ce que l'extension dit
/// maintenant ; `None` : elle n'y est plus, il n'y a rien à faire. L'extension ne répond pas : l'offre telle qu'on la voit.
pub async fn offer(context: &CoreContext, ask: &HoldAsk, action: ViewAction) -> Option<ViewAction> {
    let asked = ViewAsk::new(&ask.plugin_id, &ask.path, &ask.state, &ask.client);
    let read = reading::read(context, &asked, true);
    match context.timers.timeout(OFFER_PATIENCE_MS, read).await {
        Ok(Ok(read)) => same_offer(&read.view, &action),
        _ => Some(action),
    }
}
