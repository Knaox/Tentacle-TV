//! La VERSION du fichier d'un titre de la bibliothèque (vague 4K, K-6) : le serveur a remplacé le
//! fichier d'un titre gardé (une meilleure qualité, même élément Jellyfin) — sa taille exacte n'est
//! plus celle de la copie. La nouvelle version se garde À CÔTÉ de l'ancienne (sa propre ligne de
//! `files`, son propre fichier) : l'ancienne reste lisible jusqu'à ce que la nouvelle soit complète,
//! puis la tenue à jour la retire (`octave::offline::sync_plan`, règle 3).
//!
//! Sans palier de schéma : un titre de musique n'a qu'une source (`media_source_id` = son identifiant
//! d'item, que rien ne lit pour lui — son média se tire de `source_path`) ; une version de plus la
//! distingue par la taille annoncée (`<item>@<taille>`), et son fichier porte la même marque.

use rusqlite::{Connection, params};

use crate::octave::offline::sync_plan::source_version_of;
use crate::offline::engine::db::DbResult;

/// Ce qui distingue la version à garder : rien (la première copie d'un titre, comme toujours), ou
/// la taille annoncée d'un fichier qui en remplace un autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceVersion(pub Option<i64>);

impl SourceVersion {
    pub fn media_source_id(self, item_id: &str) -> String {
        match self.0 {
            Some(size) => format!("{item_id}@{size}"),
            None => item_id.to_owned(),
        }
    }

    /// Le fichier d'une version de plus : `audio-original-<taille>.<ext>` (celui d'avant ne bouge pas).
    pub fn file_stem(self) -> String {
        match self.0 {
            Some(size) => format!("audio-original-{size}"),
            None => "audio-original".to_owned(),
        }
    }
}

/// La version d'une ligne déjà là, d'après son `media_source_id`.
fn version_of(item_id: &str, media_source_id: &str) -> SourceVersion {
    let size = media_source_id
        .strip_prefix(item_id)
        .and_then(|rest| rest.strip_prefix('@'))
        .and_then(|size| size.parse::<i64>().ok());
    SourceVersion(size)
}

/// La version sous laquelle garder l'ORIGINAL de ce titre, dont le serveur annonce `expected_size` :
/// la ligne qui porte déjà cette taille (on s'y accroche) ; sinon, si une copie d'une AUTRE taille
/// est là (pas une copie annulée : elle se réactive avec la taille d'aujourd'hui), une version de
/// plus ; sinon la première copie, comme toujours.
pub fn original_version(db: &Connection, item_id: &str, expected_size: Option<i64>) -> DbResult<SourceVersion> {
    let Some(wanted) = expected_size.filter(|size| *size > 0) else {
        return Ok(SourceVersion(None));
    };
    let mut statement = db.prepare(
        "SELECT media_source_id, expected_size, status FROM files
         WHERE item_id = ? AND variant = 'original' ORDER BY id",
    )?;
    let rows: Vec<(String, Option<i64>, String)> = statement
        .query_map(params![item_id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<DbResult<_>>()?;
    if let Some((source, _, _)) = rows.iter().find(|(_, size, _)| *size == Some(wanted)) {
        return Ok(version_of(item_id, source));
    }
    let replaced = rows
        .iter()
        .any(|(_, size, status)| status != "canceled" && size.is_some_and(|size| size > 0));
    Ok(SourceVersion(replaced.then_some(wanted)))
}

/// La version sous laquelle garder l'ALLÉGÉ de ce titre (vague 4L) : `source_path` porte la version de sa source
/// (`v=<taille du fichier du serveur>`, `source_version_of`). Une ligne tirée de cette source, ou d'avant la marque
/// (on s'y accroche : aucun retransfert de ce qui est gardé) ; sinon, si un Allégé d'une AUTRE source est là (pas
/// annulé), une version de plus — l'ancienne reste lisible jusqu'à ce que la nouvelle soit complète.
pub fn light_version(
    db: &Connection,
    item_id: &str,
    preset: Option<&str>,
    source_path: &str,
) -> DbResult<SourceVersion> {
    let Some(wanted) = source_version_of(source_path)
        .and_then(|v| v.parse::<i64>().ok())
        .filter(|v| *v > 0)
    else {
        return Ok(SourceVersion(None));
    };
    let mut statement = db.prepare(
        "SELECT media_source_id, source_path, status FROM files
         WHERE item_id = ? AND variant = 'light' AND COALESCE(preset, '') = ? ORDER BY id",
    )?;
    let rows: Vec<(String, Option<String>, String)> = statement
        .query_map(params![item_id, preset.unwrap_or("")], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<DbResult<_>>()?;
    let marker = |path: &Option<String>| path.as_deref().and_then(source_version_of).map(str::to_owned);
    let attach = rows.iter().find(|(_, path, _)| match marker(path) {
        Some(version) => version == wanted.to_string(),
        None => true,
    });
    if let Some((source, _, _)) = attach {
        return Ok(version_of(item_id, source));
    }
    let replaced = rows.iter().any(|(_, _, status)| status != "canceled");
    Ok(SourceVersion(replaced.then_some(wanted)))
}
