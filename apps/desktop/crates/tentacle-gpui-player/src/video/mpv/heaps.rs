//! La mémoire que mpv laisse à la sortie du lecteur. Sa réserve (jusqu'à 512 Mio d'un film 4K, le
//! choix de la référence) et ses images sont libérées par `mpv_terminate_destroy`, mais le tas de
//! Windows GARDE engagées les pages libérées : mesuré sur la VM (17/11), 2 min d'un film 4K HDR,
//! mémoire privée 873 Mo avant la lecture, 1 325 Mo encore 90 s après sa fermeture. Une fois le
//! cœur détruit, chaque tas du processus est compacté (`HeapCompact` : fusionne les blocs libres et
//! REND les grands au système). Ailleurs : rien (macOS rend ses zones lui-même).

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

#[cfg(not(windows))]
pub fn give_back() {}
