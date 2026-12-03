//! QUEL PROFIL ouvre ce lancement — LA règle, pure et testée (`rule_tests.rs` : système × état des
//! dossiers × variables × app installée ouverte ou non). Elle ne lit ni disque ni environnement :
//! `probe.rs` lui donne les faits, `mod.rs` applique ce qu'elle rend.
//!
//! - un dossier DONNÉ (`--user-data=`, `TENTACLE_DATA_DIR`) l'emporte toujours (les bancs) ;
//! - l'app LIVRÉE (un `build-info.json`) : son dossier, `com.tentacle.media` ;
//! - un binaire de développement SANS consigne : le profil d'essai (un banc qui oublie son dossier
//!   ne touche jamais le vrai profil) ;
//! - `TENTACLE_DEV_PROFILE=partage` (ce que pose `apps/desktop/run.sh`, donc `pnpm dev:desktop`) :
//!   le profil de l'APP INSTALLÉE — décision de Damien (01/12 pour macOS, 03/12 pour les trois) ;
//!   `TENTACLE_DEV_PROFILE=essai` : le profil d'essai.
//!
//! Le profil de l'app installée, par système :
//! - macOS et Windows : l'app installée est ENFERMÉE (conteneur du Mac App Store, dossier privé du
//!   paquet MSIX). Le dev ne prend son dossier qu'une fois REPRIS par le bureau GPUI livré (son
//!   `tentacle-store.json` existe) ; avant : le profil d'essai, et un avis ;
//! - Linux : pas d'enfermement, le dossier de l'app installée EST `~/.local/share/com.tentacle.media`
//!   (l'AppImage d'Electron hier, le paquet GPUI demain). Le dev le prend toujours, et fait
//!   lui-même la reprise unique (`profile_import`), derrière une sauvegarde (`backup.rs`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Mac,
    Windows,
    Linux,
}

impl Os {
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// `TENTACLE_DEV_PROFILE`, la consigne du lanceur de développement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevProfile {
    /// Aucune consigne : un binaire lancé nu.
    Unset,
    /// `essai`.
    Trial,
    /// `partage`.
    Shared,
    /// Une autre valeur : refusée, jamais devinée.
    Unknown,
}

impl DevProfile {
    pub fn parse(raw: Option<&str>) -> Self {
        match raw.map(str::trim) {
            None | Some("") => Self::Unset,
            Some("essai") => Self::Trial,
            Some("partage") => Self::Shared,
            Some(_) => Self::Unknown,
        }
    }
}

/// L'état du dossier de l'app installée, vu d'un binaire de développement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installed {
    /// Pas de dossier.
    Absent,
    /// Le dossier d'une app d'avant (Electron), que le bureau GPUI n'a pas encore repris.
    Present,
    /// Repris par le bureau GPUI : son `tentacle-store.json` y est.
    TakenOver,
    /// Windows : le profil est RÉPARTI entre le dossier privé du paquet et le vrai `%APPDATA%`
    /// (la virtualisation MSIX fusionne les deux pour l'app installée, pas pour le dev).
    Split,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub os: Os,
    /// Le binaire est celui d'un paquet livré.
    pub packaged: bool,
    /// Un dossier est donné (`--user-data=`, `TENTACLE_DATA_DIR`).
    pub explicit: bool,
    pub dev_profile: DevProfile,
    pub installed: Installed,
    /// L'app installée tourne (processus, verrou d'instance de Chromium).
    pub installed_open: bool,
    /// `--fresh`.
    pub fresh: bool,
}

/// Le dossier que ce lancement ouvre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Celui qu'on lui a donné.
    Explicit,
    /// Celui de l'app livrée, ouvert par l'app livrée.
    Production,
    /// Celui de l'app installée, ouvert par un binaire de développement.
    Shared,
    /// Le profil d'essai.
    Trial,
}

/// Ce que le lancement dit sans s'arrêter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    NotTakenOver,
    Split,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub kind: Kind,
    /// Le coffre est le Trousseau de l'app installée (macOS, profil partagé), quoi que dise
    /// `TENTACLE_VAULT`.
    pub keychain: bool,
    pub notice: Option<Notice>,
}

impl Choice {
    fn of(kind: Kind) -> Self {
        Self {
            kind,
            keychain: false,
            notice: None,
        }
    }
}

/// Ce qui arrête le lancement, avec son code de sortie (ceux de `run.sh` d'avant).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `--fresh` effacerait la vraie session.
    FreshOnShared,
    /// Deux apps sur un profil.
    InstalledOpen,
    UnknownDevProfile,
}

impl Refusal {
    pub fn exit_code(self) -> i32 {
        match self {
            Self::FreshOnShared | Self::UnknownDevProfile => 2,
            Self::InstalledOpen => 5,
        }
    }

    /// Les mots de `run.sh` d'avant, au mot près.
    pub fn message(self) -> &'static str {
        match self {
            Self::FreshOnShared => {
                "--fresh refusé : le profil est celui de l'app installée (il effacerait ta vraie session). \
                 TENTACLE_DEV_PROFILE=essai pour un profil d'essai à effacer."
            }
            Self::InstalledOpen => {
                "L'app installée (Tentacle TV) est ouverte : ferme-la d'abord, les deux ne partagent pas le \
                 profil en même temps."
            }
            Self::UnknownDevProfile => {
                "TENTACLE_DEV_PROFILE : « partage » (le profil de l'app installée) ou « essai » (le profil \
                 d'essai), rien d'autre."
            }
        }
    }
}

impl Notice {
    pub fn message(self, os: Os) -> String {
        match self {
            Self::NotTakenOver => {
                let store = if os == Os::Windows {
                    "Microsoft Store"
                } else {
                    "TestFlight"
                };
                format!(
                    "avis : le profil de l'app installée n'est pas encore repris par le bureau GPUI — ouvre une \
                     fois l'app installée ({store}), puis relance : en attendant, le profil d'essai."
                )
            }
            Self::Split => "avis : le profil de l'app installée est réparti entre le dossier du paquet et \
                            %APPDATA% (virtualisation MSIX) — il ne se partage pas : le profil d'essai."
                .to_owned(),
        }
    }
}

/// LA règle.
pub fn choose(facts: &Facts) -> Result<Choice, Refusal> {
    if facts.explicit {
        return Ok(Choice::of(Kind::Explicit));
    }
    if facts.packaged {
        return Ok(Choice::of(Kind::Production));
    }
    match facts.dev_profile {
        DevProfile::Unset | DevProfile::Trial => return Ok(Choice::of(Kind::Trial)),
        DevProfile::Unknown => return Err(Refusal::UnknownDevProfile),
        DevProfile::Shared => {}
    }
    let shared = match (facts.os, facts.installed) {
        (Os::Linux, _) | (_, Installed::TakenOver) => true,
        (_, Installed::Present) => {
            return Ok(Choice {
                notice: Some(Notice::NotTakenOver),
                ..Choice::of(Kind::Trial)
            });
        }
        (_, Installed::Split) => {
            return Ok(Choice {
                notice: Some(Notice::Split),
                ..Choice::of(Kind::Trial)
            });
        }
        (_, Installed::Absent) => false,
    };
    if !shared {
        return Ok(Choice::of(Kind::Trial));
    }
    if facts.fresh {
        return Err(Refusal::FreshOnShared);
    }
    if facts.installed_open {
        return Err(Refusal::InstalledOpen);
    }
    Ok(Choice {
        keychain: facts.os == Os::Mac,
        ..Choice::of(Kind::Shared)
    })
}

#[cfg(test)]
#[path = "rule_tests.rs"]
mod tests;
