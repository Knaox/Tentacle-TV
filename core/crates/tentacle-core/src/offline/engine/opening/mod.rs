//! OUVRIR la base des titres gardés SANS JAMAIS RIEN Y PERDRE : sauvegardée avant de monter d'un
//! palier, montée d'un trait, refaite si elle est abîmée.
//!
//! C'est le fichier de l'utilisateur, celui que l'app d'avant tenait : ce qu'il range vaut des dizaines
//! de Go déjà sur l'appareil. Quatre pannes, une réponse chacune :
//!
//! | Panne | Réponse |
//! |---|---|
//! | app tuée pendant la montée | un palier et son numéro entrent ensemble (`db::migrate`) : on reprend où l'on en est |
//! | disque plein | pas de place pour la sauvegarde : on ne monte pas. La base de la 1.40.1 se lit telle quelle |
//! | base abîmée | mise de côté (les trois dernières se gardent) ; refaite de ce qui s'y lit, de la copie du jour, puis du disque |
//! | retour à l'app d'avant | elle lit la base montée : le palier 12 n'ajoute qu'une colonne, à valeur par défaut |
//!
//! Une base qui ne répond pas pour une autre raison (verrou, droits) n'est PAS une base abîmée : elle
//! reste où elle est, et l'ouverture se refuse.

mod backup;
mod disk_rows;
mod rebuild;
mod salvage;

use std::path::{Path, PathBuf};

use rusqlite::{Connection, ErrorCode};

pub use backup::refresh_daily;

use super::db::{self, DbResult};
use super::files::{Volume, real_path};
use super::schema::{READABLE_VERSION, SCHEMA_VERSION};

/// Pourquoi la base ne s'ouvre pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenFailure {
    /// Verrou, droits, chemin : la base est laissée telle quelle.
    Storage,
    /// Plus de place, et rien qui se lise sans en prendre.
    DiskFull,
}

/// Ce que l'ouverture a dû faire. Des nombres et des oui / non : rien d'autre ne se journalise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenReport {
    /// La version trouvée ; 0 : une base neuve.
    pub found: i64,
    /// La base d'avant a sa copie, à côté.
    pub saved: bool,
    /// Disque plein : la base reste à son palier, la montée se retentera à la prochaine ouverture.
    pub climb_deferred: bool,
    /// La base était abîmée ou absente à côté de ses copies : elle a été refaite.
    pub rebuilt: bool,
}

/// À qui et où : ce qu'il faut pour refaire une base.
pub struct OpenPlace<'a> {
    pub path: &'a str,
    pub volume: &'a Volume,
    /// Le compte de l'appareil, à qui reviennent les titres retrouvés sur le disque.
    pub account: Option<&'a str>,
    pub now_ms: i64,
}

/// La base est-elle en mémoire (les essais) ? Rien à garder.
pub fn in_memory(path: &str) -> bool {
    path == ":memory:"
}

/// Le vrai chemin de la base (`file://…` accepté, comme pour le dossier des médias).
pub fn base_path(path: &str) -> PathBuf {
    real_path(path)
}

/// Ouvre la base, prête à servir.
pub fn open_at(place: &OpenPlace<'_>) -> Result<(Connection, OpenReport), OpenFailure> {
    if in_memory(place.path) {
        let base = Connection::open_in_memory().map_err(|_| OpenFailure::Storage)?;
        db::open(&base).map_err(|_| OpenFailure::Storage)?;
        return Ok((base, OpenReport::default()));
    }
    let path = base_path(place.path);
    // Une base refaite juste avant que l'app ne soit tuée : elle prend sa place.
    rebuild::finish_interrupted(&path, place.now_ms);
    let mut report = OpenReport::default();
    let base = match sound(&path) {
        Ok(base) => base,
        Err(Fault::Damaged) => {
            rebuild::rebuild(&path, place)?;
            report.rebuilt = true;
            sound(&path).map_err(OpenFailure::from)?
        }
        Err(fault) => return Err(fault.into()),
    };
    climb(&path, &base, &mut report)?;
    Ok((base, report))
}

/// Ce qu'une base répond quand on l'ouvre mal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    /// Illisible, tronquée, ou perdue alors que ses copies sont là.
    Damaged,
    Full,
    Unreachable,
}

impl From<Fault> for OpenFailure {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Full => Self::DiskFull,
            Fault::Damaged | Fault::Unreachable => Self::Storage,
        }
    }
}

impl From<rusqlite::Error> for Fault {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Self::Damaged,
            Some(ErrorCode::DiskFull) => Self::Full,
            _ => Self::Unreachable,
        }
    }
}

/// Une connexion sur une base SAINE. Le contrôle lit la base entière ; elle pèse quelques Mo au plus.
fn sound(path: &Path) -> Result<Connection, Fault> {
    let known = path.exists();
    let base = match connect(path) {
        Ok(base) => base,
        // Sans un octet libre, le mode WAL ne peut pas créer son index partagé. Seul maître de cette
        // base, le moteur s'en passe : elle se lit alors, et chaque écriture dira le disque plein.
        Err(Fault::Damaged) => return Err(Fault::Damaged),
        Err(_) if known => connect_alone(path)?,
        Err(fault) => return Err(fault),
    };
    let blank = db::user_version(&base)? == 0 && !has_tables(&base)?;
    // Une base vide à côté de ses copies n'est pas une installation neuve.
    if blank && backup::any_copy(path) {
        return Err(Fault::Damaged);
    }
    Ok(base)
}

fn connect(path: &Path) -> Result<Connection, Fault> {
    let base = Connection::open(path)?;
    db::configure(&base)?;
    verify(&base)?;
    Ok(base)
}

fn connect_alone(path: &Path) -> Result<Connection, Fault> {
    let base = Connection::open(path)?;
    base.execute_batch("PRAGMA locking_mode = EXCLUSIVE")?;
    db::configure(&base)?;
    verify(&base)?;
    Ok(base)
}

fn verify(base: &Connection) -> Result<(), Fault> {
    let verdict: String = base.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if verdict == "ok" { Ok(()) } else { Err(Fault::Damaged) }
}

fn has_tables(base: &Connection) -> DbResult<bool> {
    base.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table'", [], |row| {
        row.get::<_, i64>(0)
    })
    .map(|count| count > 0)
}

/// Monte la base au dernier palier, sa copie faite AVANT. Sans place pour la copie, on ne monte pas.
fn climb(path: &Path, base: &Connection, report: &mut OpenReport) -> Result<(), OpenFailure> {
    let found = db::user_version(base).map_err(|_| OpenFailure::Storage)?;
    if !report.rebuilt {
        report.found = found;
    }
    if found >= SCHEMA_VERSION {
        return Ok(());
    }
    let lacks_room = |error: rusqlite::Error| match Fault::from(error) {
        Fault::Full => OpenFailure::DiskFull,
        _ => OpenFailure::Storage,
    };
    let climbed = if found == 0 {
        db::migrate(base).map_err(lacks_room)
    } else {
        backup::before_climb(path, base, found)
            .inspect(|()| report.saved = true)
            .and_then(|()| db::migrate(base).map_err(lacks_room))
    };
    match climbed {
        Ok(()) => Ok(()),
        // La base d'avant reste entière et se lit : les titres gardés restent là.
        Err(_) if found >= READABLE_VERSION => {
            report.climb_deferred = true;
            Ok(())
        }
        Err(failure) => Err(failure),
    }
}

/// Un fichier À CÔTÉ de la base : son nom, suivi de `suffix`.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

/// Les deux fichiers que SQLite tient à côté d'une base ouverte.
const COMPANIONS: [&str; 2] = ["-wal", "-shm"];

/// Efface une base DE TRAVAIL et ses compagnons (jamais celle de l'utilisateur).
fn discard(path: &Path) {
    let _ = std::fs::remove_file(path);
    for companion in COMPANIONS {
        let _ = std::fs::remove_file(sibling(path, companion));
    }
}

#[cfg(test)]
mod tests;
