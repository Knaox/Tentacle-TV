//! La fiche locale d'un titre : ce que la base en sait (`item_meta`), et où
//! elle est rangée sur le disque (`meta/<itemId>/`).
//!
//! Portage de `core/meta.ts` (offline-core). L'orchestration de la photo de
//! fiche vit ailleurs ; ici, seulement la table et les chemins.

use rusqlite::{Connection, OptionalExtension, params};

use super::db::DbResult;
use super::error::EngineResult;
use super::files::Volume;
use super::paths::{media_file_exists, safe_join};

/// Version du CONTENU de la photo de fiche.
///
/// 2 = DTO enrichi (Chapters, Overview, MediaStreams…) et `segments.json` brut.
/// 3 = `segments.json` au CONTRAT RÉSOLU v1 (réponse du résolveur du serveur).
/// 4 = le contrat porte `libraryId` : sans lui, une règle « avant la fin » par
///     bibliothèque ne s'applique pas hors ligne.
/// 5 = `series.json` et `season.json` enrichis (genres, casting, studios).
/// 6 = la bibliothèque d'origine porte son NOM et son type de collection
///     (`library_name`, `library_type`) : le filtre du catalogue hors ligne.
/// 7 = la photo prise PAR LE MOTEUR (vague 4I) : `item.json` lu avec le compte, les photos des
///     personnes (`meta/people/<id>.jpg`), les planches trickplay, les passages résolus.
///
/// Une photo d'une version antérieure reste lisible ; la réparation la
/// reprend au prochain démarrage en ligne.
pub const CURRENT_META_VERSION: i64 = 7;

/// Ce que la base sait d'un titre, posé à la mise en file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaSpec {
    pub item_id: String,
    /// `movie` ou `episode`.
    pub kind: String,
    pub series_id: Option<String>,
    pub season_id: Option<String>,
    pub library_id: Option<String>,
    pub runtime_ticks: Option<i64>,
    pub title: Option<String>,
    pub series_name: Option<String>,
    /// Numéro d'épisode — tri du catalogue hors ligne.
    pub index_number: Option<i64>,
    /// Numéro de saison — regroupement « série · saison ».
    pub parent_index_number: Option<i64>,
}

/// Écrit ou met à jour la ligne de catalogue.
///
/// `COALESCE` sur les titres et les numéros : une nouvelle mise en file qui
/// ne les porte pas ne doit pas effacer ce qu'on savait déjà.
pub fn upsert_item_meta(db: &Connection, spec: &MetaSpec, now_ms: i64) -> DbResult<()> {
    db.execute(
        "INSERT INTO item_meta (item_id, kind, series_id, season_id, library_id,
                            runtime_ticks, title, series_name,
                            index_number, parent_index_number, created_at, updated_at)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
     ON CONFLICT(item_id) DO UPDATE SET
       kind = excluded.kind,
       series_id = excluded.series_id,
       season_id = excluded.season_id,
       library_id = excluded.library_id,
       runtime_ticks = excluded.runtime_ticks,
       title = COALESCE(excluded.title, item_meta.title),
       series_name = COALESCE(excluded.series_name, item_meta.series_name),
       index_number = COALESCE(excluded.index_number, item_meta.index_number),
       parent_index_number = COALESCE(excluded.parent_index_number, item_meta.parent_index_number),
       updated_at = excluded.updated_at",
        params![
            spec.item_id,
            spec.kind,
            spec.series_id,
            spec.season_id,
            spec.library_id,
            spec.runtime_ticks,
            spec.title,
            spec.series_name,
            spec.index_number,
            spec.parent_index_number,
            now_ms,
            now_ms
        ],
    )?;
    Ok(())
}

/// Relit la fiche de catalogue, posée à la mise en file.
pub fn get_spec(db: &Connection, item_id: &str) -> DbResult<Option<MetaSpec>> {
    db.query_row(
        "SELECT item_id, kind, series_id, season_id, library_id, runtime_ticks, title,
              series_name, index_number, parent_index_number
       FROM item_meta WHERE item_id = ?",
        params![item_id],
        |row| {
            Ok(MetaSpec {
                item_id: row.get("item_id")?,
                kind: row.get("kind")?,
                series_id: row.get("series_id")?,
                season_id: row.get("season_id")?,
                library_id: row.get("library_id")?,
                runtime_ticks: row.get("runtime_ticks")?,
                title: row.get("title")?,
                series_name: row.get("series_name")?,
                index_number: row.get("index_number")?,
                parent_index_number: row.get("parent_index_number")?,
            })
        },
    )
    .optional()
}

/// Enregistre des octets sous la racine, dossiers créés au besoin. `false` :
/// chemin refusé ou disque qui refuse — jamais une erreur, l'appelant fait
/// de son mieux.
pub fn save_bytes(volume: &Volume, rel: &str, bytes: &[u8]) -> bool {
    let write = || -> EngineResult<()> {
        let target = safe_join(volume, rel)?;
        volume.files.mkdirp(&volume.files.dirname(&target))?;
        volume.files.write_bytes(&target, bytes)?;
        Ok(())
    };
    write().is_ok()
}

/// La photo de fiche est-elle déjà là (`item.json`) ?
pub fn snapshot_exists(volume: &Volume, item_id: &str) -> bool {
    media_file_exists(volume, &format!("meta/{item_id}/item.json"))
}

/// L'affiche VERTICALE de la série est-elle là ?
///
/// Elle illustre les groupes « série · saison » du catalogue hors ligne. Les
/// titres gardés avant son ajout ne l'ont pas — d'où la reprise de la photo
/// par la réparation.
pub fn series_primary_exists(volume: &Volume, item_id: &str) -> bool {
    media_file_exists(volume, &format!("meta/{item_id}/series-primary.jpg"))
}

/// Version de la photo enregistrée (0 si jamais posée, ou titre inconnu).
pub fn meta_version(db: &Connection, item_id: &str) -> DbResult<i64> {
    let version: Option<i64> = db
        .query_row(
            "SELECT COALESCE(meta_version, 0) AS v FROM item_meta WHERE item_id = ?",
            params![item_id],
            |row| row.get("v"),
        )
        .optional()?;
    Ok(version.unwrap_or(0))
}

/// Marque la photo comme faite, avec le résumé de ce qui a réussi.
pub fn mark_snapshot_done(db: &Connection, item_id: &str, images_state: &str, now_ms: i64) -> DbResult<()> {
    db.execute(
        "UPDATE item_meta SET images_state = ?, meta_version = ?, updated_at = ? WHERE item_id = ?",
        params![images_state, CURRENT_META_VERSION, now_ms, item_id],
    )?;
    Ok(())
}

/// La bibliothèque d'un titre (préférences de pistes hors ligne).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryRef {
    pub id: String,
    /// Le nom Jellyfin de la bibliothèque (« Animés »), tel qu'on le filtre hors ligne.
    pub name: Option<String>,
    /// `CollectionType` Jellyfin (`movies`, `tvshows`…) — l'icône de la puce.
    pub collection_type: Option<String>,
}

pub fn set_library(db: &Connection, item_id: &str, library: &LibraryRef) -> DbResult<()> {
    db.execute(
        "UPDATE item_meta SET library_id = ?, library_name = ?, library_type = ? WHERE item_id = ?",
        params![library.id, library.name, library.collection_type, item_id],
    )?;
    Ok(())
}
