//! UN TITRE PRÊT sur la page « Sur cet appareil » : un film, ou une série entière sur une ligne. PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::kept::{KeptSeries, as_catalog, size_of};
use super::words::{self, OfflinePhraseValue};
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineVariant;
use crate::offline::rules::catalog::{KeptLine, group_watch_state, kept_line, series_key_of_entry, watch_state_of};
use crate::text::measure::size_text;

/// Un titre prêt, ou une série gardée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineReadyRow {
    pub key: String,
    pub item_id: String,
    /// Où mène la ligne : la fiche du film, ou celle de la série ; `null` : une série sans identifiant.
    pub detail_id: Option<String>,
    /// La clé de la page de la série ; `null` : un film.
    pub series_key: Option<String>,
    pub title: String,
    pub episodes: i64,
    /// `null` : la série en mêle plusieurs.
    pub variant: Option<OfflineVariant>,
    pub preset: Option<String>,
    pub size_text: String,
    /// Sa part de ce que prennent les titres, de 0 à 1.
    pub share: f64,
    pub watched: bool,
    /// La part vue, en pour cent ; `null` : pas entamé.
    pub percent: Option<f64>,
    /// Ce que lit le bouton : le film, ou l'épisode à reprendre.
    pub play_item_id: String,
    pub files: Vec<i64>,
    pub auto_delete: bool,
    pub auto_delete_delay_minutes: i64,
    /// Quand il s'effacera (epoch, secondes) ; `null` : rien de prévu.
    pub delete_scheduled_at: Option<i64>,
    /// Chaque titre de la ligne, dans l'ordre : saison, numéro.
    pub titles: Vec<OfflineReadyTitle>,
    /// Ce que dit la ligne : sa version ou ses épisodes, son poids, déjà vu.
    pub note: Vec<OfflinePhraseValue>,
    /// Son affiche, sur le disque (chemin relatif à la racine) ; `null` : aucune.
    pub poster: Option<String>,
}

impl OfflineReadyRow {
    fn said(mut self) -> Self {
        self.note = words::ready_note(&self);
        self
    }
}

/// Un titre prêt, seul ou parmi les épisodes d'une série.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineReadyTitle {
    pub file_id: i64,
    pub item_id: String,
    pub name: KeptLine,
    pub size_text: String,
    pub watched: bool,
    pub percent: Option<f64>,
    /// Les sous-titres prévus et pas encore là : ils se rattrapent au retour en ligne.
    pub subtitles_missing: i64,
}

fn ready_title(entry: &OfflineListEntry, lang: &str) -> OfflineReadyTitle {
    let arrived = entry.file.subtitles_done.unwrap_or(entry.subtitles_expected);
    OfflineReadyTitle {
        file_id: entry.file.id,
        item_id: entry.file.item_id.clone(),
        name: words::handheld_line(kept_line(entry, true)),
        size_text: size_text(size_of(entry), lang),
        watched: entry.played,
        percent: as_catalog(entry).and_then(|entry| watch_state_of(&entry).percent),
        subtitles_missing: (entry.subtitles_expected - arrived).max(0),
    }
}

/// Une part, de 0 à 1.
pub fn share(size: i64, total: i64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let share = if total > 0 { size as f64 / total as f64 } else { 0.0 };
    share
}

pub fn film_row(entry: &OfflineListEntry, total: i64, lang: &str) -> OfflineReadyRow {
    let watch = as_catalog(entry).map(|entry| watch_state_of(&entry));
    OfflineReadyRow {
        key: format!("file:{}", entry.file.id),
        item_id: entry.file.item_id.clone(),
        detail_id: Some(entry.file.item_id.clone()),
        series_key: None,
        title: kept_line(entry, false).title,
        episodes: 0,
        variant: Some(entry.file.variant),
        preset: entry.file.preset.clone(),
        size_text: size_text(size_of(entry), lang),
        share: share(size_of(entry), total),
        watched: entry.played,
        percent: watch.and_then(|watch| watch.percent),
        play_item_id: entry.file.item_id.clone(),
        files: vec![entry.file.id],
        auto_delete: entry.auto_delete_after_watch,
        auto_delete_delay_minutes: entry.auto_delete_delay_minutes,
        delete_scheduled_at: entry.delete_scheduled_at,
        titles: vec![ready_title(entry, lang)],
        note: Vec::new(),
        poster: None,
    }
    .said()
}

pub fn series_row(series: &KeptSeries, total: i64, lang: &str) -> OfflineReadyRow {
    let first = &series.episodes[0];
    let same = |test: &dyn Fn(&OfflineListEntry) -> bool| series.episodes.iter().all(test);
    let one_variant = same(&|entry| entry.file.variant == first.file.variant && entry.file.preset == first.file.preset);
    let catalog: Vec<_> = series.episodes.iter().filter_map(as_catalog).collect();
    let one_rule = same(&|entry| {
        entry.auto_delete_after_watch && entry.auto_delete_delay_minutes == first.auto_delete_delay_minutes
    });
    OfflineReadyRow {
        key: format!("series:{}", series.key),
        item_id: first.file.item_id.clone(),
        detail_id: series.series_id.clone(),
        series_key: catalog.first().map(series_key_of_entry),
        title: series.name.clone(),
        episodes: i64::try_from(series.episodes.len()).unwrap_or(i64::MAX),
        variant: one_variant.then_some(first.file.variant),
        preset: first.file.preset.clone().filter(|_| one_variant),
        size_text: size_text(series.size, lang),
        share: share(series.size, total),
        watched: group_watch_state(&catalog).watched,
        percent: None,
        play_item_id: series.next.clone().unwrap_or_else(|| first.file.item_id.clone()),
        files: series.episodes.iter().map(|entry| entry.file.id).collect(),
        auto_delete: one_rule,
        auto_delete_delay_minutes: first.auto_delete_delay_minutes,
        delete_scheduled_at: series
            .episodes
            .iter()
            .filter_map(|entry| entry.delete_scheduled_at)
            .min(),
        titles: series.episodes.iter().map(|entry| ready_title(entry, lang)).collect(),
        note: Vec::new(),
        poster: None,
    }
    .said()
}
