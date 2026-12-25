//! Les GRANDS blocs directement au système, sous macOS (≥ 256 Kio ; I-7, vague 4I) et sous Linux (≥ 64 Kio ;
//! 03/12/2026, le seuil abaissé le 25/12) ; le reste à mimalloc.
//!
//! Mesuré (accueil, bibliothèque) : chaque image décodée coûtait DEUX fois à l'empreinte — sa
//! texture, et sa copie processeur. Le cache des images rend pourtant cette copie dès que l'image est
//! dans l'atlas, en la remplaçant par un « fantôme » de zéros (`images/eviction.rs`) — gratuit
//! seulement si ces zéros sont des pages NEUVES jamais touchées. Or mimalloc GARDE la mémoire
//! libérée (les tampons de décodage, les copies rendues) et la réutilise : un `vec![0; n]` y est
//! remis à zéro à la main, page par page — chaque fantôme coûtait autant que l'image. Ici :
//! - un grand bloc est un `mmap` anonyme : ses pages sont à zéro sans y toucher (`alloc_zeroed`
//!   n'écrit rien), et ne comptent qu'une fois écrites ;
//! - libéré, il est rendu au système AUSSITÔT (`munmap`) : rien ne traîne après un gros décodage.
//!
//! Linux, mesuré le 03/12 (accueil à l'échelle 2, 28 images) : sans cela chaque fantôme pesait son
//! image (mimalloc remet à zéro une mémoire qu'il réutilise) ; un bloc qui grandit (`Vec`) suit par
//! `mremap`, sans copie.
//!
//! Linux, le seuil (25/12, relevé par `heap_pages.rs`, une bibliothèque de 2 480 films) : mimalloc range les blocs de 64
//! à 256 Kio dans des pages de 512 Kio et de 4 Mio, une par taille ET par fil ; une affiche encodée gardée y retient
//! toute la page, sur vingt-six fils. 12 Mo occupés pour 6 vivants à la seule taille de 160 Kio. À 64 Kio au lieu de 256,
//! le ramassage entier compris (`allocator::sweep`), même binaire : 126 → 107 Mo à l'accueil, 147 → 122 à l'ouverture
//! de la bibliothèque, 176 → 142 défilée ; le même processeur par image (médiane 5,3 ms, p95 7). À 32 Kio, 2 à 6 Mo
//! de moins seulement : on s'en tient à 64. macOS garde le seuil qui y a été mesuré.
//!
//! NB : mimalloc étiquette ses pages 100, l'étiquette `VM_MEMORY_IOACCELERATOR` de macOS — la ligne
//! « IOAccelerator » de `footprint` est donc, pour l'essentiel, NOTRE tas, pas la carte graphique.
//! Ces grands blocs-ci portent l'étiquette des données d'application (240).
use std::alloc::{GlobalAlloc, Layout};

/// À partir de cette taille, un bloc va au système (une affiche décodée : ~0,5 Mo).
/// Sous Windows, `BIG`, `PAGE` et `big` ne servent qu'aux essais : l'allocateur y délègue tout à mimalloc.
#[cfg_attr(windows, allow(dead_code))]
pub const BIG: usize = if cfg!(target_os = "linux") {
    64 * 1024
} else {
    256 * 1024
};
/// La plus petite page (Mac Intel, Linux x86-64) : un `mmap` est toujours aligné au moins sur elle.
#[cfg_attr(windows, allow(dead_code))]
const PAGE: usize = 4096;
/// Les systèmes où un grand bloc est un `mmap` anonyme.
#[cfg_attr(windows, allow(dead_code))]
const MAPPED: bool = cfg!(any(target_os = "macos", target_os = "linux"));

/// mimalloc pour le reste.
pub struct BigAlloc(pub mimalloc::MiMalloc);

#[cfg(target_os = "macos")]
mod sys {
    use std::ffi::c_void;

    unsafe extern "C" {
        fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
    }
    const PROT_READ: i32 = 0x1;
    const PROT_WRITE: i32 = 0x2;
    const MAP_PRIVATE: i32 = 0x2;
    const MAP_ANON: i32 = 0x1000;
    /// `VM_MAKE_TAG(VM_MEMORY_APPLICATION_SPECIFIC_1)` : l'étiquette des pages, passée comme `fd`.
    const TAG: i32 = 240 << 24;

    /// Des pages neuves (à zéro) ; nul en cas d'échec.
    pub fn map(len: usize) -> *mut u8 {
        // SAFETY : un `mmap` anonyme privé, sans adresse imposée.
        let at = unsafe {
            mmap(
                std::ptr::null_mut(),
                len,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANON,
                TAG,
                0,
            )
        };
        if at as isize == -1 {
            std::ptr::null_mut()
        } else {
            at.cast()
        }
    }

    /// Rend des pages obtenues par `map` (même longueur).
    pub unsafe fn unmap(at: *mut u8, len: usize) {
        // SAFETY : l'appelant rend exactement un bloc de `map`.
        unsafe { munmap(at.cast(), len) };
    }

    /// macOS n'a pas de `mremap` : l'appelant copie.
    pub unsafe fn remap(_at: *mut u8, _len: usize, _new_len: usize) -> Option<*mut u8> {
        None
    }
}

#[cfg(target_os = "linux")]
mod sys {
    /// Des pages neuves (à zéro) ; nul en cas d'échec.
    pub fn map(len: usize) -> *mut u8 {
        // SAFETY : un `mmap` anonyme privé, sans adresse imposée.
        let at = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if at == libc::MAP_FAILED {
            std::ptr::null_mut()
        } else {
            at.cast()
        }
    }

    /// Rend des pages obtenues par `map` (même longueur).
    pub unsafe fn unmap(at: *mut u8, len: usize) {
        // SAFETY : l'appelant rend exactement un bloc de `map`.
        unsafe { libc::munmap(at.cast(), len) };
    }

    /// Le bloc à sa nouvelle longueur, déplacé s'il le faut, SANS copie (les pages changent
    /// d'adresse, celles qui s'ajoutent sont neuves) ; nul en cas d'échec — l'ancien bloc reste.
    pub unsafe fn remap(at: *mut u8, len: usize, new_len: usize) -> Option<*mut u8> {
        // SAFETY : l'appelant donne exactement un bloc de `map` ; sans adresse imposée.
        let moved = unsafe { libc::mremap(at.cast(), len, new_len, libc::MREMAP_MAYMOVE) };
        Some(if moved == libc::MAP_FAILED {
            std::ptr::null_mut()
        } else {
            moved.cast()
        })
    }
}

/// Ce bloc va-t-il au système ? (Décidé sur la disposition : la même à l'allocation et à la libération.)
#[inline]
#[cfg_attr(windows, allow(dead_code))]
fn big(layout: &Layout) -> bool {
    MAPPED && layout.size() >= trace::from(BIG) && layout.align() <= PAGE
}

/// Le relevé du tas d'un banc, et son seuil (`heap_trace.rs`) ; rien ailleurs.
mod trace {
    #[cfg(all(feature = "bench", target_os = "linux"))]
    pub use crate::heap_trace::{born, from, gone};

    #[cfg(not(all(feature = "bench", target_os = "linux")))]
    #[inline(always)]
    pub const fn from(size: usize) -> usize {
        size
    }

    #[cfg(not(all(feature = "bench", target_os = "linux")))]
    #[inline(always)]
    #[cfg_attr(windows, allow(dead_code))]
    pub fn born(_at: *mut u8, _size: usize) {}
    #[cfg(not(all(feature = "bench", target_os = "linux")))]
    #[inline(always)]
    #[cfg_attr(windows, allow(dead_code))]
    pub fn gone(_at: *mut u8) {}
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
unsafe impl GlobalAlloc for BigAlloc {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let at = if big(&layout) {
            sys::map(layout.size())
        } else {
            // SAFETY : délégué tel quel.
            unsafe { self.0.alloc(layout) }
        };
        trace::born(at, layout.size());
        at
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let at = if big(&layout) {
            // Des pages neuves sont déjà à zéro : rien à écrire.
            sys::map(layout.size())
        } else {
            // SAFETY : délégué tel quel.
            unsafe { self.0.alloc_zeroed(layout) }
        };
        trace::born(at, layout.size());
        at
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        trace::gone(ptr);
        if big(&layout) {
            // SAFETY : `ptr` vient de `map(layout.size())` (même disposition, même décision).
            unsafe { sys::unmap(ptr, layout.size()) };
            return;
        }
        // SAFETY : délégué tel quel.
        unsafe { self.0.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY : `new_size` non nul et sans débordement une fois aligné (contrat de `realloc`).
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        // Chez mimalloc, ou d'un grand bloc à un autre sous Linux (les mêmes pages, ailleurs s'il le faut) : le bloc
        // change de taille, sans copie.
        let moved = if !big(&layout) && !big(&new_layout) {
            // SAFETY : délégué tel quel.
            Some(unsafe { self.0.realloc(ptr, layout, new_size) })
        } else if big(&layout) && big(&new_layout) {
            // SAFETY : `ptr` vient de `map(layout.size())`.
            unsafe { sys::remap(ptr, layout.size(), new_size) }
        } else {
            None
        };
        if let Some(moved) = moved {
            if !moved.is_null() {
                trace::gone(ptr);
                trace::born(moved, new_size);
            }
            return moved;
        }
        // Un côté au moins est un grand bloc : nouveau bloc, copie, rendu de l'ancien.
        // SAFETY : disposition valide ; les deux blocs ne se recouvrent pas.
        unsafe {
            let fresh = self.alloc(new_layout);
            if !fresh.is_null() {
                std::ptr::copy_nonoverlapping(ptr, fresh, layout.size().min(new_size));
                self.dealloc(ptr, layout);
            }
            fresh
        }
    }
}

/// Windows : mimalloc seul.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
unsafe impl GlobalAlloc for BigAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { self.0.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        unsafe { self.0.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { self.0.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        unsafe { self.0.realloc(ptr, layout, new_size) }
    }
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
#[path = "big_alloc_tests.rs"]
mod footprint_tests;

#[cfg(test)]
mod tests {
    use super::{BIG, MAPPED, big};
    use std::alloc::Layout;

    #[test]
    fn seuls_les_grands_blocs_alignes_vont_au_systeme() {
        assert!(!big(&Layout::from_size_align(BIG - 1, 8).unwrap()));
        assert_eq!(big(&Layout::from_size_align(BIG, 1).unwrap()), MAPPED);
        assert!(
            !big(&Layout::from_size_align(BIG, 1 << 20).unwrap()),
            "alignement hors page"
        );
    }

    /// Le binaire de l'essai a cet allocateur : un grand vecteur à zéro, agrandi, rétréci, rendu.
    #[test]
    fn un_grand_vecteur_vit_et_meurt_par_le_systeme() {
        let mut zeros = vec![0u8; 3 * BIG];
        assert!(zeros.iter().all(|byte| *byte == 0), "pages neuves à zéro");
        zeros[BIG] = 7;
        zeros.resize(5 * BIG, 1);
        assert_eq!((zeros[BIG], zeros[5 * BIG - 1]), (7, 1));
        zeros.truncate(10);
        zeros.shrink_to_fit();
        assert_eq!(zeros.len(), 10);
        let mut growing: Vec<u64> = Vec::new();
        for n in 0..200_000u64 {
            growing.push(n);
        }
        assert_eq!(growing.iter().sum::<u64>(), 199_999 * 200_000 / 2);
    }
}
