//! Ce que la règle décide, APPLIQUÉ au système (M-4). Un `Keeper` par système, la même forme :
//! `apply(hold)` remplace ce qui était tenu par ce qui doit l'être — appelé sur le fil de
//! l'interface, seulement quand la décision change.
//!
//! - macOS : une assertion d'alimentation d'IOKit (`pmset -g assertions` la montre) ;
//! - Linux : le portail d'inhibition (`org.freedesktop.portal.Inhibit`), KDE comme GNOME ;
//! - Windows : l'état d'exécution du fil de l'interface (`SetThreadExecutionState`) ;
//! - ailleurs : rien.

#[cfg(target_os = "macos")]
#[path = "system/macos.rs"]
mod imp;
#[cfg(target_os = "linux")]
#[path = "system/linux.rs"]
mod imp;
#[cfg(windows)]
#[path = "system/windows.rs"]
mod imp;
#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod imp {
    use tentacle_core::playback::keep_awake::Hold;

    /// Un système sans moyen connu : rien n'est tenu, on retient seulement ce qui a été demandé.
    #[derive(Default)]
    pub struct Keeper {
        asked: Option<Hold>,
    }

    impl Keeper {
        pub fn apply(&mut self, hold: Hold) {
            self.asked = Some(hold);
        }
    }
}

pub use imp::Keeper;

/// La raison dite au système (elle se lit dans `pmset -g assertions`, dans l'inhibition du portail).
#[cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code))]
const REASON: &str = "Tentacle TV : lecture en cours";
