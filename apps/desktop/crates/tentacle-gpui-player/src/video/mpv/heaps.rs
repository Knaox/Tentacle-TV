//! La mémoire que mpv laisse à la sortie du lecteur. Sa réserve (jusqu'à 512 Mio d'un film 4K, le
//! choix de la référence) et ses images sont libérées par `mpv_terminate_destroy`, mais le tas de
//! Windows GARDE engagées les pages libérées : mesuré sur la VM (17/11), 2 min d'un film 4K HDR,
//! mémoire privée 873 Mo avant la lecture, 1 325 Mo encore 90 s après sa fermeture. Une fois le
//! cœur détruit, chaque tas du processus est compacté (`HeapCompact` : fusionne les blocs libres et
//! REND les grands au système). Linux : le `malloc` de glibc (celui de mpv et de FFmpeg : mimalloc
//! ne sert que le code Rust) garde de même les pages libérées dans ses tas, un par fil de mpv ;
//! `malloc_trim` les rend au système. Ailleurs : rien (macOS rend ses zones lui-même).
//!
//! Linux, AVANT toute lecture (`tune`) : les gros blocs restent HORS des tas. Par défaut, le seuil
//! au-delà duquel glibc sert un bloc par `mmap` (128 Kio) MONTE tout seul, jusqu'à 32 Mio, dès qu'un
//! gros bloc est libéré : les paquets vidéo d'un film (300 Kio en moyenne à 60 Mbit/s, 4 Mio pour une
//! image clé) et les tables par image de FFmpeg finissent alors dans les tas des fils de mpv, qu'ils
//! morcellent — et `malloc_trim` ne rend qu'un tas dont le SOMMET est libre. Seuil FIXÉ à 128 Kio :
//! chaque gros bloc retourne au système à sa libération. Mesuré au banc `mem` (4K HDR10, six lectures
//! enchaînées) : 20 Mo de moins en lecture, et après l'arrêt la mémoire anonyme revient à 2 Mo près
//! de ce qu'elle était avant la première lecture (+16 Mo sans le réglage).

#[cfg(windows)]
pub fn give_back() {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Memory::{GetProcessHeaps, HEAP_NONE, HeapCompact};
    let mut heaps = [HANDLE::default(); 64];
    // SAFETY : des poignées de tas du processus, lues à l'instant ; un tas détruit entre-temps
    // fait échouer `HeapCompact`, sans effet.
    unsafe {
        let count = (GetProcessHeaps(&mut heaps) as usize).min(heaps.len());
        for heap in &heaps[..count] {
            HeapCompact(*heap, HEAP_NONE);
        }
    }
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn give_back() {
    unsafe extern "C" {
        fn malloc_trim(pad: usize) -> i32;
    }
    // SAFETY : fonction de glibc, sûre depuis n'importe quel fil (elle prend le verrou de chaque tas).
    unsafe {
        malloc_trim(0);
    }
}

#[cfg(not(any(windows, all(target_os = "linux", target_env = "gnu"))))]
pub fn give_back() {}

/// Linux (glibc) : le seuil de `mmap` fixé — voir l'en-tête. Vaut pour tout le processus (mpv, FFmpeg,
/// le pilote graphique : le code Rust, lui, alloue par mimalloc) ; à appeler une fois, au lancement.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn tune() {
    /// `M_MMAP_THRESHOLD` de `malloc.h`.
    const MMAP_THRESHOLD: i32 = -3;
    unsafe extern "C" {
        fn mallopt(param: i32, value: i32) -> i32;
    }
    // SAFETY : fonction de glibc ; elle ne fait que régler l'allocateur (et fige son seuil dynamique).
    unsafe {
        mallopt(MMAP_THRESHOLD, 128 * 1024);
    }
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub fn tune() {}
