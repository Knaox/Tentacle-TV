//! CE LANCEMENT SUIT-IL UNE MISE À JOUR ? — ce que l'écran dit ensuite (« Mise à jour installée »,
//! `update_ui`). Sans cela rien ne le montre : la copie était déjà préparée, « Mettre à jour » pose
//! le fichier et relance en moins d'une seconde, et sur le canal `dev` la version ne bouge même pas
//! (« je ne sais pas si elle est vraiment à jour », Damien, 03/12).
//!
//! Deux témoins, pour les trois systèmes :
//! - la PÉRIODE D'ESSAI : l'assistant vient de poser ce paquet et le dit (`probation.json`, lu par
//!   `trial::begin`) — une app qui se remplace elle-même ;
//! - le DERNIER PAQUET LANCÉ, retenu sur l'appareil (`LAST_RUN`) : une boutique (Mac App Store,
//!   TestFlight, Microsoft Store) ou un gestionnaire de paquets remplacent l'app sans nous.
//!
//! Un binaire de DÉVELOPPEMENT (build inconnu) ne retient rien et n'annonce rien : il partage son
//! profil avec l'app installée, et ferait dire « installée » à chaque aller-retour entre les deux.

use std::sync::atomic::{AtomicBool, Ordering};

/// Ce que l'appareil retient : le dernier paquet lancé (`identity`). ⚠️ Une clé de stockage : son
/// nom et son format ne changent plus.
pub const LAST_RUN: &str = "tentacle_app_last_run";

/// L'assistant vient de poser ce paquet (dit par `trial::begin`).
static JUST_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(super) fn mark_just_installed() {
    JUST_INSTALLED.store(true, Ordering::Relaxed);
}

/// Vrai UNE fois : l'annonce ne se redit pas.
pub fn take_just_installed() -> bool {
    JUST_INSTALLED.swap(false, Ordering::Relaxed)
}

/// Le nom d'un paquet sur l'appareil : « 1.50.0+1538123 » ; `None` sans build (développement).
pub fn identity(version: &str, build: u64) -> Option<String> {
    (build > 0).then(|| format!("{version}+{build}"))
}

/// `current` est-il un paquet PLUS RÉCENT que `previous` (deux `identity`) ? Le build tranche — la
/// CI le fait monter à chaque paquet, version changée ou non ; à builds égaux, rien de neuf. Un
/// nom illisible ne prouve rien : pas d'annonce.
pub fn is_newer(previous: &str, current: &str) -> bool {
    match (build_of(previous), build_of(current)) {
        (Some(before), Some(now)) => now > before,
        _ => false,
    }
}

fn build_of(identity: &str) -> Option<u64> {
    let (version, build) = identity.split_once('+')?;
    (!version.is_empty() && !build.is_empty() && build.bytes().all(|b| b.is_ascii_digit()))
        .then(|| build.parse().ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::{identity, is_newer, take_just_installed};

    #[test]
    fn a_development_binary_has_no_identity() {
        assert_eq!(identity("1.50.0", 0), None);
        assert_eq!(identity("1.50.0", 1_537_684).as_deref(), Some("1.50.0+1537684"));
    }

    #[test]
    fn only_a_higher_build_is_an_update() {
        // Le canal dev : même version, build qui monte.
        assert!(is_newer("1.50.0+1537655", "1.50.0+1537684"));
        // Une version qui change porte elle aussi un build plus grand.
        assert!(is_newer("1.50.0+1537684", "1.51.0+1540000"));
        // Le même paquet relancé, un retour arrière : rien à annoncer.
        assert!(!is_newer("1.50.0+1537684", "1.50.0+1537684"));
        assert!(!is_newer("1.50.0+1537684", "1.50.0+1537655"));
    }

    #[test]
    fn an_unreadable_name_announces_nothing() {
        for odd in ["", "1.50.0", "+12", "1.50.0+", "1.50.0+12a", "1.50.0+-3"] {
            assert!(!is_newer(odd, "1.50.0+1537684"), "{odd:?}");
            assert!(!is_newer("1.50.0+1537655", odd), "{odd:?}");
        }
    }

    #[test]
    fn the_announcement_is_taken_once() {
        super::mark_just_installed();
        assert!(take_just_installed());
        assert!(!take_just_installed());
    }
}
