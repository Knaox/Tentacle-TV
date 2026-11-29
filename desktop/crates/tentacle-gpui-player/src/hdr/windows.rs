//! Windows : le mode HDR de l'écran, basculé le temps d'une lecture (`display_hdr_windows.cpp` de la
//! coquille CEF, même API, mêmes règles, même mémoire par cible). `DisplayConfigSetDeviceInfo` avec
//! SET_ADVANCED_COLOR_STATE, la voie documentée des utilitaires de bascule ; les cibles se
//! retrouvent par `QueryDisplayConfig`. L'état d'origine est retenu PAR CIBLE (un poste à deux
//! écrans peut en avoir un en HDR et l'autre non) et rendu tel quel à la sortie.

use std::sync::Mutex;

use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE,
    DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
    DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE, DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo,
    GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
};
use windows::Win32::Foundation::{ERROR_SUCCESS, LUID};

#[derive(Clone, Copy)]
struct Target {
    adapter: LUID,
    id: u32,
}

impl Target {
    fn same(&self, other: &Target) -> bool {
        self.id == other.id
            && self.adapter.LowPart == other.adapter.LowPart
            && self.adapter.HighPart == other.adapter.HighPart
    }
}

/// L'état d'origine des cibles basculées ; `None` tant que rien n'a été basculé.
static BEFORE: Mutex<Option<Vec<(Target, bool)>>> = Mutex::new(None);

/// Les cibles d'affichage actives ; vide si l'énumération échoue.
fn active_targets() -> Vec<Target> {
    let (mut path_count, mut mode_count) = (0u32, 0u32);
    // SAFETY : deux compteurs à nous, que l'appel remplit.
    if unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count) } != ERROR_SUCCESS
    {
        return Vec::new();
    }
    let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
    let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
    // SAFETY : les tableaux ont la taille que l'appel précédent a dite ; les compteurs suivent.
    let read = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            None,
        )
    };
    if read != ERROR_SUCCESS {
        return Vec::new();
    }
    paths
        .iter()
        .take(path_count as usize)
        .map(|path| Target {
            adapter: path.targetInfo.adapterId,
            id: path.targetInfo.id,
        })
        .collect()
}

/// (pris en charge, activé) d'une cible.
fn read_state(target: &Target) -> Option<(bool, bool)> {
    let mut info = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO::default();
    info.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO;
    info.header.size = std::mem::size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32;
    info.header.adapterId = target.adapter;
    info.header.id = target.id;
    // SAFETY : le paquet commence par son en-tête, sa taille est la sienne.
    if unsafe { DisplayConfigGetDeviceInfo(&mut info.header) } != 0 {
        return None;
    }
    // SAFETY : l'union se lit comme un entier (bit 0 : pris en charge, bit 1 : activé).
    let value = unsafe { info.Anonymous.value };
    Some((value & 1 != 0, value & 2 != 0))
}

fn write_state(target: &Target, active: bool) -> bool {
    let mut set = DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE::default();
    set.header.r#type = DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE;
    set.header.size = std::mem::size_of::<DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE>() as u32;
    set.header.adapterId = target.adapter;
    set.header.id = target.id;
    set.Anonymous.value = u32::from(active);
    // SAFETY : le paquet commence par son en-tête, sa taille est la sienne.
    unsafe { DisplayConfigSetDeviceInfo(&set.header) == 0 }
}

/// (un écran SAIT faire du HDR, un écran EST en HDR).
pub(super) fn probe() -> (bool, bool) {
    active_targets()
        .iter()
        .filter_map(read_state)
        .fold((false, false), |(supported, active), (s, a)| {
            (supported || s, active || a)
        })
}

/// Bascule en HDR les écrans qui le savent ; vrai si au moins un l'est ensuite. La mémoire n'est
/// écrite qu'à la PREMIÈRE bascule, l'activation retentée à chaque appel (une lecture d'avant qui
/// n'aurait pas rendu l'écran ne doit pas faire répondre « oui » sans rien basculer).
pub(super) fn enable() -> bool {
    let targets = active_targets();
    let mut before = BEFORE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let first = before.is_none();
    let mut memory = before.clone().unwrap_or_default();
    let mut at_least_one = false;
    for target in &targets {
        let Some((supported, active)) = read_state(target) else {
            continue;
        };
        if !supported {
            continue;
        }
        if first {
            memory.push((*target, active));
        }
        if active || write_state(target, true) {
            at_least_one = true;
        }
    }
    if memory.is_empty() {
        return false;
    }
    if first {
        *before = Some(memory);
    }
    at_least_one
}

/// Rend chaque écran basculé à son état d'origine.
pub(super) fn restore() {
    let Some(memory) = BEFORE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take() else {
        return;
    };
    for target in active_targets() {
        for (remembered, was_active) in &memory {
            if target.same(remembered)
                && let Some((_, active)) = read_state(&target)
                && active != *was_active
            {
                write_state(&target, *was_active);
            }
        }
    }
}
