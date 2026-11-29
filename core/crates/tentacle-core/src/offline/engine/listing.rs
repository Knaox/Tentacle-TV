//! Lectures composées pour l'interface : la liste des titres gardés par un
//! compte (titres dénormalisés compris), l'état par titre pour les badges de
//! fiche, et la bascule « supprimer après visionnage » — portée par le CLAIM,
//! donc par compte.
//!
//! Portage de `core/listing.ts` (offline-core). Les noms qui traversent sont
//! ceux d'aujourd'hui (`camelCase`).

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::db::DbResult;
use super::rows::{FILE_COLS, OfflineFile, map_file_row};
use super::subs::parse_specs;

/// Le genre d'un titre gardé. Les titres de MUSIQUE n'y sont pas
/// (`music_meta`, v11) : Octave a sa liste.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineKind {
    Movie,
    Episode,
}

impl OfflineKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Episode => "episode",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "movie" => Some(Self::Movie),
            "episode" => Some(Self::Episode),
            _ => None,
        }
    }
}

/// Une entrée telle que la page la consomme : la ligne de `files` (sans la
/// liste interne des side-cars), puis ce que le titre, le claim et la
/// progression du compte en disent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineListEntry {
    #[serde(flatten)]
    #[ts(flatten)]
    pub file: OfflineFile,
    /// Sous-titres PRÉVUS pour ce titre. À comparer à `subtitlesDone`, qui dit
    /// combien sont réellement sur le disque : un serveur lent à extraire une
    /// piste la faisait manquer sans que rien ne le signale.
    pub subtitles_expected: i64,
    pub title: Option<String>,
    pub series_name: Option<String>,
    pub kind: Option<OfflineKind>,
    pub series_id: Option<String>,
    pub season_id: Option<String>,
    /// La bibliothèque Jellyfin d'origine (Films, Séries, Animés…) : le filtre du catalogue local.
    pub library_id: Option<String>,
    /// Son nom Jellyfin et son type de collection (`movies`, `tvshows`…) ; `null` sur une photo ancienne.
    pub library_name: Option<String>,
    pub library_type: Option<String>,
    /// Numéros d'épisode et de saison : regroupement et tri du catalogue local.
    #[ts(type = "number | null")]
    pub index_number: Option<i64>,
    #[ts(type = "number | null")]
    pub parent_index_number: Option<i64>,
    /// Durée, affichée sur les vignettes d'épisode.
    #[ts(type = "number | null")]
    pub runtime_ticks: Option<i64>,
    pub auto_delete_after_watch: bool,
    /// Délai après visionnage avant suppression (minutes, 0 = immédiat).
    pub auto_delete_delay_minutes: i64,
    /// Échéance de suppression (epoch SECONDES), posée quand le titre est vu.
    #[ts(type = "number | null")]
    pub delete_scheduled_at: Option<i64>,
    /// Progression locale de CE compte — la coche « vu » et la barre des
    /// vignettes du catalogue hors ligne. Hors ligne, il n'y a aucun DTO du
    /// serveur à interroger : cette liste est la seule voie.
    pub played: bool,
    pub position_ticks: i64,
    /// Date d'ajout du fichier (epoch MILLISECONDES) — les « derniers ajoutés ».
    pub created_at: i64,
    /// Dernière écriture de la progression de CE compte (epoch MILLISECONDES),
    /// `null` sans lecture — l'ordre de « Reprendre ». ⚠️ `deleteScheduledAt`
    /// est en SECONDES.
    #[ts(type = "number | null")]
    pub last_played_at: Option<i64>,
    /// Pause EXPLICITE (jamais relevée toute seule) ou pause SYSTÈME (réseau,
    /// Wi-Fi seulement — relevée dès que les conditions reviennent).
    pub paused_by_user: bool,
}

const EXTRA_COLS: &str = "item_meta.title, item_meta.series_name, item_meta.kind, item_meta.series_id,
   item_meta.season_id, item_meta.library_id, item_meta.library_name, item_meta.library_type,
   item_meta.index_number, item_meta.parent_index_number,
   item_meta.runtime_ticks, claims.auto_delete_after_watch,
   claims.auto_delete_delay_minutes, claims.delete_scheduled_at,
   playback_state.played, playback_state.position_ticks,
   files.created_at, playback_state.updated_at AS last_played_at, files.paused_by_user";

/// Progression du PROPRIÉTAIRE DU CLAIM, jamais d'un autre compte : deux
/// personnes partagent le même fichier et n'en sont pas au même endroit.
const PLAYBACK_JOIN: &str = "LEFT JOIN playback_state
     ON playback_state.item_id = files.item_id
    AND playback_state.jellyfin_user_id = claims.jellyfin_user_id";

/// `kind` porte un `CHECK` en base : une autre valeur est une incohérence
/// entre le code et le schéma — on échoue, avec le nom de la colonne.
fn kind_of(row: &Row<'_>) -> DbResult<Option<OfflineKind>> {
    let value: Option<String> = row.get("kind")?;
    value
        .map(|value| OfflineKind::parse(&value).ok_or_else(|| rusqlite::Error::InvalidColumnName("kind".to_owned())))
        .transpose()
}

/// Booléen rangé en 0 / 1.
fn flag(row: &Row<'_>, column: &str) -> DbResult<bool> {
    Ok(row.get::<_, i64>(column)? != 0)
}

fn map_entry(row: &Row<'_>) -> DbResult<OfflineListEntry> {
    let file = map_file_row(row)?;
    let subtitles_expected = file.subtitles_json.as_deref().map_or(0, |json| parse_specs(json).len());
    Ok(OfflineListEntry {
        subtitles_expected: i64::try_from(subtitles_expected).unwrap_or(i64::MAX),
        file,
        title: row.get("title")?,
        series_name: row.get("series_name")?,
        kind: kind_of(row)?,
        series_id: row.get("series_id")?,
        season_id: row.get("season_id")?,
        library_id: row.get("library_id")?,
        library_name: row.get("library_name")?,
        library_type: row.get("library_type")?,
        index_number: row.get("index_number")?,
        parent_index_number: row.get("parent_index_number")?,
        runtime_ticks: row.get("runtime_ticks")?,
        auto_delete_after_watch: flag(row, "auto_delete_after_watch")?,
        auto_delete_delay_minutes: row.get("auto_delete_delay_minutes")?,
        delete_scheduled_at: row.get("delete_scheduled_at")?,
        // Jointure EXTERNE : un titre jamais ouvert n'a pas de ligne de
        // progression, et SQLite rend alors NULL.
        played: row.get::<_, Option<i64>>("played")?.unwrap_or(0) != 0,
        position_ticks: row.get::<_, Option<i64>>("position_ticks")?.unwrap_or(0),
        created_at: row.get("created_at")?,
        last_played_at: row.get("last_played_at")?,
        paused_by_user: flag(row, "paused_by_user")?,
    })
}

pub fn list_for_user(db: &Connection, user_id: &str) -> DbResult<Vec<OfflineListEntry>> {
    let mut statement = db.prepare(&format!(
        "SELECT {FILE_COLS}, {EXTRA_COLS} FROM files
       JOIN claims ON claims.file_id = files.id
       LEFT JOIN item_meta ON item_meta.item_id = files.item_id
       {PLAYBACK_JOIN}
       WHERE claims.jellyfin_user_id = ?
         AND NOT EXISTS (SELECT 1 FROM music_meta WHERE music_meta.item_id = files.item_id)
       ORDER BY files.created_at DESC, files.id DESC"
    ))?;
    statement.query_map(params![user_id], map_entry)?.collect()
}

/// État d'un titre pour CE compte, pour le badge de fiche : le fichier
/// complet en priorité, sinon le transfert le plus récent.
pub fn state_for_item(db: &Connection, user_id: &str, item_id: &str) -> DbResult<Option<OfflineListEntry>> {
    db.query_row(
        &format!(
            "SELECT {FILE_COLS}, {EXTRA_COLS} FROM files
       JOIN claims ON claims.file_id = files.id
       LEFT JOIN item_meta ON item_meta.item_id = files.item_id
       {PLAYBACK_JOIN}
       WHERE claims.jellyfin_user_id = ? AND files.item_id = ?
       ORDER BY CASE files.status WHEN 'complete' THEN 0 ELSE 1 END,
                CASE files.variant WHEN 'original' THEN 0 ELSE 1 END,
                files.created_at DESC
       LIMIT 1"
        ),
        params![user_id, item_id],
        map_entry,
    )
    .optional()
}

/// Bascule et délai d'auto-suppression d'un claim.
///
/// Trois comportements, et chacun évite une surprise :
///  - COUPÉ remet TOUT à zéro, échéance comprise ;
///  - ALLUMÉ avec une échéance déjà posée et un délai changé REBASE :
///    l'échéance reste ancrée au moment du visionnage d'origine, pas à
///    maintenant ;
///  - ALLUMÉ sur un titre DÉJÀ vu et sans échéance planifie depuis
///    maintenant — jamais de suppression immédiate pour avoir coché une case
///    après coup.
pub fn set_auto_delete(
    db: &Connection,
    user_id: &str,
    file_id: i64,
    enabled: bool,
    delay_minutes: i64,
    now_ms: i64,
) -> DbResult<()> {
    if !enabled {
        db.execute(
            "UPDATE claims SET auto_delete_after_watch = 0, auto_delete_delay_minutes = 0,
              delete_scheduled_at = NULL
       WHERE jellyfin_user_id = ? AND file_id = ?",
            params![user_id, file_id],
        )?;
        return Ok(());
    }

    let delay = delay_minutes.max(0);
    let current: Option<(Option<i64>, i64, String)> = db
        .query_row(
            "SELECT c.delete_scheduled_at, c.auto_delete_delay_minutes, f.item_id
       FROM claims c JOIN files f ON f.id = c.file_id
       WHERE c.jellyfin_user_id = ? AND c.file_id = ?",
            params![user_id, file_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((scheduled, old_delay, item_id)) = current else {
        return Ok(());
    };

    let delay_seconds = delay.saturating_mul(60);
    let new_scheduled = if let Some(scheduled) = scheduled {
        Some(
            scheduled
                .saturating_sub(old_delay.saturating_mul(60))
                .saturating_add(delay_seconds),
        )
    } else {
        let played: Option<i64> = db
            .query_row(
                "SELECT played FROM playback_state WHERE jellyfin_user_id = ? AND item_id = ?",
                params![user_id, item_id],
                |row| row.get(0),
            )
            .optional()?;
        played
            .is_some_and(|played| played != 0)
            .then(|| now_ms.div_euclid(1000).saturating_add(delay_seconds))
    };

    db.execute(
        "UPDATE claims SET auto_delete_after_watch = 1, auto_delete_delay_minutes = ?,
            delete_scheduled_at = ?
     WHERE jellyfin_user_id = ? AND file_id = ?",
        params![delay, new_scheduled, user_id, file_id],
    )?;
    Ok(())
}
