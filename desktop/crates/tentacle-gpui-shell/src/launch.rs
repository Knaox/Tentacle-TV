//! CE lancement : son dossier de données, s'il tourne en arrière-plan, son banc — et
//! l'environnement tokio du moteur, créé une fois pour la vie du processus.
use std::path::PathBuf;
use std::sync::OnceLock;

use tokio::runtime::Runtime;

/// Le dossier du profil d'ESSAI du bureau GPUI : à part de l'app de production
/// (`com.tentacle.media`), tant que le bureau GPUI ne la remplace pas.
pub const TRIAL_FOLDER: &str = "com.tentacle.media.gpui-essai";

#[derive(Clone, Debug)]
pub struct Launch {
    /// `--user-data=<dossier>` ou `TENTACLE_DATA_DIR`, sinon le profil d'essai.
    pub data_dir: PathBuf,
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

fn data_root() -> Option<PathBuf> {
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
    Some(base.join(TRIAL_FOLDER))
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
            .or_else(data_root)
            .unwrap_or_else(|| std::env::temp_dir().join(TRIAL_FOLDER));
        // `--fresh` : le profil de CE lancement repart de zéro (connexion comprise).
        if flag("--fresh") {
            clear_profile(&data_dir);
        }
        Self {
            data_dir,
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
