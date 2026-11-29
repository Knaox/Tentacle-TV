//! L'ASSISTANT de remplacement (`tentacle-update`). Lancé détaché par l'app, copié hors
//! de ce qu'il remplace, il attend la fin de l'app puis :
//!
//!   apply    : recontrôle la copie préparée, la met à la place (échange atomique), note
//!              la période d'essai, relance si demandé, et REVIENT EN ARRIÈRE si la
//!              nouvelle version meurt avant d'être « en bonne santé » ;
//!   rollback : remet l'ancienne copie (la nouvelle a raté ses lancements) et la relance.
//!
//!   tentacle-update apply    --pid N --app A --exec E --staged S --state-dir D --version V
//!                            [--bundle-id B] [--sha256 H] [--team T] [--relaunch -- args…]
//!   tentacle-update rollback --pid N --app A --exec E --previous P --state-dir D --version V
//!                            [--relaunch -- args…]
//!
//! Journal : `<state-dir>/helper.log` (la sortie de l'assistant y est dirigée par l'app).
//! Codes de sortie : 0 fait · 2 l'app ne s'est pas arrêtée · 3 échange raté · 5 retour
//! arrière impossible · 6 copie préparée refusée au dernier contrôle · 64 arguments.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::layout::Install;
use crate::spawn::{alive, parent, spawn_detached};
use crate::state::{PROBATION_FILE, Probation};
use crate::swap::{remove_tree, swap_back, swap_in};
use crate::verify::{Expected, verify_staged};

/// Ce que l'assistant attend de la nouvelle version avant de rendre la main (secondes).
const WATCH_SECONDS: u64 = 90;
/// Ce qu'il attend de l'app pour s'arrêter.
const EXIT_SECONDS: u64 = 120;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub mode: String,
    pub options: BTreeMap<String, String>,
    pub relaunch: bool,
    /// Les arguments de l'app à relancer.
    pub app_args: Vec<OsString>,
}

impl Args {
    pub fn parse(argv: &[OsString]) -> Self {
        let mut args = Self {
            mode: argv
                .first()
                .map(|mode| mode.to_string_lossy().into_owned())
                .unwrap_or_default(),
            ..Self::default()
        };
        let mut rest = argv.iter().skip(1);
        while let Some(word) = rest.next() {
            match word.to_string_lossy().as_ref() {
                "--" => {
                    args.app_args = rest.cloned().collect();
                    break;
                }
                "--relaunch" => args.relaunch = true,
                key if key.starts_with("--") => {
                    if let Some(value) = rest.next() {
                        args.options
                            .insert(key[2..].to_owned(), value.to_string_lossy().into_owned());
                    }
                }
                _ => {}
            }
        }
        args
    }

    fn get(&self, key: &str) -> &str {
        self.options.get(key).map_or("", String::as_str)
    }

    fn install(&self) -> Install {
        Install::new(Path::new(self.get("app")), Path::new(self.get("exec")))
    }

    fn state(&self, name: &str) -> PathBuf {
        Path::new(self.get("state-dir")).join(name)
    }
}

fn say(message: &str) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    eprintln!("[{}] {message}", now.map_or(0, |d| d.as_secs()));
}

fn wait_for_exit(pid: u32, seconds: u64) -> bool {
    let started = Instant::now();
    // Lancé par l'app, l'assistant est son enfant : dès qu'elle meurt, son parent change —
    // même si personne n'a encore recueilli son code de sortie.
    let child_of_app = parent() == pid;
    while alive(pid) && (!child_of_app || parent() == pid) {
        if started.elapsed() > Duration::from_secs(seconds) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

fn launch(args: &Args, copy: &Path) -> Option<std::process::Child> {
    let exe = args.install().executable_in(copy);
    spawn_detached(&exe, &args.app_args, &args.state("relaunched.log")).ok()
}

/// Revient à l'ancienne copie, retient la version fautive, relance l'ancienne.
fn rollback(args: &Args, previous: &Path) -> i32 {
    let (install, version) = (args.install(), args.get("version"));
    let file = args.state(PROBATION_FILE);
    let mut probation = Probation::load(&file).unwrap_or_default();
    let restored = !previous.as_os_str().is_empty() && previous.exists() && swap_back(&install.app, previous).is_ok();
    if !restored {
        // Rien à remettre : l'app ne doit pas réessayer (et quitter) à chaque lancement.
        say(&format!(
            "retour arrière impossible (ancienne copie absente ou inamovible) : on garde {version}"
        ));
        probation.previous_path.clear();
        probation.healthy = true;
        let _ = probation.save(&file);
        if args.relaunch {
            launch(args, &install.app);
        }
        return 5;
    }
    probation.version = version.to_owned();
    probation.rolled_back = version.to_owned();
    probation.previous_path.clear();
    probation.healthy = false;
    let _ = probation.save(&file);
    say(&format!("revenu à l'ancienne copie ({version} abandonnée)"));
    if args.relaunch && launch(args, &install.app).is_none() {
        say("relance impossible");
    }
    0
}

fn apply(args: &Args) -> i32 {
    let (install, version) = (args.install(), args.get("version").to_owned());
    let (staged, previous) = (PathBuf::from(args.get("staged")), install.previous());
    let expected = Expected {
        version: version.clone(),
        bundle_id: args.get("bundle-id").to_owned(),
        sha256: args.get("sha256").to_owned(),
        team: args.get("team").to_owned(),
    };
    // Recontrôle JUSTE avant l'échange.
    if let Err(error) = verify_staged(&install, &staged, &expected) {
        remove_tree(&install.staging_root());
        say(&format!("copie préparée refusée au dernier contrôle : {error}"));
        return 6;
    }
    let atomic = match swap_in(&install.app, &staged, &previous) {
        Ok(atomic) => atomic,
        Err(error) => {
            say(&format!("échange raté : {error}"));
            return 3;
        }
    };
    remove_tree(&install.staging_root());
    let how = if atomic { "échange atomique" } else { "deux rename" };
    say(&format!(
        "{version} en place, {how} (ancienne copie : {})",
        previous.display()
    ));
    let fresh = Probation {
        version: version.clone(),
        previous_path: previous.to_string_lossy().into_owned(),
        app_path: install.app.to_string_lossy().into_owned(),
        ..Probation::default()
    };
    let file = args.state(PROBATION_FILE);
    let _ = fresh.save(&file);
    if !args.relaunch {
        return 0;
    }
    let Some(mut child) = launch(args, &install.app) else {
        say("relance impossible : retour arrière");
        return rollback(args, &previous);
    };
    say(&format!("relancée (pid {}), période d'essai", child.id()));
    // La nouvelle version se déclare en bonne santé, ou meurt avant.
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(WATCH_SECONDS) {
        std::thread::sleep(Duration::from_millis(250));
        if Probation::load(&file).is_some_and(|probation| probation.healthy) {
            say(&format!("{version} en bonne santé : ancienne copie effacée"));
            remove_tree(&previous);
            return 0;
        }
        if let Ok(Some(status)) = child.try_wait() {
            // Fermée proprement par l'utilisateur (code 0) : elle a marché, ce n'est pas un échec.
            if status.success() {
                say(&format!(
                    "{version} fermée proprement avant le signal de santé : gardée"
                ));
                return 0;
            }
            say(&format!(
                "{version} s'est arrêtée avant d'être prête ({status}) : retour arrière"
            ));
            return rollback(args, &previous);
        }
    }
    // Vivante mais muette : on la laisse, le compteur de lancements de l'app prend le relais.
    say(&format!(
        "{version} vivante sans signal de santé : surveillance rendue à l'app"
    ));
    0
}

/// Le programme de l'assistant ; rend son code de sortie.
pub fn run(argv: &[OsString]) -> i32 {
    let args = Args::parse(argv);
    let pid: u32 = args.get("pid").parse().unwrap_or(0);
    let known = matches!(args.mode.as_str(), "apply" | "rollback");
    if !known || pid == 0 || args.get("app").is_empty() || args.get("state-dir").is_empty() {
        eprintln!("usage : tentacle-update apply|rollback --pid N --app A --state-dir D …");
        return 64;
    }
    say(&format!("{} : attente de la fin de l'app (pid {pid})", args.mode));
    if !wait_for_exit(pid, EXIT_SECONDS) {
        say("l'app ne s'est pas arrêtée : abandon");
        return 2;
    }
    if args.mode == "rollback" {
        return rollback(&args, Path::new(args.get("previous")));
    }
    apply(&args)
}
