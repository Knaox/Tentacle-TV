//! La source du courant lue au NOYAU (`/sys/class/power_supply`), quand UPower ne répond pas.
//!
//! Le noyau y range aussi la pile d'une souris ou d'un casque sans fil (`scope` : `Device`), toujours « en
//! décharge » : elle ne fait pas d'un PC fixe un portable.
use std::path::Path;

use super::Source;

const SUPPLIES: &str = "/sys/class/power_supply";

/// Une alimentation, telle que le noyau l'écrit ; un fichier absent est une ligne vide.
#[derive(Default)]
struct Supply {
    kind: String,
    scope: String,
    online: String,
    status: String,
    present: String,
}

pub(super) fn source() -> Source {
    std::fs::read_dir(SUPPLIES).map_or(Source::Unknown, |supplies| {
        let read: Vec<Supply> = supplies.flatten().map(|supply| Supply::read(&supply.path())).collect();
        source_of(&read)
    })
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
        }
    }

    fn feeds_the_machine(&self) -> bool {
        self.scope != "Device"
    }

    /// Une batterie ou un onduleur qui se vide.
    fn drains(&self) -> bool {
        matches!(self.kind.as_str(), "Battery" | "UPS") && self.present != "0" && self.status == "Discharging"
    }

    fn is_plugged(&self) -> bool {
        !matches!(self.kind.as_str(), "Battery" | "UPS") && self.online == "1"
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
}
