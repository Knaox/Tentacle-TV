//! POSER une copie préparée : lancer l'assistant détaché (`tentacle-update`), qui attend
//! la fin de l'app, échange les deux copies et relance. Et la PÉRIODE D'ESSAI de la
//! version fraîchement posée : compter les lancements qui n'arrivent pas à la bonne
//! santé, revenir à l'ancienne copie au-delà du seuil.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tentacle_updater::layout::{HELPER_NAME, Install};
use tentacle_updater::spawn::{copy_helper, spawn_detached};
use tentacle_updater::state::{PROBATION_FILE, Probation};
use tentacle_updater::swap::remove_tree;
use tentacle_updater::verify::Expected;

/// Lancements ratés tolérés avant le retour arrière.
const PROBATION_LAUNCHES: i64 = 2;
/// L'argument qui dit à l'app relancée quel écran rouvrir.
pub const RESUME_ROUTE: &str = "--resume-route=";

/// Une copie prête à être posée.
#[derive(Clone, Debug)]
pub struct Staged {
    pub path: PathBuf,
    pub expected: Expected,
}

/// De quoi lancer l'assistant.
#[derive(Clone, Debug)]
pub struct Installer {
    pub install: Install,
    /// L'assistant livré avec l'app en cours.
    pub helper: PathBuf,
    /// `<données>/update/`.
    pub state_dir: PathBuf,
    /// La ligne de commande de ce lancement (reprise à la relance).
    pub args: Vec<String>,
}

/// Ce que la fermeture doit poser sans bruit (le plan du moteur, tenu à jour par le pilote).
static AT_QUIT: Mutex<Option<(Installer, Staged)>> = Mutex::new(None);
/// La version en période d'essai pendant ce lancement.
static ON_TRIAL: Mutex<Option<(Installer, String)>> = Mutex::new(None);

/// Les options de l'app RELANCÉE : celles de CE lancement, telles quelles — lancée en
/// arrière-plan (`--background` : un banc), elle revient en arrière-plan ; lancée par
/// l'utilisateur, elle revient DEVANT lui, comme il l'attend. Seul change l'écran à
/// rouvrir : l'ancien part, le nouveau (s'il y en a un) s'ajoute.
pub(super) fn relaunch_args(args: &[String], route: &str) -> Vec<String> {
    let mut kept: Vec<String> = args
        .iter()
        .filter(|arg| !arg.starts_with(RESUME_ROUTE))
        .cloned()
        .collect();
    if !route.is_empty() {
        kept.push(format!("{RESUME_ROUTE}{route}"));
    }
    kept
}

impl Installer {
    fn base(&self, mode: &str, version: &str) -> Vec<OsString> {
        let mut argv: Vec<OsString> = vec![mode.into(), "--pid".into(), std::process::id().to_string().into()];
        argv.extend(["--app".into(), self.install.app.clone().into_os_string()]);
        argv.extend(["--exec".into(), self.install.exec.clone().into_os_string()]);
        argv.extend(["--state-dir".into(), self.state_dir.clone().into_os_string()]);
        argv.extend(["--version".into(), version.into()]);
        argv
    }

    /// La ligne de commande de la relance : celle de ce lancement, et l'écran à rouvrir.
    fn relaunch(&self, argv: &mut Vec<OsString>, route: &str) {
        argv.extend(["--relaunch".into(), "--".into()]);
        argv.extend(relaunch_args(&self.args, route).into_iter().map(OsString::from));
    }

    fn spawn(&self, helper: &Path, argv: &[OsString]) -> Result<(), &'static str> {
        // Copié hors du paquet : l'assistant ne doit pas vivre dans ce qu'il remplace.
        let helper = copy_helper(helper, &self.state_dir).map_err(|_| "helper-copy")?;
        let log = self.state_dir.join("helper.log");
        spawn_detached(&helper, argv, &log)
            .map(drop)
            .map_err(|_| "helper-spawn")
    }

    /// Lance l'assistant qui posera `staged` après la sortie de l'app. `route` : `Some`
    /// pour relancer (vide : l'accueil), `None` pour une pose silencieuse à la fermeture.
    pub fn apply(&self, staged: &Staged, route: Option<&str>) -> Result<(), &'static str> {
        let mut argv = self.base("apply", &staged.expected.version);
        argv.extend(["--staged".into(), staged.path.clone().into_os_string()]);
        for (key, value) in [
            ("--bundle-id", &staged.expected.bundle_id),
            ("--sha256", &staged.expected.sha256),
            ("--team", &staged.expected.team),
        ] {
            if !value.is_empty() {
                argv.extend([key.into(), value.into()]);
            }
        }
        if let Some(route) = route {
            self.relaunch(&mut argv, route);
        }
        self.spawn(&self.helper, &argv)
    }

    /// La nouvelle version ne tient pas : remettre l'ancienne et la relancer.
    fn rollback(&self, probation: &Probation) -> Result<(), &'static str> {
        let mut argv = self.base("rollback", &probation.version);
        argv.extend(["--previous".into(), probation.previous_path.clone().into()]);
        self.relaunch(&mut argv, "");
        // L'assistant de l'ANCIENNE version, s'il est resté dans le dossier d'état (il y a été
        // copié par elle) : celui de la version fautive l'est peut-être aussi.
        let kept = self.state_dir.join(HELPER_NAME);
        let source = if kept.is_file() {
            kept.with_extension("old")
        } else {
            self.helper.clone()
        };
        if kept.is_file() && std::fs::copy(&kept, &source).is_err() {
            return Err("helper-copy");
        }
        self.spawn(&source, &argv)
    }

    fn probation_file(&self) -> PathBuf {
        self.state_dir.join(PROBATION_FILE)
    }

    /// Ce lancement est-il le PREMIER de la version que l'assistant vient de poser (en essai, pas
    /// encore dite en bonne santé) ? À lire AVANT `check_probation`, qui compte ce lancement.
    pub fn just_installed(&self, current: &str) -> bool {
        Probation::load(&self.probation_file())
            .is_some_and(|p| p.version == current && !p.healthy && p.launches == 0 && p.rolled_back.is_empty())
    }

    /// Au lancement : la version posée a-t-elle été abandonnée (`Err(version)` : à dire au
    /// moteur), tient-elle (`Ok(true)`), ou faut-il QUITTER pour revenir en arrière (`Ok(false)`) ?
    pub fn check_probation(&self, current: &str) -> Result<bool, String> {
        let file = self.probation_file();
        let Some(mut probation) = Probation::load(&file) else {
            return Ok(true);
        };
        if !probation.rolled_back.is_empty() {
            let abandoned = std::mem::take(&mut probation.rolled_back);
            let _ = probation.save(&file);
            return Err(abandoned);
        }
        if probation.version != current || probation.healthy {
            return Ok(true);
        }
        probation.launches += 1;
        if probation.launches > PROBATION_LAUNCHES {
            let restorable = [&probation.previous_path, &probation.app_path];
            if restorable
                .iter()
                .all(|path| !path.is_empty() && Path::new(path).exists())
            {
                eprintln!(
                    "[update] {current} ne démarre pas ({} essais) : retour arrière",
                    probation.launches
                );
                if self.rollback(&probation).is_ok() {
                    // La période d'essai appartient désormais à l'assistant : ne pas l'écraser.
                    return Ok(false);
                }
            }
            // Sans ancienne copie (effacée, app déplacée) : on cesse de compter plutôt que de
            // quitter à chaque lancement.
            probation.previous_path.clear();
            probation.healthy = true;
        }
        let _ = probation.save(&file);
        Ok(true)
    }

    /// La version en essai tient (10 s après l'ouverture, ou fermeture propre) : l'ancienne
    /// copie peut partir. `erase` : l'effacer tout de suite (hors du fil de l'interface).
    pub fn mark_healthy(&self, current: &str, erase: bool) {
        let file = self.probation_file();
        let Some(mut probation) = Probation::load(&file).filter(|p| p.version == current) else {
            return;
        };
        let previous = std::mem::take(&mut probation.previous_path);
        probation.healthy = true;
        if !erase {
            probation.previous_path = previous.clone();
        }
        let _ = probation.save(&file);
        if erase && !previous.is_empty() {
            remove_tree(Path::new(&previous));
        }
    }
}

/// Le pilote dit ce que la fermeture doit poser (ou rien).
pub fn set_at_quit(plan: Option<(Installer, Staged)>) {
    if let Ok(mut slot) = AT_QUIT.lock() {
        *slot = plan;
    }
}

/// Le pilote dit quelle version est en essai (une fermeture PROPRE prouve qu'elle marche).
pub fn set_on_trial(trial: Option<(Installer, String)>) {
    if let Ok(mut slot) = ON_TRIAL.lock() {
        *slot = trial;
    }
}

/// Une copie prête se pose sans bruit (effective au prochain lancement). Une seule fois.
fn apply_at_quit() {
    let Some((installer, staged)) = AT_QUIT.lock().ok().and_then(|mut slot| slot.take()) else {
        return;
    };
    if installer.apply(&staged, None).is_err() {
        eprintln!("[update] pose à la fermeture impossible");
    }
}

/// La fermeture PROPRE de l'app (la boucle de fenêtres a rendu la main) : la version en
/// essai a donc fonctionné, et une copie prête se pose.
pub fn on_quit() {
    if let Some((installer, current)) = ON_TRIAL.lock().ok().and_then(|mut slot| slot.take()) {
        installer.mark_healthy(&current, false);
    }
    apply_at_quit();
}

#[cfg(unix)]
extern "C" fn at_exit() {
    // ⌘Q de macOS quitte par `exit` sans rendre la main à la boucle : la pose se fait ici.
    // Pas la « bonne santé » : un plantage passe aussi par ici.
    apply_at_quit();
}

/// Branche la pose à la fermeture sur la sortie du processus (une fois).
pub fn hook_exit() {
    #[cfg(unix)]
    {
        static HOOKED: std::sync::Once = std::sync::Once::new();
        // SAFETY : `at_exit` est une fonction C sans argument, valide pour toute la vie du processus.
        HOOKED.call_once(|| unsafe {
            libc::atexit(at_exit);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::relaunch_args;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn a_background_launch_relaunches_in_the_background() {
        let relaunched = relaunch_args(&args(&["--background", "--mute", "--user-data=/p"]), "/about");
        assert_eq!(
            relaunched,
            args(&["--background", "--mute", "--user-data=/p", "--resume-route=/about"])
        );
    }

    #[test]
    fn a_user_launch_relaunches_in_front() {
        // Aucune option d'arrière-plan n'est inventée : l'app revient devant l'utilisateur.
        let relaunched = relaunch_args(&args(&["--mute"]), "/");
        assert!(!relaunched.iter().any(|arg| arg == "--background"));
        assert_eq!(relaunched, args(&["--mute", "--resume-route=/"]));
    }

    #[test]
    fn the_previous_route_is_replaced_and_an_empty_one_adds_nothing() {
        let before = args(&["--background", "--resume-route=/library/x"]);
        assert_eq!(
            relaunch_args(&before, "/about"),
            args(&["--background", "--resume-route=/about"])
        );
        assert_eq!(relaunch_args(&before, ""), args(&["--background"]));
    }
}
