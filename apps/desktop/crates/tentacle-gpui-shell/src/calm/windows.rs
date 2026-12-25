//! Windows : « Effets d'animation » (Accessibilité › Effets visuels) et la source du courant.
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

use super::Source;

/// `SYSTEM_POWER_STATUS::ACLineStatus` : sur batterie.
const OFFLINE: u8 = 0;
/// `SYSTEM_POWER_STATUS::ACLineStatus` : sur secteur.
const ONLINE: u8 = 1;
/// `SYSTEM_POWER_STATUS::BatteryFlag` : cette machine n'a pas de batterie.
const NO_BATTERY: u8 = 128;

/// Les effets d'animation coupés dans les réglages de Windows. Illisible : ils se jouent.
pub(super) fn reduces() -> bool {
    // Un `BOOL` de Win32 : quatre octets, zéro pour faux.
    let mut animates: i32 = 1;
    // SÛRETÉ : n'écrit que dans l'entier prêté, vivant le temps de l'appel.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut animates).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    read.is_ok() && animates == 0
}

pub(super) fn source() -> Source {
    let mut status = SYSTEM_POWER_STATUS::default();
    // SÛRETÉ : n'écrit que dans la structure prêtée.
    match unsafe { GetSystemPowerStatus(&mut status) } {
        Ok(()) => source_of(status.ACLineStatus, status.BatteryFlag),
        Err(_) => Source::Unknown,
    }
}

/// PUR : ce que disent les deux octets de Windows (255 : inconnu).
fn source_of(line: u8, battery: u8) -> Source {
    match (line, battery) {
        (_, NO_BATTERY) | (ONLINE, _) => Source::Mains,
        (OFFLINE, _) => Source::Battery,
        _ => Source::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_desktop_is_never_on_battery() {
        assert_eq!(source_of(ONLINE, NO_BATTERY), Source::Mains);
        // Un PC fixe dont Windows ne sait rien dire du secteur.
        assert_eq!(source_of(255, NO_BATTERY), Source::Mains);
    }

    #[test]
    fn a_laptop_follows_its_cable() {
        // 1 : charge haute ; 8 : en charge.
        assert_eq!(source_of(OFFLINE, 1), Source::Battery);
        assert_eq!(source_of(ONLINE, 8), Source::Mains);
        assert_eq!(source_of(255, 255), Source::Unknown);
    }
}
