//! Les DTO du « Jellyfin local », dans la FORME de Jellyfin : le titre gardé (`meta/<id>/item.json`),
//! sa série (`series.json`) et sa saison (`season.json`) photographiées avec lui, et les listes que
//! les écrans demandent en ligne (saisons, épisodes, titres par identifiants ou par personne). Les
//! données du compte (`UserData`) sont celles de l'APPAREIL : la progression locale, jamais celle
//! figée dans la photo.

use serde_json::{Map, Value, json};

use super::index::Kept;
use crate::offline::engine::files::Volume;
use crate::offline::engine::paths::safe_join;
use crate::offline::rules::js_date::js_date_to_iso_string;

/// Ce que l'appareil garde, lu une fois pour une réponse.
pub struct Local {
    pub volume: Volume,
    pub kept: Vec<Kept>,
}

impl Local {
    /// Un fichier JSON de la photo, `None` s'il manque ou ne se lit pas.
    pub fn json(&self, rel: &str) -> Option<Value> {
        let target = safe_join(&self.volume, rel).ok()?;
        let bytes = self.volume.files.read_bytes(&target).ok()?;
        serde_json::from_slice(&bytes).ok().filter(Value::is_object)
    }

    pub fn find(&self, item_id: &str) -> Option<&Kept> {
        self.kept.iter().find(|kept| kept.item_id == item_id)
    }

    /// Les épisodes gardés d'une série (d'une saison si elle est donnée), dans l'ordre de diffusion.
    pub fn episodes_of(&self, series_id: &str, season_id: Option<&str>) -> Vec<&Kept> {
        let mut episodes: Vec<&Kept> = self
            .kept
            .iter()
            .filter(|kept| kept.series_id.as_deref() == Some(series_id))
            .filter(|kept| season_id.is_none_or(|season| kept.season_id.as_deref() == Some(season)))
            .collect();
        episodes.sort_by_key(|kept| {
            (
                kept.parent_index_number.unwrap_or(i64::MAX),
                kept.index_number.unwrap_or(i64::MAX),
            )
        });
        episodes
    }

    /// Le DTO d'un titre gardé : sa photo, sinon ce que la base en sait ; ses données du compte LOCALES.
    pub fn item_dto(&self, kept: &Kept) -> Value {
        let mut dto = self
            .json(&format!("meta/{}/item.json", kept.item_id))
            .unwrap_or_else(|| minimal(kept));
        user_data(&mut dto, kept);
        dto
    }

    /// Le DTO d'une SÉRIE dont l'appareil garde des épisodes.
    pub fn series_dto(&self, series_id: &str) -> Option<Value> {
        let episodes = self.episodes_of(series_id, None);
        let first = episodes.first()?;
        let mut dto = episodes
            .iter()
            .find_map(|kept| self.json(&format!("meta/{}/series.json", kept.item_id)))
            .unwrap_or_else(|| json!({ "Id": series_id, "Type": "Series", "Name": first.series_name }));
        let mut seasons: Vec<&str> = episodes.iter().filter_map(|kept| kept.season_id.as_deref()).collect();
        seasons.dedup();
        set(&mut dto, "ChildCount", json!(seasons.len()));
        set(&mut dto, "RecursiveItemCount", json!(episodes.len()));
        folder_user_data(&mut dto, &episodes);
        Some(dto)
    }

    /// Le DTO d'une SAISON dont l'appareil garde des épisodes.
    pub fn season_dto(&self, season_id: &str) -> Option<Value> {
        let episodes: Vec<&Kept> = self
            .kept
            .iter()
            .filter(|kept| kept.season_id.as_deref() == Some(season_id))
            .collect();
        let first = episodes.first()?;
        let mut dto = episodes
            .iter()
            .find_map(|kept| self.json(&format!("meta/{}/season.json", kept.item_id)))
            .unwrap_or_else(|| {
                json!({
                    "Id": season_id,
                    "Type": "Season",
                    "IndexNumber": first.parent_index_number,
                    "Name": first.parent_index_number.map(|n| format!("Saison {n}")),
                })
            });
        if let Some(series) = &first.series_id {
            set(&mut dto, "SeriesId", json!(series));
        }
        if let Some(name) = &first.series_name {
            set(&mut dto, "SeriesName", json!(name));
        }
        set(&mut dto, "ChildCount", json!(episodes.len()));
        set(&mut dto, "RecursiveItemCount", json!(episodes.len()));
        folder_user_data(&mut dto, &episodes);
        Some(dto)
    }

    /// Un titre, une série ou une saison, par son identifiant.
    pub fn any_dto(&self, item_id: &str) -> Option<Value> {
        if let Some(kept) = self.find(item_id) {
            return Some(self.item_dto(kept));
        }
        self.series_dto(item_id)
            .or_else(|| self.season_dto(item_id))
            .or_else(|| self.person_dto(item_id))
    }

    /// Une PERSONNE citée par un titre gardé (nom, photo) — la biographie n'est pas gardée.
    pub fn person_dto(&self, person_id: &str) -> Option<Value> {
        self.kept.iter().find_map(|kept| {
            let item = self.json(&format!("meta/{}/item.json", kept.item_id))?;
            let person = people(&item).find(|person| text(person, "Id") == Some(person_id))?;
            let mut dto = json!({ "Id": person_id, "Type": "Person", "Name": person.get("Name") });
            if let Some(tag) = text(person, "PrimaryImageTag") {
                set(&mut dto, "ImageTags", json!({ "Primary": tag }));
            }
            Some(dto)
        })
    }

    /// Les titres gardés où figure une personne (sa filmographie hors ligne).
    pub fn with_person(&self, person_id: &str) -> Vec<Value> {
        self.kept
            .iter()
            .filter_map(|kept| {
                let item = self.json(&format!("meta/{}/item.json", kept.item_id))?;
                people(&item)
                    .any(|person| text(person, "Id") == Some(person_id))
                    .then(|| self.item_dto(kept))
            })
            .collect()
    }

    /// Les saisons gardées d'une série, dans l'ordre.
    pub fn seasons_of(&self, series_id: &str) -> Vec<Value> {
        let mut seen: Vec<&str> = Vec::new();
        for kept in self.episodes_of(series_id, None) {
            if let Some(season) = kept.season_id.as_deref()
                && !seen.contains(&season)
            {
                seen.push(season);
            }
        }
        seen.into_iter().filter_map(|season| self.season_dto(season)).collect()
    }
}

impl Local {
    /// Les passages gardés d'un titre : le contrat résolu de la photo, sinon les chapitres de son DTO.
    pub fn segments(&self, item_id: &str) -> crate::playback::segments::PlaybackSegmentsResponse {
        use crate::offline::rules::local_playback::{OfflineLocalSegmentsItem, resolve_local_segments_payload};
        let raw = self.json(&format!("meta/{item_id}/segments.json"));
        let item: Option<OfflineLocalSegmentsItem> = self
            .json(&format!("meta/{item_id}/item.json"))
            .and_then(|dto| serde_json::from_value(dto).ok());
        resolve_local_segments_payload(raw.as_ref(), item_id, item.as_ref())
    }
}

/// Une page de Jellyfin (`Items`, `TotalRecordCount`).
pub fn page(items: Vec<Value>) -> Value {
    json!({ "TotalRecordCount": items.len(), "StartIndex": 0, "Items": items })
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

fn people(item: &Value) -> impl Iterator<Item = &Value> {
    item.get("People").and_then(Value::as_array).into_iter().flatten()
}

fn set(dto: &mut Value, key: &str, value: Value) {
    if let Some(object) = dto.as_object_mut() {
        object.insert(key.to_owned(), value);
    }
}

/// Ce que la base sait d'un titre sans photo (gardé avant elle, ou photo échouée).
fn minimal(kept: &Kept) -> Value {
    let episode = kept.is_episode();
    json!({
        "Id": kept.item_id,
        "Type": if episode { "Episode" } else { "Movie" },
        "Name": kept.title,
        "SeriesId": kept.series_id,
        "SeriesName": kept.series_name,
        "SeasonId": kept.season_id,
        "IndexNumber": kept.index_number,
        "ParentIndexNumber": kept.parent_index_number,
        "RunTimeTicks": kept.runtime_ticks,
    })
}

/// La progression LOCALE posée dans `UserData` (le reste — favori, nombre de lectures — gardé).
#[allow(clippy::cast_precision_loss)]
fn user_data(dto: &mut Value, kept: &Kept) {
    let runtime = dto
        .get("RunTimeTicks")
        .and_then(Value::as_f64)
        .or(kept.runtime_ticks.map(|ticks| ticks as f64));
    let Some(object) = dto.as_object_mut() else { return };
    let data = object.entry("UserData").or_insert_with(|| Value::Object(Map::new()));
    let Some(data) = data.as_object_mut() else { return };
    let position = if kept.played { 0 } else { kept.position_ticks.max(0) };
    data.insert("PlaybackPositionTicks".into(), json!(position));
    data.insert("Played".into(), json!(kept.played));
    let count = data.get("PlayCount").and_then(Value::as_i64).unwrap_or(0);
    data.insert(
        "PlayCount".into(),
        json!(if kept.played { count.max(1) } else { count }),
    );
    match runtime.filter(|runtime| *runtime > 0.0 && position > 0) {
        Some(runtime) => data.insert("PlayedPercentage".into(), json!(position as f64 / runtime * 100.0)),
        None => data.remove("PlayedPercentage"),
    };
    if let Some(iso) = kept.updated_at.and_then(|at| js_date_to_iso_string(at as f64)) {
        data.insert("LastPlayedDate".into(), json!(iso));
    }
}

/// Les données du compte d'une série ou d'une saison : vue si tous ses épisodes gardés le sont.
fn folder_user_data(dto: &mut Value, episodes: &[&Kept]) {
    let unplayed = episodes.iter().filter(|kept| !kept.played).count();
    let Some(object) = dto.as_object_mut() else { return };
    let data = object.entry("UserData").or_insert_with(|| Value::Object(Map::new()));
    if let Some(data) = data.as_object_mut() {
        data.insert("UnplayedItemCount".into(), json!(unplayed));
        data.insert("Played".into(), json!(unplayed == 0 && !episodes.is_empty()));
        data.insert("PlaybackPositionTicks".into(), json!(0));
    }
}
