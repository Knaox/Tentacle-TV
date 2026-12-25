//! Le VERROU du profil : un fichier du dossier de données (`tentacle-profile.lock`), verrouillé par
//! le système (`flock`, `LockFileEx`) pour la vie du processus — le noyau le rend à la sortie, même
//! brutale (`_exit`, arrêt forcé) : jamais un verrou resté.
//!
//! Tout lancement du bureau le PREND s'il est libre (l'app livrée aussi : c'est ainsi qu'un
//! binaire de développement la voit ouverte). Occupé : un binaire de développement REFUSE de
//! s'ouvrir sur ce profil ; l'app livrée continue comme avant (rien ne change pour elle — une
//! seconde instance de l'app livrée reste une question à part).

use std::fs::{File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;

pub const LOCK_FILE: &str = "tentacle-profile.lock";

/// Le fichier verrouillé, gardé ouvert jusqu'à la sortie.
static HELD: OnceLock<File> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockState {
    /// À nous.
    Held,
    /// Une autre instance du bureau a ce profil.
    Busy,
    /// Le verrou ne se pose pas ici (système de fichiers sans verrou, dossier en lecture seule).
    Unavailable,
}

/// Que faire d'un verrou occupé ou impossible ? PUR, testé : seul un binaire de développement
/// s'arrête, et seulement quand une autre instance est là.
pub fn refuses(state: LockState, packaged: bool) -> bool {
    state == LockState::Busy && !packaged
}

pub const BUSY_EXIT_CODE: i32 = 5;

pub fn busy_message(dir: &Path) -> String {
    format!(
        "Ce profil est déjà ouvert par une autre instance du bureau ({}) : ferme-la d'abord, deux instances \
         ne partagent pas un profil en même temps.",
        dir.display()
    )
}

fn try_acquire(dir: &Path) -> (LockState, Option<File>) {
    let _ = std::fs::create_dir_all(dir);
    let opened = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(LOCK_FILE));
    let Ok(mut file) = opened else {
        return (LockState::Unavailable, None);
    };
    match file.try_lock() {
        Ok(()) => {
            // Qui le tient (un numéro de processus, rien d'autre) : pour qui regarde le fichier.
            let _ = file.set_len(0);
            let _ = writeln!(file, "{}", std::process::id());
            (LockState::Held, Some(file))
        }
        Err(TryLockError::WouldBlock) => (LockState::Busy, None),
        Err(TryLockError::Error(_)) => (LockState::Unavailable, None),
    }
}

/// Prend le verrou du profil pour la vie du processus.
pub fn acquire(dir: &Path) -> LockState {
    let (state, file) = try_acquire(dir);
    if let Some(file) = file {
        let _ = HELD.set(file);
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_dev_binary_stops_on_a_busy_profile() {
        assert!(refuses(LockState::Busy, false));
        assert!(!refuses(LockState::Busy, true), "l'app livrée continue comme avant");
        for packaged in [false, true] {
            assert!(!refuses(LockState::Held, packaged));
            assert!(!refuses(LockState::Unavailable, packaged));
        }
    }

    #[test]
    fn a_profile_is_held_once_and_freed_with_its_holder() {
        let dir = std::env::temp_dir().join(format!("tentacle-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (first, held) = try_acquire(&dir);
        assert_eq!(first, LockState::Held);
        // Un second descripteur (une autre instance) : occupé, tant que le premier vit.
        assert_eq!(try_acquire(&dir).0, LockState::Busy);
        drop(held);
        // Relu une fois rendu : sous Windows, un fichier verrouillé ne se lit pas.
        assert_eq!(
            std::fs::read_to_string(dir.join(LOCK_FILE)).expect("fichier").trim(),
            std::process::id().to_string()
        );
        assert_eq!(try_acquire(&dir).0, LockState::Held, "rendu avec son détenteur");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
