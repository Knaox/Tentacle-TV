//! Une SORTIE du bureau : sa version et, sur les canaux `dev` et `beta`, son numéro de build.
//!
//! Sur `stable`, une sortie EST sa version : le build n'y est jamais lu, et tout ce que
//! l'appareil retient garde la forme d'avant (« 1.51.0 »). Sur `dev`, un paquet de
//! développement ne change pas de version — seul son build monte (minutes depuis le
//! 2024-01-01, posé par la CI) : à version égale, un build supérieur est une mise à jour
//! normale, et la sortie se nomme « 1.50.0+1538123 » partout où l'appareil la retient
//! (avis déjà vu, version revenue en arrière, période d'essai). `beta` (le cran test) fait
//! PAREIL depuis le 12/12 (Damien : « beta et dev = pareil ») : une re-livraison sous le même
//! numéro y est une mise à jour.

use super::version::Version;

/// Le canal de développement.
pub const DEV_CHANNEL: &str = "dev";

/// Le numéro de build compte-t-il sur ce canal ? `dev` et `beta` ; jamais `stable`.
pub fn builds_count(channel: &str) -> bool {
    channel == DEV_CHANNEL || channel == super::beta::BETA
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

/// Combien de secondes entre deux contrôles du flux : six heures ; une demi-heure là où le build compte
/// (`dev`, `beta`), où un paquet se teste le matin même (un build paru à 8 h s'annonce avant 8 h 30,
/// sans relancer l'app).
pub fn check_every_secs(channel: &str) -> u64 {
    if builds_count(channel) { 30 * 60 } else { 6 * 60 * 60 }
}

/// Le nom de la sortie EN SERVICE sur ce canal (le build compilé n'entre au nom que là où il compte).
pub fn current_label(version: &Version, build: u64, channel: &str) -> String {
    release_label(version, if builds_count(channel) { build } else { 0 })
}
