//! Sur la porte : LA FEUILLE « Garder hors ligne » d'un téléphone (`offline/keeping`). `keepSheet` lit chez
//! Jellyfin le film, l'épisode, sa saison ou sa série, et dit ce qu'on peut en garder ICI ; `keepTitles` met en file
//! les titres cochés. (`keepTitlePlan` et `keepTitle` sont ceux du bureau, dont le lecteur lit tout.)

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::engine_handle::{device_index, enqueue_items};
use super::keep::keep_capabilities;
use super::title::{FIELDS, is_id};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::remote::fetch::Remote;
use crate::offline::engine::enqueue_types::OfflineEnqueueOutcome;
use crate::offline::keeping::choice::{OfflineKeepChoice, entry_of};
use crate::offline::keeping::device::OfflineKeepDevice;
use crate::offline::keeping::sheet::{OfflineKeepScope, OfflineKeepSheet, SheetAsk, sheet};
use crate::text::measure::size_text;

/// Le titre demandé ne se lit pas : réseau, droit, titre disparu.
const UNAVAILABLE: Refusal = Refusal("item_unavailable");
const NOT_KEEPABLE: Refusal = Refusal("offline_not_keepable");
/// Combien de titres une seule lecture demande : au-delà, l'adresse devient trop longue.
const AT_ONCE: usize = 50;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum OfflineKeepSheetIntent {
    KeepSheet {
        /// Le film, l'épisode, la saison ou la série d'où part la demande.
        item_id: String,
        /// Ce qu'on veut garder ; absent : ce qui a été touché.
        #[serde(default)]
        #[ts(optional = nullable)]
        scope: Option<OfflineKeepScope>,
        device: OfflineKeepDevice,
        lang: String,
    },
    KeepTitles {
        /// Les titres cochés (`OfflineKeepTitle.itemId`).
        item_ids: Vec<String>,
        choice: OfflineKeepChoice,
        device: OfflineKeepDevice,
        /// L'espace libre, mesuré par l'app.
        free_bytes: i64,
        lang: String,
    },
}

/// Le lot mis en file, ou refusé en bloc faute de place : rien n'est alors gardé.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeptTitles {
    pub outcome: OfflineEnqueueOutcome,
    pub needed_text: String,
    pub free_text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineKeepSheetAnswer {
    KeepSheet(Box<OfflineKeepSheet>),
    KeepTitles(Box<OfflineKeptTitles>),
}

fn text<'a>(item: &'a Value, key: &str) -> Option<&'a str> {
    item.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

fn items_of(body: &Value) -> Vec<Value> {
    let items = body.get("Items").and_then(Value::as_array).cloned().unwrap_or_default();
    // Un épisode annoncé, sans fichier : rien à garder.
    items
        .into_iter()
        .filter(|item| text(item, "LocationType") != Some("Virtual"))
        .collect()
}

async fn one(remote: &Remote, item_id: &str) -> Result<Value, Refusal> {
    let path = remote.user_path(&format!("Items/{item_id}"));
    remote.get(&path, &[("Fields", FIELDS)]).await.map_err(|_| UNAVAILABLE)
}

async fn episodes(remote: &Remote, series_id: &str) -> Result<Vec<Value>, Refusal> {
    let query = [("UserId", remote.user_id.as_str()), ("Fields", FIELDS)];
    let body: Value = remote
        .get(&format!("/Shows/{series_id}/Episodes"), &query)
        .await
        .map_err(|_| UNAVAILABLE)?;
    Ok(items_of(&body))
}

/// Une saison se reconnaît à son NUMÉRO : Jellyfin lui donne parfois plusieurs identifiants, et filtrer sur
/// l'identifiant n'en prendrait que la moitié.
fn season_of(item: &Value) -> Option<i64> {
    let key = if text(item, "Type") == Some("Season") {
        "IndexNumber"
    } else {
        "ParentIndexNumber"
    };
    item.get(key).and_then(Value::as_i64)
}

/// Ce que la demande désigne : la portée retenue, et ses titres dans leur ordre.
async fn titles(
    remote: &Remote,
    asked: &Value,
    wanted: Option<OfflineKeepScope>,
) -> Result<(OfflineKeepScope, Vec<Value>), Refusal> {
    let kind = text(asked, "Type").unwrap_or("");
    let (own, series_id) = match kind {
        "Movie" | "Video" => return Ok((OfflineKeepScope::Title, vec![asked.clone()])),
        "Episode" => (OfflineKeepScope::Title, text(asked, "SeriesId")),
        "Season" => (OfflineKeepScope::Season, text(asked, "SeriesId")),
        "Series" => (OfflineKeepScope::Series, text(asked, "Id")),
        _ => return Err(NOT_KEEPABLE),
    };
    let scope = wanted.filter(|_| kind != "Series").unwrap_or(own);
    let Some(series_id) = series_id.filter(|id| is_id(id) && scope != OfflineKeepScope::Title) else {
        return if own == OfflineKeepScope::Title {
            Ok((OfflineKeepScope::Title, vec![asked.clone()]))
        } else {
            Err(NOT_KEEPABLE)
        };
    };
    let mut found = episodes(remote, series_id).await?;
    if scope == OfflineKeepScope::Season {
        let season = season_of(asked);
        let season_id = text(asked, if kind == "Season" { "Id" } else { "SeasonId" });
        found.retain(|episode| match season {
            Some(number) => season_of(episode) == Some(number),
            None => text(episode, "SeasonId") == season_id,
        });
    }
    Ok((scope, found))
}

/// Les titres cochés, relus chez Jellyfin dans l'ordre où ils ont été cochés.
async fn read_all(remote: &Remote, item_ids: &[String]) -> Result<Vec<Value>, Refusal> {
    let mut found = Vec::new();
    for ids in item_ids.chunks(AT_ONCE) {
        let joined = ids.join(",");
        let query = [("Ids", joined.as_str()), ("Fields", FIELDS)];
        let body: Value = remote
            .get(&remote.user_path("Items"), &query)
            .await
            .map_err(|_| UNAVAILABLE)?;
        found.extend(items_of(&body));
    }
    let place = |item: &Value| item_ids.iter().position(|id| Some(id.as_str()) == text(item, "Id"));
    found.sort_by_key(place);
    Ok(found)
}

async fn keep(
    context: &CoreContext,
    item_ids: Vec<String>,
    choice: OfflineKeepChoice,
    device: OfflineKeepDevice,
    free_bytes: i64,
    lang: &str,
) -> Result<OfflineKeptTitles, Refusal> {
    if item_ids.iter().any(|id| !is_id(id)) {
        return Err(Refusal("invalid_item_id"));
    }
    let titles = read_all(&Remote::open(context)?, &item_ids).await?;
    // Déjà là ou en route, même dans une autre version : jamais un second transfert du même titre.
    let on_device = device_index(context)?;
    let items: Vec<_> = titles
        .iter()
        .filter_map(|title| entry_of(title, &choice, device))
        .filter(|item| on_device.keep_offered(&item.item_id))
        .collect();
    if items.is_empty() {
        return Err(NOT_KEEPABLE);
    }
    let kept: Vec<String> = items.iter().map(|item| item.item_id.clone()).collect();
    let outcome = enqueue_items(context, items, free_bytes, None)?;
    if outcome.accepted {
        // La fiche, les affiches et les passages de chaque titre, pris pendant son transfert.
        crate::offline::photo::after_keep(context, kept);
    }
    Ok(OfflineKeptTitles {
        needed_text: size_text(outcome.needed_bytes, lang),
        free_text: size_text(outcome.free_bytes, lang),
        outcome,
    })
}

pub async fn handle(context: &CoreContext, intent: OfflineKeepSheetIntent) -> Result<OfflineKeepSheetAnswer, Refusal> {
    Ok(match intent {
        OfflineKeepSheetIntent::KeepSheet {
            item_id,
            scope,
            device,
            lang,
        } => {
            if !is_id(&item_id) {
                return Err(Refusal("invalid_item_id"));
            }
            let remote = Remote::open(context)?;
            let asked = one(&remote, &item_id).await?;
            let (scope, titles) = titles(&remote, &asked, scope).await?;
            let rights = keep_capabilities(context, true).await?.capabilities;
            let on_device = device_index(context)?;
            OfflineKeepSheetAnswer::KeepSheet(Box::new(sheet(&SheetAsk {
                asked: &asked,
                scope,
                titles: &titles,
                device,
                rights: &rights,
                on_device: &on_device,
                lang: &lang,
            })))
        }
        OfflineKeepSheetIntent::KeepTitles {
            item_ids,
            choice,
            device,
            free_bytes,
            lang,
        } => OfflineKeepSheetAnswer::KeepTitles(Box::new(
            keep(context, item_ids, choice, device, free_bytes, &lang).await?,
        )),
    })
}
