//! La mémoire que mpv laisse à la sortie du lecteur. Sa réserve (jusqu'à 512 Mio d'un film 4K, le
//! choix de la référence) et ses images sont libérées par `mpv_terminate_destroy`, mais le tas de
//! Windows GARDE engagées les pages libérées : mesuré sur la VM (17/11), 2 min d'un film 4K HDR,
//! mémoire privée 873 Mo avant la lecture, 1 325 Mo encore 90 s après sa fermeture. Une fois le
//! cœur détruit, chaque tas du processus est compacté (`HeapCompact` : fusionne les blocs libres et
//! REND les grands au système). Linux : le `malloc` de glibc (celui de mpv et de FFmpeg : mimalloc
//! ne sert que le code Rust) garde de même les pages libérées dans ses tas, un par fil de mpv ;
//! `malloc_trim` les rend au système. Ailleurs : rien (macOS rend ses zones lui-même).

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
