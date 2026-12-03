//! La SAUVEGARDE des bases d'un profil, AVANT que ce lancement n'y touche (la reprise du profil et
//! le moteur font monter le schéma de `tentacle-local.db` dès leur première ouverture) :
//!
//! - avant la PREMIÈRE ouverture d'un profil partagé par un binaire de développement — le dossier de
//!   l'app installée tel qu'elle l'a laissé (`…-premiere-ouverture-partagee`, jamais purgée) ;
//! - avant toute MONTÉE DE SCHÉMA (`…-schema-v11-vers-v12`), dans tout profil, app livrée comprise.
//!
//! Dans `<profil>/backups/<date UTC>-<raison>/` : les bases (et leur journal WAL) et les réglages —
//! JAMAIS le coffre (un jeton ne se multiplie pas), jamais les médias (une montée de schéma n'y
//! touche pas). Le palier de la base est LU par SQLite, en lecture seule
//! (`profile_merge::schema_version` : l'en-tête d'une base en WAL peut dater). Le témoin
//! `backups/opened.json` retient qu'un binaire de développement a déjà ouvert ce profil en partage.
//!
//! Une sauvegarde impossible ou une base PLUS RÉCENTE que ce binaire : un profil partagé ne s'ouvre
//! pas (refus clair, code 6) — jamais une perte silencieuse. Ailleurs : un avis, et l'on continue.

use std::path::{Path, PathBuf};

use serde_json::json;

pub const BACKUP_FOLDER: &str = "backups";
const MARKER_FILE: &str = "opened.json";
const FIRST_SHARED: &str = "premiere-ouverture-partagee";
pub const LOCAL_DB: &str = "tentacle-local.db";
/// Ce qui se copie (ce qui existe).
const COPIED: [&str; 5] = [
    LOCAL_DB,
    "tentacle-local.db-wal",
    "tentacle-core.db",
    "tentacle-core.db-wal",
    "tentacle-store.json",
];
/// Les sauvegardes de montée de schéma gardées (les plus récentes).
const KEPT: usize = 5;
pub const REFUSAL_EXIT_CODE: i32 = 6;

/// Ce que le témoin retient du profil.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marker {
    /// Un binaire de développement a déjà ouvert ce profil en partage.
    pub shared: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    FirstShared,
    Schema { from: i64, to: i64 },
}

impl Reason {
    fn label(self) -> String {
        match self {
            Self::FirstShared => FIRST_SHARED.to_owned(),
            Self::Schema { from, to } => format!("schema-v{from}-vers-v{to}"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub reason: Option<Reason>,
    /// La base a été ouverte par un binaire au schéma plus récent que celui-ci.
    pub newer: Option<i64>,
}

/// Faut-il sauvegarder, et pourquoi ? PUR, testé. `base` : le palier de `tentacle-local.db` si elle
/// existe (0 : illisible, donc inconnue) ; `schema` : celui que ce binaire sait produire.
pub fn plan(shared: bool, marker: Option<Marker>, base: Option<i64>, schema: i64) -> Plan {
    let reason = if shared && !marker.is_some_and(|marker| marker.shared) {
        Some(Reason::FirstShared)
    } else {
        // Sans base, rien ne monte.
        base.filter(|from| *from < schema)
            .map(|from| Reason::Schema { from, to: schema })
    };
    Plan {
        reason,
        newer: base.filter(|found| *found > schema),
    }
}

/// `20261203-141530` (UTC), d'après des secondes Unix. PUR, testé (algorithme civil de Hinnant).
pub fn stamp(unix_secs: u64) -> String {
    let (days, rest) = (unix_secs / 86_400, unix_secs % 86_400);
    let shifted = days + 719_468;
    let (era, day_of_era) = (shifted / 146_097, shifted % 146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}-{:02}{:02}{:02}",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

pub fn read_marker(dir: &Path) -> Option<Marker> {
    let bytes = std::fs::read(dir.join(BACKUP_FOLDER).join(MARKER_FILE)).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    Some(Marker {
        shared: value.get("shared")?.as_bool()?,
    })
}

fn write_marker(dir: &Path, marker: Marker, schema: i64) {
    let folder = dir.join(BACKUP_FOLDER);
    let _ = std::fs::create_dir_all(&folder);
    // `schema` : une information pour qui lit le fichier (le palier du binaire qui l'a écrit).
    let text = json!({ "v": 1, "shared": marker.shared, "schema": schema }).to_string();
    let _ = std::fs::write(folder.join(MARKER_FILE), text);
}

fn private(path: &Path, mode: u32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    let _ = (path, mode);
}

/// Copie ce qui existe dans `backups/<date>-<raison>/` (écrit à côté puis renommé : un dossier
/// présent est une sauvegarde ENTIÈRE). `Ok(None)` : rien à copier.
pub fn copy(dir: &Path, reason: Reason, unix_secs: u64) -> std::io::Result<Option<PathBuf>> {
    let present: Vec<&str> = COPIED.into_iter().filter(|name| dir.join(name).is_file()).collect();
    if present.is_empty() {
        return Ok(None);
    }
    let folder = dir.join(BACKUP_FOLDER);
    let name = format!("{}-{}", stamp(unix_secs), reason.label());
    let (partial, target) = (folder.join(format!("{name}.partial")), folder.join(&name));
    if target.exists() {
        // La même seconde, la même raison : déjà faite.
        return Ok(Some(target));
    }
    let _ = std::fs::remove_dir_all(&partial);
    std::fs::create_dir_all(&partial)?;
    private(&folder, 0o700);
    for file in present {
        let copied = std::fs::copy(dir.join(file), partial.join(file))?;
        if copied != std::fs::metadata(partial.join(file))?.len() {
            return Err(std::io::Error::other("copie incomplète"));
        }
        private(&partial.join(file), 0o600);
    }
    let how = "Revenir à cette sauvegarde : fermer TOUTES les apps Tentacle, puis recopier ces fichiers dans le \
               dossier du profil (le dossier parent de « backups ») à la place des leurs — en retirant d'abord \
               tentacle-local.db-wal et tentacle-local.db-shm s'ils ne sont pas dans la sauvegarde.\n";
    std::fs::write(partial.join("RESTAURER.txt"), how)?;
    std::fs::rename(&partial, &target)?;
    Ok(Some(target))
}

/// Garde la première ouverture partagée et les `KEPT` dernières montées de schéma.
fn prune(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir.join(BACKUP_FOLDER)) else {
        return;
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.contains("-schema-v") && !name.ends_with(".partial"))
        .collect();
    names.sort();
    let excess = names.len().saturating_sub(KEPT);
    for name in names.into_iter().take(excess) {
        let _ = std::fs::remove_dir_all(dir.join(BACKUP_FOLDER).join(name));
    }
}

#[derive(Debug)]
pub enum Refusal {
    Newer { found: i64, schema: i64 },
    Failed(std::io::Error),
}

impl Refusal {
    pub fn message(&self) -> String {
        match self {
            Self::Newer { found, schema } => format!(
                "Ce profil a été ouvert par une version PLUS RÉCENTE (schéma du hors ligne v{found}, ce binaire : \
                 v{schema}) : mets ta branche à jour, ou TENTACLE_DEV_PROFILE=essai pour le profil d'essai. \
                 Rien n'a été ouvert."
            ),
            Self::Failed(error) => format!(
                "Sauvegarde des bases du profil impossible ({error}) : le profil de l'app installée ne s'ouvre \
                 pas sans elle. Rien n'a été ouvert ; TENTACLE_DEV_PROFILE=essai pour le profil d'essai."
            ),
        }
    }
}

/// Ce que le lancement donne à la garde.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    /// Le profil de l'app installée, ouvert par un binaire de développement.
    pub shared: bool,
    /// Un doute ARRÊTE (profil partagé) ; sinon il s'écrit, et l'on continue.
    pub strict: bool,
    /// Le palier de `tentacle-local.db`, si elle existe.
    pub base: Option<i64>,
    /// Le palier que ce binaire sait produire.
    pub schema: i64,
    pub unix_secs: u64,
}

/// Avant d'ouvrir `dir` : sauvegarde s'il le faut. Rend le dossier de la sauvegarde faite.
pub fn guard(dir: &Path, opening: Opening) -> Result<Option<PathBuf>, Refusal> {
    let marker = read_marker(dir);
    let decided = plan(opening.shared, marker, opening.base, opening.schema);
    if let Some(found) = decided.newer {
        let schema = opening.schema;
        if opening.strict {
            return Err(Refusal::Newer { found, schema });
        }
        eprintln!("avis : ce profil a été ouvert par une version plus récente (schéma v{found} > v{schema}).");
    }
    let mut saved = None;
    if let Some(reason) = decided.reason {
        match copy(dir, reason, opening.unix_secs) {
            Ok(path) => saved = path,
            Err(error) if opening.strict => return Err(Refusal::Failed(error)),
            Err(error) => eprintln!("avis : sauvegarde des bases du profil impossible ({error})."),
        }
        prune(dir);
    }
    if opening.shared && !marker.is_some_and(|marker| marker.shared) {
        write_marker(dir, Marker { shared: true }, opening.schema);
    }
    Ok(saved)
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
