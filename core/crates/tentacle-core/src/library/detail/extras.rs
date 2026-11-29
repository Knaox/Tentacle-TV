//! LES EXTRAS d'une fiche — UN carrousel par fiche (décision de Damien,
//! 14/10) : film, ses extras ; série, les siens et ceux de toutes ses saisons ;
//! épisode, ceux de SA saison s'il y en a, sinon tous les autres. Portage à
//! l'identique de `packages/shared/src/extras/ficheExtras.ts` (`ficheExtrasPlan`)
//! et de `utils/seasonExtras.ts` (`localExtrasToFetch`), prouvé par la parité
//! (`core/parity/library/fiche-extras-plan.cases.json`) ; puis la lecture des
//! extras LOCAUX chez Jellyfin (bandes-annonces locales, bonus).
//!
//! Saisons et entrées du catalogue traversent telles quelles : la règle n'en
//! lit que les compteurs, le numéro, la portée et la sorte de lecture.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use ts_rs::TS;

use crate::jellyfin::JellyfinError;
use crate::library::remote::fetch::Remote;

fn number(value: &Value, field: &str) -> Option<f64> {
    value.get(field).and_then(Value::as_f64)
}

/// `trailerScopeKey` : `s<n>` pour une saison, sinon la sorte de portée.
fn scope_key(entry: &Value) -> Option<String> {
    let scope = entry.get("scope")?;
    let kind = scope.get("kind").and_then(Value::as_str)?;
    if kind == "season" {
        let season = scope.get("season")?;
        Some(format!("s{}", season.as_f64()?))
    } else {
        Some(kind.to_owned())
    }
}

/// Une lecture que le lecteur complet relaie (YouTube, Dailymotion).
fn relayed(entry: &Value) -> bool {
    matches!(
        entry.pointer("/playback/kind").and_then(Value::as_str),
        Some("youtube" | "dailymotion")
    )
}

fn season_key(season: &Value) -> Option<String> {
    number(season, "IndexNumber").map(|n| format!("s{}", n))
}

/// La saison a-t-elle des extras SÛRS : comptés par Jellyfin, ou au catalogue.
fn season_owns(season: &Value, entries: &[&Value]) -> bool {
    let key = season_key(season);
    number(season, "LocalTrailerCount").unwrap_or(0.0) > 0.0
        || number(season, "SpecialFeatureCount").unwrap_or(0.0) > 0.0
        || season
            .get("RemoteTrailers")
            .and_then(Value::as_array)
            .is_some_and(|list| !list.is_empty())
        || key.is_some_and(|key| {
            entries
                .iter()
                .any(|entry| scope_key(entry).as_deref() == Some(key.as_str()))
        })
}

/// Une saison qui en a peut-être (compteurs absents compris).
fn season_may_own(season: &Value) -> bool {
    season.get("SpecialFeatureCount").is_none() || season_owns(season, &[])
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheExtrasPlan")]
pub struct ExtrasPlan {
    #[ts(type = "unknown[]")]
    pub seasons: Vec<Value>,
    pub with_series: bool,
    #[ts(type = "unknown")]
    pub season_only: Value,
    #[ts(type = "unknown")]
    pub catalog: Value,
}

/// Le plan du carrousel. `input` : `type`, `seasonNumber`, `seasons`, `entries`, `language`, `catalog`.
pub fn fiche_extras_plan(input: &Map<String, Value>) -> ExtrasPlan {
    let empty = Vec::new();
    let seasons = input.get("seasons").and_then(Value::as_array).unwrap_or(&empty);
    let entries = input.get("entries").and_then(Value::as_array).unwrap_or(&empty);
    let catalog_on = input.get("catalog").and_then(Value::as_bool) == Some(true);
    let language = input.get("language").cloned().unwrap_or(Value::Null);
    let relayed_entries: Vec<&Value> = if catalog_on {
        entries.iter().filter(|e| relayed(e)).collect()
    } else {
        Vec::new()
    };
    let row = |list: &[&Value]| {
        if list.is_empty() {
            Value::Null
        } else {
            json!({ "entries": list, "language": language })
        }
    };
    let plan = |seasons: Vec<Value>, with_series, season_only, catalog| ExtrasPlan {
        seasons,
        with_series,
        season_only,
        catalog,
    };
    match input.get("type").and_then(Value::as_str) {
        Some("Series") => {
            let owned = seasons.iter().filter(|s| season_may_own(s)).cloned().collect();
            return plan(owned, false, Value::Null, row(&relayed_entries));
        }
        Some("Episode") => {}
        _ => return plan(Vec::new(), false, Value::Null, row(&relayed_entries)),
    }
    let wanted = input.get("seasonNumber").and_then(Value::as_f64);
    let current = wanted.and_then(|n| seasons.iter().find(|s| number(s, "IndexNumber") == Some(n)));
    let key = current.and_then(season_key);
    let season_first = match relayed_entries.first() {
        Some(first) => key.is_some() && scope_key(first) == key,
        None => current.is_some_and(|season| season_owns(season, &[])),
    };
    if let (Some(current), true) = (current, season_first) {
        let mine: Vec<&Value> = relayed_entries
            .iter()
            .copied()
            .filter(|e| scope_key(e) == key)
            .collect();
        return plan(vec![current.clone()], false, current.clone(), row(&mine));
    }
    let all = seasons
        .iter()
        .filter(|s| {
            season_may_own(s) || (current.is_some_and(|c| std::ptr::eq(c, *s)) && season_owns(s, &relayed_entries))
        })
        .cloned()
        .collect();
    plan(all, true, Value::Null, row(&relayed_entries))
}

/// Faut-il demander ses bandes-annonces locales, ses bonus ? Un compteur à 0 : non ; absent : oui.
pub fn local_extras_to_fetch(item: Option<&Value>) -> (bool, bool) {
    let Some(item) = item.filter(|item| item.is_object()) else {
        return (false, false);
    };
    let wanted = |field| number(item, field).is_none_or(|count| count > 0.0);
    (wanted("LocalTrailerCount"), wanted("SpecialFeatureCount"))
}

/// Les extras LOCAUX de titres (série, saisons…) : bandes-annonces d'abord,
/// sans doublon, de quel titre vient chacun, et lesquels sont des bandes-annonces. Une liste en panne ne coûte que la sienne.
pub async fn local_extras(remote: &Remote, owners: &[Value]) -> Result<Value, JellyfinError> {
    let mut local: Vec<Value> = Vec::new();
    let mut owner_of = Map::new();
    let mut trailer_ids: Vec<String> = Vec::new();
    for owner in owners {
        let Some(id) = owner.get("Id").and_then(Value::as_str) else {
            continue;
        };
        let (trailers, features) = local_extras_to_fetch(Some(owner));
        for (wanted, kind) in [(trailers, "LocalTrailers"), (features, "SpecialFeatures")] {
            if !wanted {
                continue;
            }
            let list: Vec<Value> = remote
                .get(&remote.user_path(&format!("Items/{id}/{kind}")), &[])
                .await
                .unwrap_or_default();
            for item in list {
                let Some(item_id) = item.get("Id").and_then(Value::as_str).map(str::to_owned) else {
                    continue;
                };
                if owner_of.contains_key(&item_id) {
                    continue;
                }
                if kind == "LocalTrailers" {
                    trailer_ids.push(item_id.clone());
                }
                owner_of.insert(item_id, Value::from(id));
                local.push(item);
            }
        }
    }
    Ok(json!({ "local": local, "ownerOf": owner_of, "trailerIds": trailer_ids }))
}
