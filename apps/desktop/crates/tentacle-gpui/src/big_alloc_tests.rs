//! La preuve du mécanisme, sans écran : l'EMPREINTE du processus (macOS : la colonne « Mémoire » du
//! Moniteur d'activité, `ri_phys_footprint` ; Linux : sa mémoire anonyme, `RssAnon`) quand on
//! remplace des images décodées par leurs « fantômes » de zéros (`images/eviction.rs`).
use std::alloc::{GlobalAlloc, Layout};

#[cfg(target_os = "macos")]
mod probe {
    #[repr(C)]
    #[derive(Default)]
    struct RusageInfoV0 {
        uuid: [u8; 16],
        user_time: u64,
        system_time: u64,
        pkg_idle_wkups: u64,
        interrupt_wkups: u64,
        pageins: u64,
        wired_size: u64,
        resident_size: u64,
        phys_footprint: u64,
        proc_start_abstime: u64,
        proc_exit_abstime: u64,
    }

    unsafe extern "C" {
        fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut RusageInfoV0) -> i32;
        fn getpid() -> i32;
    }

    pub fn footprint_mb() -> f64 {
        let mut info = RusageInfoV0::default();
        // SAFETY : notre propre pid, saveur 0 (`RUSAGE_INFO_V0`), tampon de la bonne forme.
        let done = unsafe { proc_pid_rusage(getpid(), 0, &mut info) };
        assert_eq!(done, 0, "proc_pid_rusage");
        info.phys_footprint as f64 / 1_048_576.0
    }
}

/// Linux : la mémoire ANONYME résidente du processus (`RssAnon`) — ce que le tas tient vraiment.
#[cfg(target_os = "linux")]
mod probe {
    pub fn footprint_mb() -> f64 {
        let status = std::fs::read_to_string("/proc/self/status").expect("/proc/self/status");
        let line = status
            .lines()
            .find(|line| line.starts_with("RssAnon:"))
            .expect("RssAnon");
        let kb: f64 = line
            .split_whitespace()
            .nth(1)
            .and_then(|kb| kb.parse().ok())
            .expect("Kio");
        kb / 1024.0
    }
}

use probe::footprint_mb;

const IMAGE: usize = 540 * 1024; // une affiche décodée (300 × 450 × 4)
const COUNT: usize = 64; // ~34 Mo d'affiches

/// Décode (écrit) puis rend `COUNT` images, puis pose `COUNT` fantômes de zéros ; ce que les
/// fantômes ont coûté, en Mo.
fn ghosts_cost(alloc: &dyn GlobalAlloc) -> f64 {
    let layout = Layout::from_size_align(IMAGE, 1).unwrap();
    // SAFETY : allocations de `layout`, écrites dans leurs bornes, rendues avec la même disposition.
    unsafe {
        let decoded: Vec<*mut u8> = (0..COUNT).map(|_| alloc.alloc(layout)).collect();
        for &image in &decoded {
            std::ptr::write_bytes(image, 0xA5, IMAGE);
        }
        for image in decoded {
            alloc.dealloc(image, layout);
        }
        let before = footprint_mb();
        let ghosts: Vec<*mut u8> = (0..COUNT).map(|_| alloc.alloc_zeroed(layout)).collect();
        let cost = footprint_mb() - before;
        for ghost in ghosts {
            alloc.dealloc(ghost, layout);
        }
        cost
    }
}

/// Décode (écrit) puis rend `count` blocs de `size` octets : ce qui RESTE à l'empreinte, en Mo.
fn retained_after_free(alloc: &dyn GlobalAlloc, size: usize, count: usize) -> f64 {
    let layout = Layout::from_size_align(size, 1).unwrap();
    let before = footprint_mb();
    // SAFETY : allocations de `layout`, écrites dans leurs bornes, rendues avec la même disposition.
    unsafe {
        let blocks: Vec<*mut u8> = (0..count).map(|_| alloc.alloc(layout)).collect();
        for &block in &blocks {
            std::ptr::write_bytes(block, 0xA5, size);
        }
        for block in blocks {
            alloc.dealloc(block, layout);
        }
    }
    footprint_mb() - before
}

const SHEET: usize = 3200 * 1800 * 4; // une planche de trickplay décodée (~22 Mo)

#[test]
fn les_fantomes_et_les_grands_decodages_ne_restent_pas_a_l_empreinte() {
    let ours = super::BigAlloc(mimalloc::MiMalloc);
    let (ghosts, sheets) = (ghosts_cost(&ours), retained_after_free(&ours, SHEET, 4));
    let (mi_ghosts, mi_sheets) = (
        ghosts_cost(&mimalloc::MiMalloc),
        retained_after_free(&mimalloc::MiMalloc, SHEET, 4),
    );
    eprintln!(
        "fantômes de {COUNT} affiches : {ghosts:.1} Mo (mimalloc seul : {mi_ghosts:.1}) ; \
         4 planches décodées puis rendues, gardées : {sheets:.1} Mo (mimalloc seul : {mi_sheets:.1})"
    );
    assert!(ghosts < 4.0, "fantômes : {ghosts:.1} Mo");
    assert!(sheets < 4.0, "planches rendues : {sheets:.1} Mo");
}
