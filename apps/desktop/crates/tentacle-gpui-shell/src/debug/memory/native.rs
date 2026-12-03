//! La mémoire du processus sous macOS (`proc_pid_rusage` : le résident et l'EMPREINTE, le chiffre
//! du Moniteur d'activité) et sous Windows (`GetProcessMemoryInfo` : l'ensemble de travail, les
//! octets privés). ⚠️ Écrit d'après la documentation des deux systèmes, JAMAIS éprouvé sur une
//! vraie machine (ce poste est sous Linux) : à vérifier contre le Moniteur d'activité et le
//! Gestionnaire des tâches. La mémoire vidéo par processus ne se lit pas ici.
use super::ProcessMemory;

#[cfg(target_os = "macos")]
pub fn process() -> ProcessMemory {
    use std::ffi::{c_int, c_void};

    /// `struct rusage_info_v2` (`<sys/resource.h>`) : des compteurs de 64 bits après l'UUID.
    #[repr(C)]
    #[derive(Default)]
    struct RusageInfoV2 {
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
        child_user_time: u64,
        child_system_time: u64,
        child_pkg_idle_wkups: u64,
        child_interrupt_wkups: u64,
        child_pageins: u64,
        child_elapsed_abstime: u64,
        diskio_bytesread: u64,
        diskio_byteswritten: u64,
    }
    const RUSAGE_INFO_V2: c_int = 2;
    unsafe extern "C" {
        fn getpid() -> c_int;
        fn proc_pid_rusage(pid: c_int, flavor: c_int, buffer: *mut c_void) -> c_int;
    }
    let mut info = RusageInfoV2::default();
    // SAFETY : fonctions publiques de libproc ; le tampon a la taille de la saveur demandée (V2).
    let read = unsafe { proc_pid_rusage(getpid(), RUSAGE_INFO_V2, (&raw mut info).cast()) };
    if read != 0 {
        return ProcessMemory::default();
    }
    ProcessMemory {
        resident: Some(info.resident_size),
        private: Some(info.phys_footprint),
        ..ProcessMemory::default()
    }
}

#[cfg(windows)]
pub fn process() -> ProcessMemory {
    use std::ffi::c_void;

    /// `PROCESS_MEMORY_COUNTERS_EX` (`psapi.h`).
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut Counters, size: u32) -> i32;
    }
    let size = std::mem::size_of::<Counters>() as u32;
    let mut counters = Counters {
        cb: size,
        ..Counters::default()
    };
    // SAFETY : fonctions publiques de kernel32 ; le pseudo-descripteur du processus courant ne se
    // ferme pas, et la structure porte sa propre taille.
    let read = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &raw mut counters, size) };
    if read == 0 {
        return ProcessMemory::default();
    }
    ProcessMemory {
        resident: Some(counters.working_set_size as u64),
        private: Some(counters.private_usage as u64),
        peak: Some(counters.peak_working_set_size as u64),
        ..ProcessMemory::default()
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn process() -> ProcessMemory {
    ProcessMemory::default()
}
