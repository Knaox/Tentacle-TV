//! TENTACLE (retouche n° 4) — QUAND une page identique ne se redessine pas, et la comparaison d'octets.
//! PUR, testé (`rustc --test` sur ce fichier : la crate retouchée ne compile pas ses essais seule).
use std::mem::size_of_val;
use std::slice;
use std::time::Duration;

/// Deux images à moins de cela l'une de l'autre sont une RAFALE : GPUI représente exprès la même image à
/// la cadence de l'écran pendant une seconde après un geste (l'écran garde sa cadence haute) — celles-là
/// se dessinent toujours. Seule une image identique qui arrive APRÈS ce délai est épargnée.
pub const BURST: Duration = Duration::from_millis(100);
/// Au-delà, une scène n'est pas gardée pour comparaison (une page chargée change d'une image à
/// l'autre ; la garder coûterait une copie par image pour rien).
pub const MAX_BYTES: usize = 256 * 1024;

/// L'image demandée est-elle épargnée ? `same` : la scène, la taille et l'atlas sont ceux de l'image à
/// l'écran ; `since` : le temps écoulé depuis cette image.
pub fn spared(same: bool, since: Duration) -> bool {
    same && since >= BURST
}

/// Les octets d'une liste de primitives (des structures `repr(C)` sans bourrage, que GPUI relit déjà
/// en octets pour ses tampons d'instances).
pub fn bytes_of<T: Copy>(list: &[T]) -> &[u8] {
    // SAFETY : la tranche couvre exactement la liste empruntée ; `T` est sans octet de bourrage.
    unsafe { slice::from_raw_parts(list.as_ptr().cast::<u8>(), size_of_val(list)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_frame_is_always_drawn() {
        assert!(!spared(false, Duration::from_secs(10)));
        assert!(!spared(false, Duration::ZERO));
    }

    #[test]
    fn the_same_frame_inside_a_burst_is_drawn() {
        // GPUI représente la même image toutes les 8 ms pendant une seconde après un geste.
        assert!(!spared(true, Duration::from_millis(8)));
        assert!(!spared(true, Duration::from_millis(99)));
    }

    #[test]
    fn the_same_frame_asked_again_later_is_spared() {
        // Une vue qui se réveille sept fois par seconde sans rien changer (le lecteur, commandes cachées).
        assert!(spared(true, Duration::from_millis(147)));
        assert!(spared(true, Duration::from_secs(60)));
    }

    #[test]
    fn bytes_compare_whole_lists() {
        let (a, b, c) = ([1u32, 2, 3], [1u32, 2, 3], [1u32, 2, 4]);
        assert_eq!(bytes_of(&a), bytes_of(&b));
        assert_ne!(bytes_of(&a), bytes_of(&c));
        assert_eq!(bytes_of(&a).len(), 12);
        assert!(bytes_of::<u32>(&[]).is_empty());
    }
}
