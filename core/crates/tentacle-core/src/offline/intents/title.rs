//! Sur la porte : GARDER UN TITRE de la bibliothèque — un film, un épisode, une saison ou
//! une série entière (leurs épisodes). Le cœur lit le titre chez Jellyfin, avec le jeton du
//! compte, en construit le lot (`title_build`) et le met en file comme `enqueue` ; l'écran
//! n'a que le titre, la variante et l'espace libre du disque (que seul l'hôte sait mesurer).
//!
//! `keepTitlePlan` dit ce que coûterait le lot (fichiers, octets) avant le geste.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::engine_handle::{device_index, enqueue_items};
use super::keep::keep_capabilities;
use super::title_build::{KeepOptions, audio_tracks, batch_size_bytes, enqueue_item_of};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::remote::fetch::Remote;
use crate::offline::engine::enqueue_types::OfflineEnqueueOutcome;
use crate::offline::rules::sync::OfflineDownloadCapabilities;
use crate::offline::rules::variants::LIGHT_PRESETS;
use crate::text::measure::size_text;

/// Le palier de l'Allégé quand l'écran n'en choisit pas (`useDownloadDialogState` : 720p).
pub const DEFAULT_LIGHT_PRESET: &str = "p720";
/// Les champs qu'un lot demande à Jellyfin.
pub(super) const FIELDS: &str = "MediaSources,MediaStreams";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineTitleIntent {
    #[serde(rename = "keepTitlePlan", rename_all = "camelCase")]
    KeepTitlePlan {
        item_id: String,
        /// `original` ou `light`.
        variant: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        preset: Option<String>,
        /// La langue de l'interface (la taille écrite).
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
    },
    #[serde(rename = "keepTitle", rename_all = "camelCase")]
    KeepTitle {
        item_id: String,
        variant: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        preset: Option<String>,
        /// L'espace libre du disque des médias, mesuré par l'hôte.
        free_bytes: i64,
        #[serde(default)]
        auto_delete_after_watch: bool,
        /// Le délai de la suppression après visionnage (minutes, 0 = aussitôt).
        #[serde(default)]
        #[ts(optional = nullable, type = "number | null")]
        auto_delete_delay_minutes: Option<i64>,
        /// La piste audio à embarquer (Allégé) ; absente : celle par défaut.
        #[serde(default)]
        #[ts(optional = nullable, type = "number | null")]
        audio_stream_index: Option<i64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
    },
}

/// Un choix de la fenêtre : sa valeur et son libellé.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineTitleChoice {
    pub id: String,
    pub label: String,
}

/// Le lot mis en file (ou refusé faute de place), avec ses tailles écrites pour le dire.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineTitleKept {
    pub outcome: OfflineEnqueueOutcome,
    pub needed_text: String,
    pub free_text: String,
}

/// Ce que garder ce titre coûterait.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineTitlePlan {
    /// Combien de fichiers (un film : 1 ; une saison : ses épisodes).
    pub count: i64,
    /// La taille connue du lot ; `null` : inconnue.
    #[ts(type = "number | null")]
    pub bytes: Option<i64>,
    /// La même, écrite (« 1,4 Go ») ; `null` : inconnue.
    pub size_text: Option<String>,
    /// Le compte peut garder l'Original ; les qualités de l'Allégé qu'il peut demander.
    pub original: bool,
    pub light_presets: Vec<OfflineTitleChoice>,
    /// Les pistes audio d'un film ou d'un épisode (vide pour une saison ou une série).
    pub audio: Vec<OfflineTitleChoice>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineTitleAnswer {
    #[serde(rename = "keepTitlePlan")]
    KeepTitlePlan(OfflineTitlePlan),
    #[serde(rename = "keepTitle")]
    KeepTitle(OfflineTitleKept),
}

fn options(variant: &str, preset: Option<String>) -> Result<KeepOptions, Refusal> {
    if variant != "original" && variant != "light" {
        return Err(Refusal("invalid_variant"));
    }
    Ok(KeepOptions {
        variant: variant.to_owned(),
        preset: preset.unwrap_or_else(|| DEFAULT_LIGHT_PRESET.to_owned()),
        auto_delete_after_watch: false,
        auto_delete_delay_minutes: 0,
        audio_stream_index: None,
    })
}

/// Les qualités de l'Allégé que le compte peut demander, dans l'ordre des paliers (« 720p »).
fn presets_of(capabilities: &OfflineDownloadCapabilities) -> Vec<OfflineTitleChoice> {
    if !capabilities.light_downloads {
        return Vec::new();
    }
    LIGHT_PRESETS
        .iter()
        .filter(|preset| capabilities.light_presets.iter().any(|id| id == preset.id))
        .map(|preset| OfflineTitleChoice {
            id: preset.id.to_owned(),
            label: format!("{}p", preset.max_height),
        })
        .collect()
}

pub(super) fn is_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Les titres à garder : le titre lui-même (film, épisode), ou les épisodes de la saison ou de
/// la série, dans leur ordre.
pub async fn titles_of(context: &CoreContext, item_id: &str) -> Result<Vec<Value>, Refusal> {
    if !is_id(item_id) {
        return Err(Refusal("invalid_item_id"));
    }
    let remote = Remote::open(context)?;
    let item: Value = remote
        .get(&remote.user_path(&format!("Items/{item_id}")), &[("Fields", FIELDS)])
        .await
        .map_err(|_| Refusal("item_unavailable"))?;
    let kind = item.get("Type").and_then(Value::as_str).unwrap_or("");
    let series = match kind {
        "Movie" | "Episode" | "Video" => return Ok(vec![item]),
        "Season" => item
            .get("SeriesId")
            .and_then(Value::as_str)
            .map(|series| (series.to_owned(), Some(item_id))),
        "Series" => Some((item_id.to_owned(), None)),
        _ => None,
    };
    let Some((series_id, season)) = series.filter(|(id, _)| is_id(id)) else {
        return Err(Refusal("offline_not_keepable"));
    };
    let user = remote.user_id.clone();
    let mut query = vec![("UserId", user.as_str()), ("Fields", FIELDS)];
    if let Some(season) = season {
        query.push(("SeasonId", season));
    }
    let body: Value = remote
        .get(&format!("/Shows/{series_id}/Episodes"), &query)
        .await
        .map_err(|_| Refusal("item_unavailable"))?;
    let episodes = body.get("Items").and_then(Value::as_array).cloned().unwrap_or_default();
    // Un épisode « manquant » (annoncé, sans fichier) n'a pas de source : rien à garder.
    Ok(episodes
        .into_iter()
        .filter(|episode| episode.get("LocationType").and_then(Value::as_str) != Some("Virtual"))
        .collect())
}

pub async fn handle(context: &CoreContext, intent: OfflineTitleIntent) -> Result<OfflineTitleAnswer, Refusal> {
    Ok(match intent {
        OfflineTitleIntent::KeepTitlePlan {
            item_id,
            variant,
            preset,
            lang,
        } => {
            let options = options(&variant, preset)?;
            let titles = titles_of(context, &item_id).await?;
            let bytes = batch_size_bytes(&titles, &options);
            // Relus chez le fournisseur (puis photographiés) : la photo seule est vide tant que
            // personne ne les a demandés — la fenêtre n'offrait plus rien (défaut A-4).
            let rights = keep_capabilities(context, true).await?.capabilities;
            // Droits inconnus (ni l'un ni l'autre) : l'Original, comme avant ; le transfert dira le refus.
            let unknown = !rights.downloads && !rights.light_downloads;
            let audio = match titles.as_slice() {
                [single] => audio_tracks(single)
                    .into_iter()
                    .map(|(index, label)| OfflineTitleChoice {
                        id: index.to_string(),
                        label,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            OfflineTitleAnswer::KeepTitlePlan(OfflineTitlePlan {
                count: i64::try_from(titles.len()).unwrap_or(i64::MAX),
                bytes,
                size_text: bytes.map(|bytes| size_text(bytes, lang.as_deref().unwrap_or("fr"))),
                original: rights.downloads || unknown,
                light_presets: presets_of(&rights),
                audio,
            })
        }
        OfflineTitleIntent::KeepTitle {
            item_id,
            variant,
            preset,
            free_bytes,
            auto_delete_after_watch,
            auto_delete_delay_minutes,
            audio_stream_index,
            lang,
        } => {
            let options = KeepOptions {
                auto_delete_after_watch,
                auto_delete_delay_minutes: auto_delete_delay_minutes.unwrap_or(0).max(0),
                audio_stream_index,
                ..options(&variant, preset)?
            };
            let titles = titles_of(context, &item_id).await?;
            let mut items: Vec<_> = titles
                .iter()
                .filter_map(|title| enqueue_item_of(title, &options))
                .collect();
            // Une saison, une série : ce que l'appareil garde déjà (complet, en route, en échec) n'est
            // pas repris, même dans une autre variante — jamais un second transfert du même titre (12/12).
            if items.iter().all(|item| item.item_id != item_id) {
                let device = device_index(context)?;
                items.retain(|item| device.keep_offered(&item.item_id));
            }
            if items.is_empty() {
                return Err(Refusal("offline_not_keepable"));
            }
            let kept: Vec<String> = items.iter().map(|item| item.item_id.clone()).collect();
            let outcome = enqueue_items(context, items, free_bytes, None)?;
            // La PHOTO de chaque titre gardé, prise par le moteur pendant le transfert (vague 4I).
            if outcome.accepted {
                crate::offline::photo::after_keep(context, kept);
            }
            let lang = lang.as_deref().unwrap_or("fr");
            OfflineTitleAnswer::KeepTitle(OfflineTitleKept {
                needed_text: size_text(outcome.needed_bytes, lang),
                free_text: size_text(outcome.free_bytes, lang),
                outcome,
            })
        }
    })
}
