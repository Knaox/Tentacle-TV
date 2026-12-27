//! Ce que les titres gardés occupent sur l'appareil.
//!
//! Portage de `core/usage.ts` (offline-core). La somme se lit en base plutôt
//! que sur le disque : un parcours de dossiers à chaque affichage coûterait
//! cher pour une valeur qui ne bouge qu'aux transferts. Le prix de ce choix,
//! c'est qu'une ligne qui ment fait mentir l'écran — d'où la réparation qui
//! recale la base sur le disque.

use std::collections::{HashMap, HashSet};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::db::DbResult;
use super::error::EngineResult;
use super::files::Volume;
use super::paths::safe_join;
use super::queue::{set_bytes_done, set_status};
use super::rows::OfflineStatus;

/// Octets occupés sur le disque par TOUS les fichiers, partiels compris.
pub fn disk_usage(db: &Connection) -> DbResult<i64> {
    db.query_row("SELECT COALESCE(SUM(bytes_done), 0) AS n FROM files", [], |row| {
        row.get("n")
    })
}

/// Ce que la réparation a trouvé — de quoi décider s'il faut notifier l'écran.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineUsageRepair {
    /// Lignes dont la taille en base ne correspondait pas au disque.
    pub rebased: i64,
    /// Fichiers `complete` dont le média a disparu, passés en défaut.
    pub missing: i64,
    /// Restes d'une finalisation interrompue, `.part` abandonnés, orphelins.
    pub removed: i64,
}

/// Ce que la réparation épargne, et ce qu'elle a le droit d'effacer.
#[derive(Clone, Copy, Debug)]
pub struct UsageRepairOptions<'a> {
    /// Les transferts vivants, dont le fichier grossit pendant qu'on regarde.
    pub skip_file_ids: &'a HashSet<i64>,
    /// Effacer ce qui n'a plus de propriétaire — un effacement automatique se
    /// mérite, la plateforme le demande explicitement.
    pub remove_orphans: bool,
}

/// Statuts qu'on peut mesurer sans risque : plus rien n'écrit dans le fichier.
const SETTLED: [&str; 4] = ["complete", "error", "paused", "canceled"];

/// Statuts dont le `.part` sert encore : le jeter détruirait la reprise.
const KEEPS_PART: [&str; 4] = ["queued", "downloading", "paused", "error"];

/// Recale la base sur le disque et balaie ce qui n'a plus de propriétaire.
///
/// Trois écarts se creusent avec le temps : une taille périmée (un remux
/// interrompu laissait un fichier complet compté pour un dixième de sa
/// taille), le temporaire d'une finalisation tuée en plein export, et un
/// média sans ligne — la suppression efface la ligne d'abord, et un arrêt
/// entre les deux laisse le fichier orphelin.
pub fn repair_usage(
    db: &Connection,
    volume: &Volume,
    now_ms: i64,
    options: UsageRepairOptions<'_>,
) -> EngineResult<OfflineUsageRepair> {
    let mut report = OfflineUsageRepair::default();
    let mut known: HashMap<String, String> = HashMap::new();
    // Un remux en cours écrit son temporaire dans le dossier du titre : on ne
    // balaie pas un dossier dont un transfert est vivant.
    let mut busy_items: HashSet<String> = HashSet::new();

    let rows: Vec<(i64, String, String, i64, String)> = {
        let mut statement = db.prepare("SELECT id, item_id, rel_path, bytes_done, status FROM files")?;
        statement
            .query_map([], |row| {
                Ok((
                    row.get("id")?,
                    row.get("item_id")?,
                    row.get("rel_path")?,
                    row.get("bytes_done")?,
                    row.get("status")?,
                ))
            })?
            .collect::<DbResult<_>>()?
    };
    for (file_id, item_id, rel_path, bytes_done, status) in rows {
        known.insert(rel_path.clone(), status.clone());
        if options.skip_file_ids.contains(&file_id) {
            busy_items.insert(item_id);
            continue;
        }
        if !SETTLED.contains(&status.as_str()) {
            continue;
        }

        match volume.files.size(&safe_join(volume, &rel_path)?) {
            None => {
                // Même verdict que la lecture locale, qui bute déjà sur ce cas.
                if status != "complete" {
                    continue;
                }
                set_status(db, file_id, OfflineStatus::Error, Some("missing"), now_ms)?;
                set_bytes_done(db, file_id, 0, now_ms)?;
                report.missing += 1;
            }
            Some(size) if size != bytes_done => {
                set_bytes_done(db, file_id, size, now_ms)?;
                report.rebased += 1;
            }
            Some(_) => {}
        }
    }

    // La pochette d'un titre de musique gardé (`media/<id>/cover.<ext>`) n'a
    // pas de ligne dans `files` : sans elle, le balayage la prenait pour un
    // orphelin et l'effaçait à chaque démarrage (lot « fl », 30/10).
    let covers: Vec<String> = {
        let mut statement = db.prepare("SELECT cover_rel FROM music_meta WHERE cover_rel IS NOT NULL")?;
        statement
            .query_map([], |row| row.get("cover_rel"))?
            .collect::<DbResult<_>>()?
    };
    for cover_rel in covers {
        known.insert(cover_rel, "cover".to_owned());
    }

    report.removed = sweep_media_dirs(db, volume, &known, &busy_items, options.remove_orphans)?;
    Ok(report)
}

/// Ce que l'iPhone range à côté d'un `.part` : son jeton de reprise, le verdict d'une tâche finie sans nous.
const PART_COMPANIONS: [&str; 2] = [".part.resume", ".part.done"];

/// Un fichier trouvé sur le disque doit-il partir ?
fn is_stale(name: &str, rel: &str, known: &HashMap<String, String>, remove_orphans: bool) -> bool {
    // Le temporaire d'un remux : les deux plateformes écrivent à côté de la
    // source, qui reste intacte — celui-ci ne sert plus à rien.
    if name.ends_with(".finalizing") {
        return true;
    }
    let part_of = PART_COMPANIONS
        .iter()
        .chain(&[".part"])
        .find_map(|suffix| rel.strip_suffix(suffix));
    if let Some(media) = part_of {
        let status = known.get(media);
        // Un `.part` en pause ou en attente EST la reprise : on n'y touche pas.
        return match status {
            None => remove_orphans,
            Some(status) => !KEEPS_PART.contains(&status.as_str()),
        };
    }
    !known.contains_key(rel) && remove_orphans
}

/// Balaie les dossiers de titre.
///
/// Les identifiants viennent de la base — `FileStore` ne sait pas énumérer
/// des DOSSIERS, seulement des fichiers. Un dossier de titre dont toutes les
/// lignes ont disparu reste donc invisible ; c'est le prix de ce contrat, et
/// la purge s'en charge quand elle passe par le chemin normal.
fn sweep_media_dirs(
    db: &Connection,
    volume: &Volume,
    known: &HashMap<String, String>,
    busy_items: &HashSet<String>,
    remove_orphans: bool,
) -> EngineResult<i64> {
    let item_ids: Vec<String> = {
        let mut statement = db.prepare("SELECT DISTINCT item_id FROM files")?;
        statement
            .query_map([], |row| row.get("item_id"))?
            .collect::<DbResult<_>>()?
    };
    let mut removed = 0;
    for item_id in item_ids {
        if busy_items.contains(&item_id) {
            continue;
        }
        let dir = format!("media/{item_id}");
        // `list_files` ne rend que des FICHIERS : le dossier `subs/` du titre
        // et ses side-cars sont hors d'atteinte, et c'est heureux.
        for name in volume.files.list_files(&safe_join(volume, &dir)?) {
            let rel = format!("{dir}/{name}");
            if !is_stale(&name, &rel, known, remove_orphans) {
                continue;
            }
            volume.files.remove(&safe_join(volume, &rel)?)?;
            removed += 1;
        }
    }
    Ok(removed)
}
