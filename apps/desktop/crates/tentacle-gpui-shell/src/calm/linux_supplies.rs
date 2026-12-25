//! La source du courant et la charge lues au NOYAU (`/sys/class/power_supply`), quand UPower ne répond pas.
//!
//! Le noyau y range aussi la pile d'une souris ou d'un casque sans fil (`scope` : `Device`), toujours « en
//! décharge » : elle ne fait pas d'un PC fixe un portable.
use std::path::Path;

use super::{Energy, Source};

const SUPPLIES: &str = "/sys/class/power_supply";

/// Une alimentation, telle que le noyau l'écrit ; un fichier absent est une ligne vide.
#[derive(Default)]
struct Supply {
    kind: String,
    scope: String,
    online: String,
    status: String,
    present: String,
    capacity: String,
}

/// Quelques petits fichiers, que le contrôleur d'un portable peut mettre des millisecondes à rendre : jamais sur le fil
/// de l'interface.
pub(super) fn read() -> Energy {
    let Ok(supplies) = std::fs::read_dir(SUPPLIES) else {
        return Energy::UNKNOWN;
    };
    let read: Vec<Supply> = supplies.flatten().map(|supply| Supply::read(&supply.path())).collect();
    Energy {
        source: source_of(&read),
        charge: charge_of(&read),
    }
}

impl Supply {
    fn read(dir: &Path) -> Self {
        let line = |name: &str| {
            std::fs::read_to_string(dir.join(name))
                .map(|text| text.trim().to_owned())
                .unwrap_or_default()
        };
        Self {
            kind: line("type"),
            scope: line("scope"),
            online: line("online"),
            status: line("status"),
            present: line("present"),
            capacity: line("capacity"),
        }
    }

    fn feeds_the_machine(&self) -> bool {
        self.scope != "Device"
    }

    fn stores(&self) -> bool {
        matches!(self.kind.as_str(), "Battery" | "UPS")
    }

    /// Une batterie ou un onduleur qui se vide.
    fn drains(&self) -> bool {
        self.stores() && self.present != "0" && self.status == "Discharging"
    }

    fn is_plugged(&self) -> bool {
        !self.stores() && self.online == "1"
    }
}

/// PUR : sur batterie seulement si rien n'est branché et qu'une batterie DE LA MACHINE se vide.
fn source_of(supplies: &[Supply]) -> Source {
    let mut own = supplies.iter().filter(|supply| supply.feeds_the_machine());
    if own.clone().any(Supply::is_plugged) || !own.any(Supply::drains) {
        Source::Mains
    } else {
        Source::Battery
    }
}

/// PUR : la charge DE LA MACHINE, en pour cent ; un portable à deux batteries rend leur moyenne.
fn charge_of(supplies: &[Supply]) -> Option<u8> {
    let own: Vec<u32> = supplies
        .iter()
        .filter(|supply| supply.feeds_the_machine() && supply.stores() && supply.present != "0")
        .filter_map(|supply| supply.capacity.parse::<u32>().ok())
        .collect();
    let mean = own.iter().sum::<u32>().checked_div(u32::try_from(own.len()).ok()?)?;
    u8::try_from(mean.min(100)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn battery(scope: &str, status: &str) -> Supply {
        Supply {
            kind: "Battery".into(),
            scope: scope.into(),
            status: status.into(),
            ..Supply::default()
        }
    }

    fn mains(online: &str) -> Supply {
        Supply {
            kind: "Mains".into(),
            online: online.into(),
            ..Supply::default()
        }
    }

    #[test]
    fn a_wireless_mouse_does_not_make_a_laptop() {
        // Relevé sur le PC de Damien (`hidpp_battery_0`).
        assert_eq!(source_of(&[battery("Device", "Discharging")]), Source::Mains);
        assert_eq!(source_of(&[]), Source::Mains);
    }

    #[test]
    fn a_laptop_follows_its_cable() {
        let laptop = |cable, status| source_of(&[mains(cable), battery("System", status)]);
        assert_eq!(laptop("0", "Discharging"), Source::Battery);
        assert_eq!(laptop("1", "Charging"), Source::Mains);
        // Branché à un chargeur trop faible : la batterie se vide, le câble est là.
        assert_eq!(laptop("1", "Discharging"), Source::Mains);
        assert_eq!(source_of(&[battery("", "Discharging")]), Source::Battery);
    }

    #[test]
    fn an_empty_bay_does_not_count() {
        let bay = Supply {
            present: "0".into(),
            ..battery("System", "Discharging")
        };
        assert_eq!(source_of(&[bay]), Source::Mains);
    }
    #[test]
    fn the_charge_is_the_machine_s_own() {
        let charged = |scope: &str, capacity: &str| Supply {
            capacity: capacity.into(),
            ..battery(scope, "Discharging")
        };
        // La souris sans fil de Damien, à 90 % : son PC n'a pas de charge.
        assert_eq!(charge_of(&[charged("Device", "90")]), None);
        assert_eq!(charge_of(&[charged("Device", "5"), charged("System", "80")]), Some(80));
        assert_eq!(charge_of(&[charged("", "20"), charged("System", "61")]), Some(40));
        assert_eq!(charge_of(&[charged("", "")]), None);
        assert_eq!(charge_of(&[]), None);
    }
}
