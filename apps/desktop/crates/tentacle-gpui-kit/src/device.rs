//! Les RÉGLAGES DE L'APPAREIL : les clés `tentacle_*` du stockage de l'app (celui que le moteur
//! emploie), lues et écrites SANS attendre — le thème (`tentacle_theme_mode`), ce qu'un écran
//! garde « sur cet appareil ». La coquille pose le stockage au démarrage (`install`).
//!
//! ```ignore
//! let mode = device::get("tentacle_theme_mode", cx);          // None : jamais réglé
//! device::set("tentacle_theme_mode", "light", cx);
//! ```
//! ⚠️ Les clés traversent : mêmes NOMS et mêmes FORMATS que la référence — jamais renommées. Un
//! réglage du COMPTE (langue, lecture, rappels masqués) passe par le moteur, pas par ici ; un
//! jeton ne se lit jamais par ici.
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, Global};

use crate::motion::setting;

/// Le stockage de l'app, tel que la coquille le prête.
pub trait DeviceStore {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, value: &str);
    fn remove(&self, key: &str);
}

struct Device(Rc<dyn DeviceStore>);

impl Global for Device {}

/// Posé par la coquille, une fois, avec le stockage du lancement.
pub fn install(store: Rc<dyn DeviceStore>, cx: &mut App) {
    cx.set_global(Device(store));
}

/// La valeur gardée ; `None` : jamais réglée (ou pas de stockage : un essai de composant).
pub fn get(key: &str, cx: &App) -> Option<String> {
    cx.try_global::<Device>()?.0.get(key)
}

pub fn set(key: &str, value: &str, cx: &App) {
    if let Some(device) = cx.try_global::<Device>() {
        device.0.set(key, value);
    }
}

pub fn remove(key: &str, cx: &App) {
    if let Some(device) = cx.try_global::<Device>() {
        device.0.remove(key);
    }
}

/// Le décalage horaire de l'APPAREIL, en minutes (Paris l'été : 120) — ce que le web lit par
/// `Date` (`-getTimezoneOffset()`) : « Aujourd'hui / Plus tôt », les dates écrites. Windows :
/// `GetTimeZoneInformation` (heure d'été comprise) — 0 avant le 18/11, d'où des heures en UTC.
pub fn tz_offset_minutes() -> i32 {
    #[cfg(unix)]
    {
        // SÛRETÉ : `time` et `localtime_r` n'écrivent que dans la structure qu'on leur prête.
        unsafe {
            let now = libc::time(std::ptr::null_mut());
            let mut local: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&now, &mut local).is_null() {
                return 0;
            }
            (local.tm_gmtoff / 60) as i32
        }
    }
    #[cfg(windows)]
    {
        use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
        let mut zone = TIME_ZONE_INFORMATION::default();
        // SÛRETÉ : n'écrit que dans la structure qu'on lui prête.
        let state = unsafe { GetTimeZoneInformation(&mut zone) };
        // `TIME_ZONE_ID_STANDARD` (1), `TIME_ZONE_ID_DAYLIGHT` (2) ; `TIME_ZONE_ID_INVALID` (u32::MAX).
        let bias = match state {
            1 => zone.Bias + zone.StandardBias,
            2 => zone.Bias + zone.DaylightBias,
            u32::MAX => return 0,
            _ => zone.Bias,
        };
        // Le biais de Windows est UTC − local, en minutes ; le web veut local − UTC.
        -bias
    }
    #[cfg(not(any(unix, windows)))]
    {
        0
    }
}

static REDUCED_MOTION: AtomicBool = AtomicBool::new(false);
static POWER_SAVING: AtomicBool = AtomicBool::new(false);

/// Les animations se calment-elles ? « Réduire les animations » du système (`prefers-reduced-motion`) ou son ÉCONOMIE
/// D'ÉNERGIE sur batterie (`power_saving`, M-8), sauf si le réglage « Animations » en décide autrement
/// (`motion::setting`) : la transition de page part d'un coup, une animation d'agrément ne se joue pas. LA question à
/// poser, ici ou par `App::reduce_motion` de GPUI : les deux disent la même chose (`motion::setting::settle`).
pub fn reduced_motion() -> bool {
    let asked = REDUCED_MOTION.load(Ordering::Relaxed) || POWER_SAVING.load(Ordering::Relaxed);
    setting::choice().calms(asked)
}

/// La coquille seule l'appelle (le réglage du système, suivi en direct), puis `motion::setting::settle`.
pub fn set_reduced_motion(reduced: bool) {
    REDUCED_MOTION.store(reduced, Ordering::Relaxed);
}

/// Le mode d'ÉCONOMIE D'ÉNERGIE du système (M-8, vague 4M) : macOS « Mode Économie d'énergie » ; Linux le profil
/// `power-saver`, Windows l'« Économiseur d'énergie », SUR BATTERIE seulement (`tentacle-gpui-shell/src/calm/` : un PC
/// fixe n'a rien à ménager). Il fait taire les animations (`reduced_motion`), la rotation et le travelling de la
/// bannière, les aperçus des bandes-annonces au survol ; GPUI y bride la cadence à 30 images par seconde.
pub fn power_saving() -> bool {
    setting::choice().saves(POWER_SAVING.load(Ordering::Relaxed))
}

/// La coquille seule l'appelle (le mode du système, suivi en direct), puis `motion::setting::settle`.
pub fn set_power_saving(saving: bool) {
    POWER_SAVING.store(saving, Ordering::Relaxed);
}

/// L'espace LIBRE du disque des médias gardés hors ligne (octets) — la sonde est posée par le
/// pilote du hors ligne (le binaire la branche), lue par toute zone (Octave : « refusé faute de
/// place », « X libres »). `None` : pas de pilote, ou disque illisible.
static FREE_SPACE: std::sync::OnceLock<fn() -> Option<i64>> = std::sync::OnceLock::new();

pub fn set_free_space(probe: fn() -> Option<i64>) {
    let _ = FREE_SPACE.set(probe);
}

pub fn free_space() -> Option<i64> {
    FREE_SPACE.get().and_then(|probe| probe())
}

#[cfg(test)]
mod tests {
    #[test]
    fn le_decalage_horaire_est_celui_d_un_vrai_fuseau() {
        let minutes = super::tz_offset_minutes();
        assert!((-720..=840).contains(&minutes), "{minutes}");
        assert_eq!(minutes % 15, 0, "{minutes}");
    }

    /// Sous Windows, le décalage est celui du système (`TimeZoneInfo.Local` de .NET, lu par PowerShell).
    #[cfg(windows)]
    #[test]
    fn sous_windows_le_decalage_est_celui_du_systeme() {
        let out = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "[System.TimeZoneInfo]::Local.GetUtcOffset([DateTime]::Now).TotalMinutes",
            ])
            .output()
            .expect("powershell");
        let expected: i32 = String::from_utf8_lossy(&out.stdout).trim().parse().expect("minutes");
        assert_eq!(super::tz_offset_minutes(), expected);
    }
}
