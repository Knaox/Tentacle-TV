//! macOS : le tas du SYSTÈME (celui de mpv, FFmpeg, AppKit, Metal) en mode ÉCONOME (M-10, vague 4M).
//!
//! Notre code a son allocateur (`allocator.rs`) ; mpv et FFmpeg allouent par `malloc`, dans la zone par
//! défaut de libmalloc. Elle GARDE les pages de ses blocs libérés pour les resservir — mesuré après une
//! lecture 4K quittée : 9,7 Mo encore alloués, 138 Mo de pages libres gardées, toujours là 100 s plus
//! tard (empreinte 284 Mo pour un accueil à 112). `malloc_zone_pressure_relief` ne rend RIEN (0 Kio,
//! essayé aux vagues 4I, 4L et 4M, même sur un tas de quatre fils). Le mode « économe » de libmalloc
//! (`MallocSpaceEfficient`, celui des démons à mémoire comptée) rend les pages d'un bloc libéré au
//! système : même expérience, 854 Mo libérés → 5 Mo d'empreinte au lieu de 561.
//!
//! libmalloc lit ce réglage à son initialisation, AVANT `main`. Deux chemins :
//! - l'app EMPAQUETÉE le reçoit de LaunchServices (`LSEnvironment` de `packaging/macos/Info.plist.in`) :
//!   rien à faire ici ;
//! - lancée autrement (le binaire de développement, un banc, un terminal), elle se relance une fois, la
//!   variable posée (`exec` : même processus, même identifiant, quelques millisecondes — le binaire est
//!   déjà en mémoire). JAMAIS dans le bac à sable de l'App Store (`APP_SANDBOX_CONTAINER_ID`) : la relance
//!   d'un processus déjà enfermé n'y est pas éprouvée — sans `LSEnvironment`, il garde le tas d'office.
//!
//! `TENTACLE_SYSTEM_HEAP=default` : le tas d'office (le témoin d'une mesure) ; `MallocSpaceEfficient` déjà
//! posée (à 0 ou à 1) : on la respecte.

/// La variable de libmalloc. (Linux et Windows ne s'en servent qu'aux essais.)
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const VAR: &str = "MallocSpaceEfficient";

/// Ce qui décide d'une relance, tel que le processus l'a reçu.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Launch<'a> {
    /// La variable de libmalloc.
    pub current: Option<&'a str>,
    /// `TENTACLE_SYSTEM_HEAP`.
    pub opt_out: Option<&'a str>,
    /// Le binaire n'est lancé que pour dire ce qu'il porte (paquets, pré-vol de la livraison).
    pub build_info: bool,
    /// Le processus est dans le bac à sable de l'App Store.
    pub sandboxed: bool,
}

/// Faut-il se relancer ? PUR, testé.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn wants_relaunch(launch: Launch<'_>) -> bool {
    launch.current.is_none() && launch.opt_out != Some("default") && !launch.build_info && !launch.sandboxed
}

/// Relance le processus avec le tas économe, s'il le faut ; ne revient qu'en cas d'échec (le tas
/// d'office reste alors, rien d'autre ne change). À appeler EN PREMIER, quand le processus n'a qu'un fil.
#[cfg(target_os = "macos")]
pub fn relaunch_space_efficient() {
    use std::os::unix::process::CommandExt as _;
    let current = std::env::var(VAR).ok();
    let opt_out = std::env::var("TENTACLE_SYSTEM_HEAP").ok();
    let launch = Launch {
        current: current.as_deref(),
        opt_out: opt_out.as_deref(),
        build_info: std::env::args().nth(1).as_deref() == Some("--build-info"),
        sandboxed: std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some(),
    };
    if !wants_relaunch(launch) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    // SAFETY : le processus n'a encore qu'un fil (premier geste de `main`).
    unsafe { std::env::set_var(VAR, "1") };
    let error = std::process::Command::new(exe).args(std::env::args_os().skip(1)).exec();
    eprintln!("[mémoire] tas économe : relance impossible ({error}) — tas d'office");
}

/// Ailleurs : rien (Linux rend ses pages par `malloc_trim`, Windows n'a pas ce réglage).
#[cfg(not(target_os = "macos"))]
pub fn relaunch_space_efficient() {}

#[cfg(test)]
mod tests {
    use super::{Launch, wants_relaunch};

    #[test]
    fn an_ordinary_launch_relaunches_once() {
        assert!(wants_relaunch(Launch::default()));
        // Le relancé a la variable : il ne se relance pas (jamais de boucle).
        assert!(!wants_relaunch(Launch {
            current: Some("1"),
            ..Launch::default()
        }));
    }

    #[test]
    fn a_value_set_by_the_user_or_by_launch_services_is_kept() {
        assert!(!wants_relaunch(Launch {
            current: Some("0"),
            ..Launch::default()
        }));
    }

    #[test]
    fn the_witness_and_build_info_do_not_relaunch() {
        assert!(!wants_relaunch(Launch {
            opt_out: Some("default"),
            ..Launch::default()
        }));
        assert!(wants_relaunch(Launch {
            opt_out: Some("autre"),
            ..Launch::default()
        }));
        assert!(!wants_relaunch(Launch {
            build_info: true,
            ..Launch::default()
        }));
    }

    #[test]
    fn the_app_store_sandbox_never_relaunches() {
        assert!(!wants_relaunch(Launch {
            sandboxed: true,
            ..Launch::default()
        }));
    }
}
