//! CE lancement : son dossier de données, s'il tourne en arrière-plan, son banc — et
//! l'environnement tokio du moteur, créé une fois pour la vie du processus.
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use tokio::runtime::Runtime;

/// Le dossier du profil d'ESSAI du bureau GPUI (`pnpm dev:desktop`, tout binaire non empaqueté) : à
/// part de celui de l'app livrée.
pub const TRIAL_FOLDER: &str = "com.tentacle.media.gpui-essai";
/// Le dossier de l'app LIVRÉE : celui d'Electron, et de Tauri avant lui (`dataPaths.ts` :
/// « sinon tentacle-local.db est recréée vide … à la mise à jour »). Le hors ligne (base, médias)
/// y est repris tel quel ; le reste de ce qu'Electron savait, par `profile_import` (J-1). La 1.50
/// TestFlight vivait encore dans le dossier d'essai : elle se reprend aussi (J-2).
pub const PRODUCTION_FOLDER: &str = "com.tentacle.media";

#[derive(Clone, Debug)]
pub struct Launch {
    /// `--user-data=<dossier>` ou `TENTACLE_DATA_DIR`, sinon celui de l'app livrée (empaquetée) ou
    /// le profil d'essai.
    pub data_dir: PathBuf,
    /// `--fresh` : le profil repart de zéro — la reprise du profil d'avant aussi.
    pub fresh: bool,
    /// Banc : fenêtre poussée hors de l'écran, jamais activée, sans sonde du réseau local.
    pub background: bool,
    /// `TENTACLE_BENCH_PORT` : le canal de banc sur `127.0.0.1` (variable d'environnement SEULEMENT).
    pub bench_port: Option<u16>,
    /// `TENTACLE_BENCH_SESSION` : la session de banc posée avant le démarrage du moteur.
    pub bench_session: Option<PathBuf>,
    /// `TENTACLE_VAULT=memory` : le coffre en mémoire (rien sur le disque, rien au Trousseau).
    pub vault_in_memory: bool,
    /// `TENTACLE_ROUTE` : l'adresse d'ouverture (banc).
    pub start_route: Option<String>,
    /// `TENTACLE_BEHIND=1` : banc du VERRE — la fenêtre à l'écran, rangée derrière toutes les autres,
    /// jamais activée (le verre n'est composé que pour une fenêtre à l'écran).
    pub behind: bool,
    /// `TENTACLE_WINDOW=<largeur>x<hauteur>` : la taille de la fenêtre, en points (banc : une
    /// fenêtre étroite fait déborder les bandes) ; sinon 1440 × 900, celle du banc de la référence.
    pub window_size: (f32, f32),
}

/// `1100x800` → la taille demandée, jamais sous le minimum de la fenêtre (960 × 600). PUR, testé.
fn window_size(raw: Option<&str>) -> (f32, f32) {
    raw.and_then(|raw| raw.split_once('x'))
        .and_then(|(width, height)| Some((width.trim().parse::<f32>().ok()?, height.trim().parse::<f32>().ok()?)))
        .filter(|(width, height)| width.is_finite() && height.is_finite())
        .map_or((1440.0, 900.0), |(width, height)| (width.max(960.0), height.max(600.0)))
}

/// Où chaque paquet pose `build-info.json`, d'après l'exécutable : `Contents/Resources/` (macOS),
/// à côté de `Tentacle.exe` (Windows), `usr/share/tentacle/` (Linux). PUR, testé.
pub fn build_info_candidates(exe: &Path) -> Vec<PathBuf> {
    let Some(dir) = exe.parent() else { return Vec::new() };
    let up = dir.parent().unwrap_or(dir);
    vec![
        up.join("Resources").join("build-info.json"),
        dir.join("build-info.json"),
        up.join("share").join("tentacle").join("build-info.json"),
    ]
}

/// Le binaire est-il celui d'un PAQUET livré (et non une compilation de développement) ?
fn packaged() -> bool {
    std::env::current_exe()
        .ok()
        .is_some_and(|exe| build_info_candidates(&exe).iter().any(|path| path.is_file()))
}

fn data_root(folder: &str) -> Option<PathBuf> {
    let absolute = |name: &str| {
        std::env::var(name)
            .ok()
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let base = if cfg!(target_os = "macos") {
        absolute("HOME").map(|home| home.join("Library").join("Application Support"))
    } else if cfg!(target_os = "windows") {
        absolute("APPDATA")
    } else {
        absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|home| home.join(".local").join("share")))
    }?;
    Some(base.join(folder))
}

impl Launch {
    pub fn from_env() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let flag = |name: &str| args.iter().any(|arg| arg == name);
        let var = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        let data_dir = args
            .iter()
            .find_map(|arg| arg.strip_prefix("--user-data="))
            .map(PathBuf::from)
            .or_else(|| var("TENTACLE_DATA_DIR").map(PathBuf::from))
            .or_else(|| data_root(if packaged() { PRODUCTION_FOLDER } else { TRIAL_FOLDER }))
            .unwrap_or_else(|| std::env::temp_dir().join(TRIAL_FOLDER));
        // `--fresh` : le profil de CE lancement repart de zéro (connexion comprise).
        let fresh = flag("--fresh");
        if fresh {
            clear_profile(&data_dir);
        }
        Self {
            data_dir,
            fresh,
            background: flag("--background") || var("TENTACLE_BACKGROUND").is_some_and(|v| v == "1"),
            bench_port: var("TENTACLE_BENCH_PORT").and_then(|port| port.parse().ok()),
            bench_session: var("TENTACLE_BENCH_SESSION").map(PathBuf::from),
            vault_in_memory: var("TENTACLE_VAULT").is_some_and(|v| v == "memory"),
            start_route: var("TENTACLE_ROUTE"),
            behind: var("TENTACLE_BEHIND").is_some_and(|v| v == "1"),
            window_size: window_size(var("TENTACLE_WINDOW").as_deref()),
        }
    }
}

/// Ce que l'app écrit dans son dossier de données — et RIEN d'autre : `--fresh` n'efface que cela,
/// jamais le dossier lui-même (un `--user-data` mal donné ne doit rien pouvoir emporter).
const PROFILE_ENTRIES: [&str; 7] = [
    "tentacle-store.json",
    "tentacle-vault.json",
    "tentacle-core.db",
    "tentacle-core.db-wal",
    "tentacle-core.db-shm",
    "tentacle-core.db-journal",
    "logs",
];

fn clear_profile(dir: &std::path::Path) {
    for name in PROFILE_ENTRIES {
        let path = dir.join(name);
        if path.is_dir() {
            let _ = std::fs::remove_dir_all(&path);
        } else {
            let _ = std::fs::remove_file(&path);
        }
    }
}

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

/// L'environnement tokio du moteur (reqwest, minuteries). Le binaire l'ENTRE sur le fil de
/// l'interface avant de lancer l'app : `let _entered = launch::runtime().enter();`.
pub fn runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("tentacle-moteur")
            .enable_all()
            .build()
            .expect("environnement tokio")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_is_the_reference_one_unless_a_bench_asks_otherwise() {
        assert_eq!(window_size(None), (1440.0, 900.0));
        assert_eq!(window_size(Some("1100x800")), (1100.0, 800.0));
        assert_eq!(window_size(Some("400x300")), (960.0, 600.0));
        assert_eq!(window_size(Some("large")), (1440.0, 900.0));
    }

    #[test]
    fn a_packaged_build_is_known_by_its_build_info() {
        let mac = build_info_candidates(Path::new("/Applications/Tentacle TV.app/Contents/MacOS/Tentacle"));
        assert!(mac.contains(&PathBuf::from(
            "/Applications/Tentacle TV.app/Contents/Resources/build-info.json"
        )));
        let windows = build_info_candidates(Path::new("C:/Program Files/WindowsApps/Tentacle/Tentacle.exe"));
        assert!(windows.contains(&PathBuf::from("C:/Program Files/WindowsApps/Tentacle/build-info.json")));
        let linux = build_info_candidates(Path::new("/usr/bin/tentacle"));
        assert!(linux.contains(&PathBuf::from("/usr/share/tentacle/build-info.json")));
        // Une compilation de développement n'a rien de tout cela à côté d'elle.
        let dev = std::env::current_exe().expect("exécutable");
        assert!(build_info_candidates(&dev).iter().all(|path| !path.is_file()));
        assert!(!packaged());
    }

    #[test]
    fn a_fresh_profile_loses_what_the_app_wrote_and_nothing_else() {
        let dir = std::env::temp_dir().join(format!("tentacle-gpui-essai-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("logs")).expect("dossier");
        std::fs::write(dir.join("tentacle-store.json"), "{}").expect("fichier");
        std::fs::write(dir.join("logs/tentacle-gpui.log"), "x").expect("fichier");
        std::fs::write(dir.join("a-moi.txt"), "ne pas toucher").expect("fichier");
        clear_profile(&dir);
        assert!(!dir.join("tentacle-store.json").exists());
        assert!(!dir.join("logs").exists());
        assert!(
            dir.join("a-moi.txt").exists(),
            "un fichier que l'app n'a pas écrit reste"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
