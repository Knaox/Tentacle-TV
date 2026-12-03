//! CONTRÔLER une copie préparée avant de la poser — par l'app juste après l'extraction,
//! puis par l'ASSISTANT juste avant l'échange (elle a pu attendre des jours à côté de
//! l'app, dans un dossier qu'un autre processus de l'utilisateur pouvait toucher).
//!
//! - macOS : même identifiant de paquet, version attendue, macOS minimum, architecture
//!   de ce Mac, signature VALIDE — et, si l'app en cours est signée par une équipe, la
//!   MÊME équipe (comme Sparkle) ; une app ad hoc (banc) n'exige que la validité ;
//! - Linux : le fichier a l'empreinte SIGNÉE par le manifeste, et c'est un ELF ;
//! - Windows : l'exécutable et l'assistant sont là, et — si l'app en cours est signée —
//!   tous deux portent une signature Authenticode VALIDE du MÊME éditeur (`authenticode`).

use std::path::Path;

use crate::layout::Install;

/// Ce que la copie préparée doit être.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expected {
    /// Le nom de la sortie : la version, suivie de « +build » sur le canal `dev`.
    pub version: String,
    /// macOS : l'identifiant du paquet en cours ; vide ailleurs.
    pub bundle_id: String,
    /// Linux : l'empreinte signée de l'AppImage ; vide ailleurs.
    pub sha256: String,
    /// Qui signe l'app en cours : l'équipe (macOS), l'éditeur Authenticode (Windows) ;
    /// vide : ad hoc ou non signée (macOS : validité seule ; Windows : rien d'exigé).
    pub team: String,
}

/// Vide : la copie convient. Sinon un code court (journal, essais).
pub fn verify_staged(install: &Install, staged: &Path, expected: &Expected) -> Result<(), String> {
    if !install.executable_in(staged).is_file() {
        return Err("no-executable".to_owned());
    }
    platform::verify(install, staged, expected)
}

#[cfg(target_os = "macos")]
pub use platform::{bundle_identifier, bundle_version, signing_team};

/// Windows : l'éditeur qui signe `exe` (Authenticode) ; vide : non signé.
#[cfg(windows)]
pub fn signing_publisher(exe: &Path) -> String {
    crate::authenticode::publisher(exe).unwrap_or_default()
}

#[cfg(target_os = "macos")]
mod platform {
    use std::io::Read;
    use std::path::Path;
    use std::process::{Command, Stdio};

    use super::Expected;
    use crate::layout::Install;

    /// Une clé de l'Info.plist, lue À CHAQUE FOIS (jamais un cache : deux copies se
    /// succèdent au même endroit).
    fn plist(app: &Path, key: &str) -> Option<String> {
        let info = app.join("Contents/Info.plist");
        let out = Command::new("/usr/bin/plutil")
            .args(["-extract", key, "raw", "-o", "-"])
            .arg(info)
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }

    pub fn bundle_identifier(app: &Path) -> Option<String> {
        plist(app, "CFBundleIdentifier")
    }

    pub fn bundle_version(app: &Path) -> Option<String> {
        plist(app, "CFBundleShortVersionString")
    }

    /// L'équipe (Team ID) qui signe `app` ; vide pour une signature ad hoc.
    pub fn signing_team(app: &Path) -> String {
        let out = Command::new("/usr/bin/codesign")
            .args(["-dv", "--verbose=2"])
            .arg(app)
            .output();
        let text = out
            .map(|out| String::from_utf8_lossy(&out.stderr).into_owned())
            .unwrap_or_default();
        let team = text.lines().find_map(|line| line.strip_prefix("TeamIdentifier="));
        team.filter(|team| *team != "not set")
            .unwrap_or_default()
            .trim()
            .to_owned()
    }

    fn numbers(version: &str) -> Vec<u32> {
        version
            .trim()
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    }

    fn system_at_least(minimum: &str) -> bool {
        let out = Command::new("/usr/bin/sw_vers").arg("-productVersion").output();
        let Ok(out) = out else { return true };
        let (mut have, mut need) = (numbers(&String::from_utf8_lossy(&out.stdout)), numbers(minimum));
        let width = have.len().max(need.len());
        have.resize(width, 0);
        need.resize(width, 0);
        have >= need
    }

    /// L'exécutable contient-il l'architecture de ce Mac (Mach-O simple ou universel) ? Celle de
    /// la MACHINE : un paquet Intel traduit par Rosetta accepte la copie arm64 (`machine_arch`).
    fn has_own_architecture(exe: &Path) -> bool {
        let want: u32 = if crate::layout::machine_arch() == "aarch64" {
            0x0100_000c
        } else {
            0x0100_0007
        };
        let mut head = [0_u8; 8 + 16 * 20];
        let Ok(read) = std::fs::File::open(exe).and_then(|mut file| file.read(&mut head)) else {
            return false;
        };
        let word = |at: usize, big: bool| {
            let bytes: [u8; 4] = head[at..at + 4].try_into().unwrap_or_default();
            if big {
                u32::from_be_bytes(bytes)
            } else {
                u32::from_le_bytes(bytes)
            }
        };
        match word(0, false) {
            0xfeed_facf => word(4, false) == want,
            // Universel : l'en-tête et ses entrées sont en gros-boutiste.
            0xbeba_feca => {
                let count = word(4, true).min(16) as usize;
                (0..count).any(|i| 8 + i * 20 + 4 <= read && word(8 + i * 20, true) == want)
            }
            _ => false,
        }
    }

    pub fn verify(install: &Install, staged: &Path, expected: &Expected) -> Result<(), String> {
        if bundle_identifier(staged).as_deref() != Some(expected.bundle_id.as_str()) {
            return Err("bundle-id".to_owned());
        }
        // Le paquet porte la VERSION ; le « +build » du canal `dev` n'en fait pas partie.
        let version = expected.version.split('+').next().unwrap_or_default();
        if bundle_version(staged).as_deref() != Some(version) {
            return Err("version".to_owned());
        }
        // Une version qui ne s'ouvrirait pas sur CE Mac ne se pose pas (à la fermeture,
        // personne ne la surveille : elle échouerait avant tout code de l'app).
        if plist(staged, "LSMinimumSystemVersion").is_some_and(|minimum| !system_at_least(&minimum)) {
            return Err("macos-too-old".to_owned());
        }
        if !has_own_architecture(&install.executable_in(staged)) {
            return Err("architecture".to_owned());
        }
        let mut codesign = Command::new("/usr/bin/codesign");
        codesign.args(["--verify", "--deep", "--strict"]);
        if !expected.team.is_empty() {
            let team = &expected.team;
            codesign.arg(format!(
                "-R=anchor apple generic and certificate leaf[subject.OU] = \"{team}\""
            ));
        }
        let status = codesign
            .arg(staged)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        match status {
            Ok(status) if status.success() => Ok(()),
            _ if expected.team.is_empty() => Err("signature".to_owned()),
            _ => Err("signature-team".to_owned()),
        }
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod platform {
    use std::io::Read;
    use std::path::Path;

    use super::Expected;
    use crate::crypto::{Sha256, same_digest};
    use crate::layout::Install;

    pub fn verify(_: &Install, staged: &Path, expected: &Expected) -> Result<(), String> {
        let mut file = std::fs::File::open(staged).map_err(|_| "unreadable".to_owned())?;
        let (mut hash, mut buffer, mut head) = (Sha256::default(), vec![0_u8; 1 << 16], Vec::new());
        loop {
            let read = file.read(&mut buffer).map_err(|_| "unreadable".to_owned())?;
            if read == 0 {
                break;
            }
            if head.len() < 4 {
                head.extend_from_slice(&buffer[..read.min(4)]);
            }
            hash.update(&buffer[..read]);
        }
        if !head.starts_with(b"\x7fELF") && !head.starts_with(b"#!") {
            return Err("not-executable".to_owned());
        }
        if !same_digest(&hash.hex(), &expected.sha256) {
            return Err("checksum".to_owned());
        }
        Ok(())
    }
}

#[cfg(not(unix))]
mod platform {
    use std::path::Path;

    use super::Expected;
    use crate::authenticode::{publisher, publisher_verdict};
    use crate::layout::{HELPER_NAME, Install};

    pub fn verify(install: &Install, staged: &Path, expected: &Expected) -> Result<(), String> {
        // L'assistant de la NOUVELLE version doit y être aussi (il servira la mise à jour suivante).
        let helper = staged.join(HELPER_NAME);
        if !helper.is_file() {
            return Err("no-helper".to_owned());
        }
        // L'app en cours non signée (développement, banc) : rien à comparer, aucune lecture.
        if expected.team.is_empty() {
            return Ok(());
        }
        // Les deux exécutables que la mise à jour LANCERA : l'app, et l'assistant suivant.
        for file in [install.executable_in(staged), helper] {
            publisher_verdict(publisher(&file).as_deref(), &expected.team).map_err(str::to_owned)?;
        }
        Ok(())
    }
}
