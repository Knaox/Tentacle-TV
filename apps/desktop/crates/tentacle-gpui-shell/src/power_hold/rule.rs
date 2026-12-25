//! QUAND demander le profil « performance » : la règle, sans fenêtre ni bus.
use crate::calm::{Energy, Source};

/// Sur batterie, l'app le demande à partir de cette charge…
const ENOUGH: u8 = 40;
/// … et le garde jusqu'à celle-ci : une charge qui hésite autour d'un seuil unique le ferait battre.
const TOO_LOW: u8 = 35;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum HoldChoice {
    #[default]
    Auto,
    Always,
    Never,
}

impl HoldChoice {
    pub(super) const ALL: [Self; 3] = [Self::Auto, Self::Always, Self::Never];

    /// Ce que garde l'appareil. `true` et `false` : l'interrupteur que ce réglage a d'abord été.
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Always => "true",
            Self::Never => "false",
        }
    }

    /// Absente ou illisible : automatique.
    pub(super) fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|choice| choice.key() == key)
            .unwrap_or_default()
    }
}

/// Ce que l'app demande au service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ask {
    /// Rien, ou plus rien.
    Rest,
    /// Automatique : le fil a encore son mot à dire (`ledger.rs`) — l'économie d'énergie, un choix fait à la main.
    Auto { on_battery: bool },
    /// « Toujours » : sans condition.
    Always,
}

/// PUR : l'énergie suffit-elle ? `fed` : la réponse d'avant. Le secteur, un PC fixe, une source que rien ne dit : oui.
/// Sur batterie, une charge inconnue : non.
pub(super) fn feeds(energy: Energy, fed: bool) -> bool {
    let floor = if fed { TOO_LOW } else { ENOUGH };
    energy.source != Source::Battery || energy.charge.is_some_and(|charge| charge >= floor)
}

/// PUR : ce que l'app demande. `in_front` : sa fenêtre a la main ; `reduced` : ses animations se taisent.
pub(super) fn ask(choice: HoldChoice, in_front: bool, reduced: bool, source: Source, fed: bool) -> Ask {
    match choice {
        _ if !in_front => Ask::Rest,
        HoldChoice::Never => Ask::Rest,
        HoldChoice::Always => Ask::Always,
        HoldChoice::Auto if reduced || !fed => Ask::Rest,
        HoldChoice::Auto => Ask::Auto {
            on_battery: source == Source::Battery,
        },
    }
}

/// PUR : ce lancement a-t-il le droit de tenir un profil ? Un banc ne touche jamais à celui de la machine : il lui faut
/// un bus à lui.
pub(super) fn may_hold(on_a_bench: bool, private_bus: bool) -> bool {
    !on_a_bench || private_bus
}

#[cfg(test)]
mod tests {
    use super::HoldChoice::{Always, Auto, Never};
    use super::*;

    const MAINS: Energy = Energy {
        source: Source::Mains,
        charge: None,
    };

    fn battery(charge: u8) -> Energy {
        Energy {
            source: Source::Battery,
            charge: Some(charge),
        }
    }

    #[test]
    fn a_choice_kept_by_the_first_version_keeps_its_meaning() {
        assert_eq!(HoldChoice::from_key("true"), Always);
        assert_eq!(HoldChoice::from_key("false"), Never);
        // Absente (`unwrap_or_default` de l'appelant), abîmée, ou écrite par ce réglage.
        assert_eq!(["", "oui", "auto"].map(HoldChoice::from_key), [Auto; 3]);
        assert_eq!(
            HoldChoice::ALL.map(|choice| HoldChoice::from_key(choice.key())),
            HoldChoice::ALL
        );
    }

    #[test]
    fn a_plugged_machine_and_an_unknown_source_have_enough() {
        for fed in [false, true] {
            assert!(feeds(MAINS, fed));
            assert!(feeds(Energy::UNKNOWN, fed));
            // Branché, la charge ne compte pas.
            let charging = Energy {
                charge: Some(3),
                ..MAINS
            };
            assert!(feeds(charging, fed));
        }
    }

    #[test]
    fn a_battery_has_enough_from_40_and_until_35() {
        assert!(feeds(battery(80), false) && feeds(battery(80), true));
        assert!(!feeds(battery(38), false), "en montant, pas encore");
        assert!(feeds(battery(38), true), "en descendant, encore");
        assert!(!feeds(battery(20), false) && !feeds(battery(20), true));
        assert_eq!([39, 40].map(|charge| feeds(battery(charge), false)), [false, true]);
        assert_eq!([34, 35].map(|charge| feeds(battery(charge), true)), [false, true]);
        let unsaid = Energy {
            charge: None,
            ..battery(0)
        };
        assert!(!feeds(unsaid, true));
    }

    #[test]
    fn a_battery_that_drains_then_fills_never_flutters() {
        let mut fed = true;
        let mut turns = 0;
        // 42 → 33, hésitante, puis 33 → 42.
        for charge in [
            42, 40, 39, 40, 38, 36, 37, 35, 36, 34, 35, 34, 33, 35, 37, 39, 38, 39, 40, 39, 41, 42,
        ] {
            let now = feeds(battery(charge), fed);
            turns += u8::from(now != fed);
            fed = now;
        }
        assert_eq!(turns, 2, "rendu une fois, repris une fois");
    }

    #[test]
    fn automatic_asks_in_front_with_animations_and_enough_power() {
        let auto = |in_front, reduced, fed| ask(Auto, in_front, reduced, Source::Mains, fed);
        assert_eq!(auto(true, false, true), Ask::Auto { on_battery: false });
        assert_eq!(auto(false, false, true), Ask::Rest, "passé à autre chose");
        assert_eq!(auto(true, true, true), Ask::Rest, "rien à accélérer");
        assert_eq!(auto(true, false, false), Ask::Rest, "batterie basse");
        let away = ask(Auto, true, false, Source::Battery, true);
        assert_eq!(away, Ask::Auto { on_battery: true });
        assert_eq!(
            ask(Auto, true, false, Source::Unknown, true),
            Ask::Auto { on_battery: false }
        );
    }

    #[test]
    fn always_asks_whatever_the_power_and_never_never_does() {
        for (reduced, fed) in [(false, false), (true, false), (false, true), (true, true)] {
            for source in [Source::Mains, Source::Battery, Source::Unknown] {
                assert_eq!(ask(Always, true, reduced, source, fed), Ask::Always);
                assert_eq!(ask(Always, false, reduced, source, fed), Ask::Rest);
                assert_eq!(ask(Never, true, reduced, source, fed), Ask::Rest);
            }
        }
    }

    #[test]
    fn a_bench_never_holds_the_profile_of_the_machine() {
        assert!(!may_hold(true, false));
        assert!(may_hold(true, true));
        assert!(may_hold(false, false) && may_hold(false, true));
    }
}
