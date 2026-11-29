//! LES PROPRIÉTAIRES des extras d'une fiche (REC-34) — `useFicheExtras` de la référence : le titre,
//! sa série quand le plan le veut, et les saisons que le plan retient (`ficheExtrasPlan`) — une
//! série : toutes celles qui en ont peut-être ; un épisode : SA saison d'abord quand elle en a,
//! sinon le reste. Le catalogue du serveur n'entre pas ici (les vidéos en ligne ont leur rangée).

use serde_json::{Map, Value, json};

use super::extras::fiche_extras_plan;
use crate::jellyfin::JellyfinError;
use crate::library::remote::detail;
use crate::library::remote::fetch::Remote;

fn value_of<T: serde::Serialize>(item: &T) -> Value {
    serde_json::to_value(item).unwrap_or(Value::Null)
}

/// Le titre, puis (selon le plan) sa série, puis ses saisons — dans cet ordre, comme la référence.
pub async fn item_extras_owners(remote: &Remote, item_id: &str) -> Result<Vec<Value>, JellyfinError> {
    let item = value_of(&detail::item(remote, item_id).await?);
    let kind = item.get("Type").and_then(Value::as_str).unwrap_or("").to_owned();
    let series_id = match kind.as_str() {
        "Series" => Some(item_id.to_owned()),
        "Episode" => item.get("SeriesId").and_then(Value::as_str).map(str::to_owned),
        _ => None,
    };
    let Some(series_id) = series_id else {
        return Ok(vec![item]);
    };
    // Une liste de saisons en panne ne coûte que leurs extras.
    let seasons: Vec<Value> = detail::seasons(remote, &series_id)
        .await
        .map(|seasons| seasons.iter().map(value_of).collect())
        .unwrap_or_default();
    let mut input = Map::new();
    input.insert("type".into(), json!(kind));
    input.insert(
        "seasonNumber".into(),
        item.get("ParentIndexNumber").cloned().unwrap_or(Value::Null),
    );
    input.insert("seasons".into(), Value::Array(seasons));
    input.insert("entries".into(), json!([]));
    input.insert("language".into(), Value::Null);
    input.insert("catalog".into(), json!(false));
    let plan = fiche_extras_plan(&input);
    let mut owners = vec![item];
    if plan.with_series
        && kind == "Episode"
        && let Ok(series) = detail::item(remote, &series_id).await
    {
        owners.push(value_of(&series));
    }
    owners.extend(plan.seasons);
    Ok(owners)
}
