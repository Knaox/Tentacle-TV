//! Une SORTIE du bureau : sa version et, sur le canal de DÉVELOPPEMENT seulement, son numéro
//! de build.
//!
//! Sur `stable` et `beta`, une sortie EST sa version : le build n'y est jamais lu, et tout
//! ce que l'appareil retient garde la forme d'avant (« 1.51.0 »). Sur `dev`, un paquet de
//! développement ne change pas de version — seul son build monte (minutes depuis le
//! 2024-01-01, posé par la CI) : à version égale, un build supérieur est une mise à jour
//! normale, et la sortie se nomme « 1.50.0+1538123 » partout où l'appareil la retient
//! (avis déjà vu, version revenue en arrière, période d'essai).

use super::version::Version;

/// Le canal de développement : le seul où le numéro de build compte.
pub const DEV_CHANNEL: &str = "dev";

/// Le numéro de build compte-t-il sur ce canal ?
pub fn builds_count(channel: &str) -> bool {
    channel == DEV_CHANNEL
}

/// Le NOM d'une sortie, tel que l'appareil le retient et que le pilote l'emploie (copie
/// préparée, période d'essai). `build` à 0 : inconnu, ou canal sans build — la version seule.
///
/// La partie « +build » est une métadonnée SemVer : `Version::parse` la laisse de côté, ce
/// qui garde le nom lisible partout où une version l'était.
pub fn release_label(version: &Version, build: u64) -> String {
    if build == 0 {
        version.to_string()
    } else {
        format!("{version}+{build}")
    }
}

/// Combien de secondes entre deux contrôles du flux : six heures ; une demi-heure sur le canal `dev`,
/// où un paquet se teste le matin même (un build TestFlight paru à 8 h s'annonce avant 8 h 30, sans
/// relancer l'app).
pub fn check_every_secs(channel: &str) -> u64 {
    if builds_count(channel) { 30 * 60 } else { 6 * 60 * 60 }
}

/// Le nom de la sortie EN SERVICE sur ce canal (le build compilé n'entre au nom que sur `dev`).
pub fn current_label(version: &Version, build: u64, channel: &str) -> String {
    release_label(version, if builds_count(channel) { build } else { 0 })
}
