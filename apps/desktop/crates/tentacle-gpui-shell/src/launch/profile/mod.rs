//! LE PROFIL de ce lancement : quel dossier (la règle, `rule.rs`), puis ce qui le garde avant que
//! quoi que ce soit ne s'y ouvre — le verrou d'instance (`lock.rs`), la sauvegarde des bases
//! (`backup.rs`). `pnpm dev:desktop` ouvre le profil de l'APP INSTALLÉE sur les trois systèmes
//! (décision de Damien, 01/12 puis 03/12) ; le carnet : `docs/BUREAU.md`, « Le profil ».
//!
//! Un refus SORT du processus avant la moindre fenêtre, avec ses mots et son code : 2 (`--fresh`
//! sur le profil partagé, consigne inconnue), 5 (deux apps sur un profil), 6 (sauvegarde
//! impossible, base plus récente que ce binaire).

pub mod backup;
pub mod dirs;
pub mod lock;
pub mod probe;
pub mod rule;

use std::path::{Path, PathBuf};

use tentacle_core::offline::engine::{profile_merge, schema::SCHEMA_VERSION};

use dirs::{Dirs, Roots, TRIAL_FOLDER};
use rule::{Choice, DevProfile, Facts, Installed, Kind, Os};

/// Ce que le lanceur a demandé.
pub struct Request {
    /// `--user-data=<dossier>`, sinon `TENTACLE_DATA_DIR`.
    pub explicit: Option<PathBuf>,
    pub fresh: bool,
    /// Le binaire est celui d'un paquet livré.
    pub packaged: bool,
}

pub struct Resolved {
    pub data_dir: PathBuf,
    pub kind: Kind,
}

fn refuse(message: &str, code: i32) -> ! {
    eprintln!("{message}");
    std::process::exit(code)
}

fn absolute(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn env_dirs(os: Os) -> Option<Dirs> {
    let (home, xdg_data, xdg_config) = (absolute("HOME"), absolute("XDG_DATA_HOME"), absolute("XDG_CONFIG_HOME"));
    let (appdata, local_appdata) = (absolute("APPDATA"), absolute("LOCALAPPDATA"));
    dirs::dirs(
        os,
        Roots {
            home: home.as_deref(),
            xdg_data: xdg_data.as_deref(),
            xdg_config: xdg_config.as_deref(),
            appdata: appdata.as_deref(),
            local_appdata: local_appdata.as_deref(),
        },
    )
}

/// Le dossier d'un choix. Sans racine dans l'environnement : un dossier temporaire (comme avant).
fn folder_of(kind: Kind, dirs: Option<&Dirs>, explicit: Option<PathBuf>) -> PathBuf {
    match (kind, dirs) {
        (Kind::Explicit, _) => explicit.unwrap_or_default(),
        (Kind::Production, Some(dirs)) => dirs.production.clone(),
        (Kind::Shared, Some(dirs)) => dirs.installed.clone(),
        (Kind::Trial, Some(dirs)) => dirs.trial.clone(),
        (_, None) => std::env::temp_dir().join(TRIAL_FOLDER),
    }
}

fn unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Le palier de la base du hors ligne de ce dossier ; présente mais illisible : 0 (inconnu).
fn base_version(dir: &Path) -> Option<i64> {
    let base = dir.join(backup::LOCAL_DB);
    base.is_file()
        .then(|| profile_merge::schema_version(&base).unwrap_or(0))
}

/// Décide du profil de ce lancement, le verrouille et sauvegarde ses bases s'il le faut. Tout se
/// fait AVANT que le stockage, la reprise du profil ou le moteur n'ouvrent quoi que ce soit.
pub fn resolve(request: Request) -> Resolved {
    let os = Os::current();
    let dev_profile = DevProfile::parse(std::env::var("TENTACLE_DEV_PROFILE").ok().as_deref());
    let dirs = env_dirs(os);
    // L'app installée n'est regardée que là où la règle s'en sert (un `pgrep` de moins ailleurs).
    let wanted = request.explicit.is_none() && !request.packaged && dev_profile == DevProfile::Shared;
    let installed = match dirs.as_ref().filter(|_| wanted) {
        Some(dirs) => probe::installed_state(dirs),
        None => Installed::Absent,
    };
    let facts = Facts {
        os,
        packaged: request.packaged,
        explicit: request.explicit.is_some(),
        dev_profile,
        installed,
        installed_open: dirs
            .as_ref()
            .is_some_and(|dirs| wanted && probe::installed_open(os, dirs)),
        fresh: request.fresh,
    };
    let Choice { kind, keychain, notice } = match rule::choose(&facts) {
        Ok(choice) => choice,
        Err(refusal) => refuse(refusal.message(), refusal.exit_code()),
    };
    let data_dir = folder_of(kind, dirs.as_ref(), request.explicit);
    // Un binaire de développement dit où il ouvre (les lignes de `run.sh` d'avant) ; l'app livrée, rien.
    if !request.packaged {
        if let Some(notice) = notice {
            eprintln!("{}", notice.message(os));
        }
        match kind {
            Kind::Shared => eprintln!("→ profil de l'APP INSTALLÉE (partagé) : {}", data_dir.display()),
            // Un dossier DONNÉ (un banc, `TENTACLE_DATA_DIR`) n'est pas « le profil d'essai ».
            Kind::Explicit => eprintln!("→ profil donné : {}", data_dir.display()),
            _ => eprintln!("→ profil d'essai : {}", data_dir.display()),
        }
    }
    let locked = lock::acquire(&data_dir);
    if lock::refuses(locked, request.packaged) {
        refuse(&lock::busy_message(&data_dir), lock::BUSY_EXIT_CODE);
    }
    let shared = kind == Kind::Shared;
    let opening = backup::Opening {
        shared,
        strict: shared,
        base: base_version(&data_dir),
        schema: SCHEMA_VERSION,
        unix_secs: unix_secs(),
    };
    match backup::guard(&data_dir, opening) {
        Ok(Some(saved)) => eprintln!("→ bases du profil sauvegardées avant ouverture : {}", saved.display()),
        Ok(None) => {}
        Err(refusal) => refuse(&refusal.message(), backup::REFUSAL_EXIT_CODE),
    }
    if keychain {
        crate::vault::use_installed_keychain();
    }
    Resolved { data_dir, kind }
}
