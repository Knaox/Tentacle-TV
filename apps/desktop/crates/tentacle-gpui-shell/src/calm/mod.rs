//! QUAND l'app se calme : « Réduire les animations » et l'économie d'énergie du système, suivis EN DIRECT comme
//! `prefers-reduced-motion` dans une page web.
//!
//! L'économie d'énergie ne compte que si la machine est VRAIMENT sur batterie (`power_saves`). Un PC fixe peut vivre
//! dans ce mode, choisi une fois ou d'office (Linux : le profil `power-saver` ; Windows 11 : « Toujours utiliser
//! l'économiseur d'énergie ») : la 1.60.0 y perdait toutes ses animations, et GPUI la bridait à 30 images par
//! seconde. Sous macOS, le mode est un choix fait pour ce Mac, sur secteur compris : il vaut tel quel.
//!
//! Chaque système dit ses deux réponses dans son fichier (`linux.rs`, `macos.rs`, `windows.rs`) : `reduces()` et
//! `source()` (Linux : `energy()`, avec la charge, que lit aussi le mode performances). Le réglage « Animations » de
//! l'app passe après (`kit/motion/setting.rs`).
//!
//! Bancs : `TENTACLE_REDUCE_MOTION=1` (ou `0`) impose le mouvement réduit (ou les animations), quoi que dise le
//! système ; `TENTACLE_POWER_MODE=low` (ou `normal`), l'économie d'énergie sur batterie (ou son absence).
use std::time::Duration;

use gpui::{App, PowerMode};
use tentacle_gpui_kit::{device, motion::setting};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod linux_energy;
#[cfg(target_os = "linux")]
mod linux_supplies;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use self::linux as system;
#[cfg(target_os = "macos")]
use self::macos as system;
#[cfg(windows)]
use self::windows as system;

/// Le système se relit à ce rythme : quelques valeurs déjà en mémoire.
const EVERY: Duration = Duration::from_secs(2);

/// D'où vient le courant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub(crate) enum Source {
    Mains,
    Battery,
    /// Le système ne le dit pas : jamais pris pour une batterie.
    Unknown,
}

/// Ce que la machine a pour tourner.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Energy {
    pub source: Source,
    /// La batterie DE LA MACHINE, en pour cent ; `None` : aucune, ou elle ne le dit pas.
    pub charge: Option<u8>,
}

#[cfg(target_os = "linux")]
impl Energy {
    pub(crate) const UNKNOWN: Self = Self {
        source: Source::Unknown,
        charge: None,
    };
}

/// Une valeur déjà là, tenue par le fil du bus.
#[cfg(target_os = "linux")]
pub(crate) fn energy() -> Energy {
    linux_energy::get()
}

fn source() -> Source {
    #[cfg(target_os = "linux")]
    return energy().source;
    #[cfg(not(target_os = "linux"))]
    system::source()
}

/// PUR : le mode d'économie d'énergie (`low`) calme-t-il l'app ? `chosen_for_battery` : le système ne l'active que
/// pour ménager une machine portable, ou à la demande (macOS) ; ailleurs, seule la batterie le prouve.
fn power_saves(low: bool, source: Source, chosen_for_battery: bool) -> bool {
    low && (chosen_for_battery || source == Source::Battery)
}

/// Ce que le système demande à cet instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Calm {
    reduce: bool,
    saving: bool,
}

fn read(cx: &App) -> Calm {
    let bench = |name: &str| std::env::var(name).ok();
    let low = cx.system_power_mode() == PowerMode::LowPower;
    Calm {
        reduce: match bench("TENTACLE_REDUCE_MOTION").as_deref() {
            Some("1") => true,
            Some("0") => false,
            _ => system::reduces(),
        },
        saving: match bench("TENTACLE_POWER_MODE").as_deref() {
            Some("low") => true,
            Some("normal") => false,
            _ => low && power_saves(low, source(), cfg!(target_os = "macos")),
        },
    }
}

/// Au tout début du lancement : ce qui se lit sur un fil (Linux, par D-Bus) a sa réponse avant la fenêtre.
pub(crate) fn watch() {
    #[cfg(target_os = "linux")]
    linux::watch();
}

/// Applique ce que dit le système, puis le suit ; un changement redessine.
pub(crate) fn follow(cx: &mut App) {
    #[cfg(target_os = "linux")]
    linux::wait_for_first_answer();
    setting::install(cx);
    let mut last = read(cx);
    apply(last, cx);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(EVERY).await;
            #[cfg(target_os = "linux")]
            if linux_energy::is_kernel_only() {
                let read = async { linux_energy::read_the_kernel() };
                cx.background_executor().spawn(read).await;
            }
            cx.update(|cx| {
                let now = read(cx);
                if now != last {
                    last = now;
                    apply(now, cx);
                    cx.refresh_windows();
                }
                // Le câble, la charge, le mouvement réduit : le mode performances suit au même pas.
                #[cfg(target_os = "linux")]
                crate::power_hold::keep_up();
            });
        }
    })
    .detach();
}

fn apply(calm: Calm, cx: &mut App) {
    device::set_reduced_motion(calm.reduce);
    device::set_power_saving(calm.saving);
    setting::settle(cx);
    log::info!(
        "animations : {} (réglage : {}, système réduit : {}, économie d'énergie sur batterie : {})",
        if device::reduced_motion() {
            "réduites"
        } else {
            "jouées"
        },
        setting::choice().key(),
        calm.reduce,
        calm.saving,
    );
}

#[cfg(test)]
mod tests {
    use super::{Source, power_saves};

    #[test]
    fn a_desktop_in_power_saver_never_goes_quiet() {
        // Le PC de Damien : profil `power-saver`, secteur.
        assert!(!power_saves(true, Source::Mains, false));
        // Ni UPower, ni noyau : rien ne prouve une batterie.
        assert!(!power_saves(true, Source::Unknown, false));
    }

    #[test]
    fn a_laptop_on_battery_goes_quiet_only_in_the_saver_mode() {
        assert!(power_saves(true, Source::Battery, false));
        assert!(!power_saves(false, Source::Battery, false));
    }

    #[test]
    fn on_macos_the_mode_alone_decides_as_before() {
        for source in [Source::Mains, Source::Battery, Source::Unknown] {
            assert!(power_saves(true, source, true));
            assert!(!power_saves(false, source, true));
        }
    }
}
