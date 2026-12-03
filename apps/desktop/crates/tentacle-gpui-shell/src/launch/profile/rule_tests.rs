//! La TABLE de la règle du profil : système × état des dossiers × variables × app installée ouverte.

use super::{Choice, DevProfile, Facts, Installed, Kind, Notice, Os, Refusal, choose};

const SYSTEMS: [Os; 3] = [Os::Mac, Os::Windows, Os::Linux];
const STATES: [Installed; 4] = [
    Installed::Absent,
    Installed::Present,
    Installed::TakenOver,
    Installed::Split,
];
const PROFILES: [DevProfile; 4] = [
    DevProfile::Unset,
    DevProfile::Trial,
    DevProfile::Shared,
    DevProfile::Unknown,
];

/// Le lancement de `pnpm dev:desktop` : un binaire de développement, la consigne `partage`.
fn dev(os: Os, installed: Installed) -> Facts {
    Facts {
        os,
        packaged: false,
        explicit: false,
        dev_profile: DevProfile::Shared,
        installed,
        installed_open: false,
        fresh: false,
    }
}

fn kind(facts: &Facts) -> Kind {
    choose(facts).expect("un profil").kind
}

/// Toutes les combinaisons (3 × 4 × 4 × 2 × 2 × 2 × 2 = 768).
fn every_case() -> Vec<Facts> {
    let mut cases = Vec::new();
    for os in SYSTEMS {
        for installed in STATES {
            for dev_profile in PROFILES {
                for bits in 0..16_u8 {
                    cases.push(Facts {
                        os,
                        installed,
                        dev_profile,
                        packaged: bits & 1 != 0,
                        explicit: bits & 2 != 0,
                        installed_open: bits & 4 != 0,
                        fresh: bits & 8 != 0,
                    });
                }
            }
        }
    }
    cases
}

#[test]
fn the_consign_reads_two_words_and_guesses_nothing() {
    assert_eq!(DevProfile::parse(None), DevProfile::Unset);
    assert_eq!(DevProfile::parse(Some("")), DevProfile::Unset);
    assert_eq!(DevProfile::parse(Some("essai")), DevProfile::Trial);
    assert_eq!(DevProfile::parse(Some(" partage ")), DevProfile::Shared);
    assert_eq!(DevProfile::parse(Some("prod")), DevProfile::Unknown);
}

#[test]
fn a_given_folder_always_wins_and_nothing_refuses_it() {
    for facts in every_case().into_iter().filter(|facts| facts.explicit) {
        assert_eq!(choose(&facts), Ok(Choice::of(Kind::Explicit)), "{facts:?}");
    }
}

#[test]
fn the_delivered_app_opens_its_own_folder_whatever_the_dev_consign() {
    for facts in every_case()
        .into_iter()
        .filter(|facts| facts.packaged && !facts.explicit)
    {
        assert_eq!(choose(&facts), Ok(Choice::of(Kind::Production)), "{facts:?}");
    }
}

#[test]
fn a_bare_dev_binary_never_reaches_the_installed_profile() {
    // Sans consigne (un banc qui lance le binaire nu) ou avec `essai` : le profil d'essai, que
    // l'app installée soit ouverte ou non, `--fresh` compris.
    for facts in every_case().into_iter().filter(|facts| {
        !facts.packaged && !facts.explicit && matches!(facts.dev_profile, DevProfile::Unset | DevProfile::Trial)
    }) {
        assert_eq!(choose(&facts), Ok(Choice::of(Kind::Trial)), "{facts:?}");
    }
}

#[test]
fn an_unknown_consign_is_refused_not_guessed() {
    for os in SYSTEMS {
        let facts = Facts {
            dev_profile: DevProfile::Unknown,
            ..dev(os, Installed::TakenOver)
        };
        assert_eq!(choose(&facts), Err(Refusal::UnknownDevProfile));
        assert_eq!(Refusal::UnknownDevProfile.exit_code(), 2);
    }
}

#[test]
fn the_dev_table_system_by_folder_state() {
    use Installed::{Absent, Present, Split, TakenOver};
    use Kind::{Shared, Trial};
    // (système, état du dossier) → (profil, Trousseau, avis)
    let table = [
        // macOS, au mot près celui de `run.sh` du 01/12 : partagé une fois repris par l'app livrée.
        (Os::Mac, Absent, Trial, false, None),
        (Os::Mac, Present, Trial, false, Some(Notice::NotTakenOver)),
        (Os::Mac, TakenOver, Shared, true, None),
        (Os::Mac, Split, Trial, false, Some(Notice::Split)),
        // Windows : la même porte (le paquet MSIX enferme son dossier), le coffre en fichier.
        (Os::Windows, Absent, Trial, false, None),
        (Os::Windows, Present, Trial, false, Some(Notice::NotTakenOver)),
        (Os::Windows, TakenOver, Shared, false, None),
        (Os::Windows, Split, Trial, false, Some(Notice::Split)),
        // Linux : toujours le dossier de l'app installée, même à créer.
        (Os::Linux, Absent, Shared, false, None),
        (Os::Linux, Present, Shared, false, None),
        (Os::Linux, TakenOver, Shared, false, None),
        (Os::Linux, Split, Shared, false, None),
    ];
    for (os, installed, kind, keychain, notice) in table {
        let choice = choose(&dev(os, installed)).expect("un profil");
        assert_eq!(choice, Choice { kind, keychain, notice }, "{os:?} × {installed:?}");
    }
}

#[test]
fn fresh_never_erases_the_installed_profile() {
    for facts in every_case().into_iter().filter(|facts| facts.fresh) {
        let shared_without_fresh = choose(&Facts { fresh: false, ..facts }).is_ok_and(|c| c.kind == Kind::Shared);
        let open_refused = choose(&Facts { fresh: false, ..facts }) == Err(Refusal::InstalledOpen);
        if shared_without_fresh || open_refused {
            assert_eq!(choose(&facts), Err(Refusal::FreshOnShared), "{facts:?}");
        } else {
            assert_ne!(choose(&facts), Err(Refusal::FreshOnShared), "{facts:?}");
        }
    }
    assert_eq!(Refusal::FreshOnShared.exit_code(), 2);
}

#[test]
fn two_apps_never_share_the_profile_at_the_same_time() {
    for os in SYSTEMS {
        for installed in STATES {
            let closed = dev(os, installed);
            let open = Facts {
                installed_open: true,
                ..closed
            };
            if kind(&closed) == Kind::Shared {
                assert_eq!(choose(&open), Err(Refusal::InstalledOpen), "{os:?} × {installed:?}");
            } else {
                // Le profil d'essai ne regarde pas l'app installée.
                assert_eq!(choose(&open), choose(&closed), "{os:?} × {installed:?}");
            }
        }
    }
    assert_eq!(Refusal::InstalledOpen.exit_code(), 5);
}

#[test]
fn no_case_is_left_without_an_answer_and_only_shared_takes_the_keychain() {
    for facts in every_case() {
        if let Ok(choice) = choose(&facts) {
            assert_eq!(
                choice.keychain,
                choice.kind == Kind::Shared && facts.os == Os::Mac,
                "{facts:?}"
            );
            assert!(choice.notice.is_none() || choice.kind == Kind::Trial, "{facts:?}");
        }
    }
}

#[test]
fn the_words_of_the_mac_launcher_are_kept() {
    assert_eq!(
        Refusal::FreshOnShared.message(),
        "--fresh refusé : le profil est celui de l'app installée (il effacerait ta vraie session). \
         TENTACLE_DEV_PROFILE=essai pour un profil d'essai à effacer."
    );
    assert_eq!(
        Refusal::InstalledOpen.message(),
        "L'app installée (Tentacle TV) est ouverte : ferme-la d'abord, les deux ne partagent pas le profil en \
         même temps."
    );
    assert_eq!(
        Notice::NotTakenOver.message(Os::Mac),
        "avis : le profil de l'app installée n'est pas encore repris par le bureau GPUI — ouvre une fois l'app \
         installée (TestFlight), puis relance : en attendant, le profil d'essai."
    );
    assert!(Notice::NotTakenOver.message(Os::Windows).contains("Microsoft Store"));
}
